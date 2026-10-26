import importlib.util
import json
from pathlib import Path
import shutil
import tempfile
import unittest

spec = importlib.util.spec_from_file_location("run_heavy", Path(__file__).with_name("run-heavy.py"))
heavy = importlib.util.module_from_spec(spec)
spec.loader.exec_module(heavy)


class LocalDependencyTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.package = Path(self.temporary.name)
        self.source = self.package / "vendor/example"
        self.source.mkdir(parents=True)
        (self.source / "package.json").write_text(json.dumps({"name": "example", "version": "0.1.0"}))
        (self.source / "index.js").write_text("export const value = 1;\n")
        self.installed = self.package / "node_modules/example"
        shutil.copytree(self.source, self.installed)

    def test_file_requirement_pins_both_source_and_installed_content(self):
        entry = heavy.dependency_inputs(self.package, "example", "file:vendor/example")
        self.assertEqual(entry["version"], "0.1.0")
        self.assertEqual(entry["local_source"], str(self.source))
        self.assertEqual({row["path"] for row in entry["inputs"]}, {
            str(self.source / "package.json"), str(self.source / "index.js"),
            str(self.installed / "package.json"), str(self.installed / "index.js"),
        })

    def test_nested_npm_installation_is_a_separate_dependency_boundary(self):
        dependency = self.installed / "node_modules/other"
        dependency.mkdir(parents=True)
        (dependency / "package.json").write_text(json.dumps({"name": "other", "version": "1.0.0"}))
        entry = heavy.dependency_inputs(self.package, "example", "file:vendor/example")
        self.assertEqual(len(entry["inputs"]), 4)

    def test_wrong_installed_version_rejects_local_dependency(self):
        (self.installed / "package.json").write_text(json.dumps({"name": "example", "version": "0.2.0"}))
        with self.assertRaisesRegex(AssertionError, "local package version differs"):
            heavy.dependency_inputs(self.package, "example", "file:vendor/example")

    def test_same_version_with_different_code_rejects_local_dependency(self):
        (self.installed / "index.js").write_text("export const value = 2;\n")
        with self.assertRaisesRegex(AssertionError, "local package content differs"):
            heavy.dependency_inputs(self.package, "example", "file:vendor/example")

    def test_extra_installed_file_is_not_ignored(self):
        (self.installed / "unexpected.js").write_text("export {};\n")
        with self.assertRaisesRegex(AssertionError, "local package file set differs"):
            heavy.dependency_inputs(self.package, "example", "file:vendor/example")


if __name__ == "__main__":
    unittest.main()
