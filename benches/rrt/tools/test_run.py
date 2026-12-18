import importlib.util
import json
from pathlib import Path
import shutil
import tempfile
import unittest

spec = importlib.util.spec_from_file_location("run_heavy", Path(__file__).with_name("run.py"))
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


class RuntimeOwnershipTests(unittest.TestCase):
    def manifest(self, directory):
        return {"wireRuntime": {"module": {"path": str(directory / "wire-runtime.mjs")},
                                "codec": {"path": str(directory / "wire-codec.mjs")}}}

    def test_artifact_runtime_is_selected_without_shared_generated_files(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            self.assertEqual(heavy.runtime_input(self.manifest(root), {}), root / "wire-runtime.mjs")

    def test_other_run_cannot_override_artifact_runtime(self):
        with tempfile.TemporaryDirectory() as directory:
            with self.assertRaisesRegex(AssertionError, "selected runtime differs"):
                heavy.runtime_input(self.manifest(Path(directory)), {"CDK_RSX_WIRE_RUNTIME": directory + "/other/wire-runtime.mjs"})

    def test_relative_runtime_override_is_refused(self):
        with tempfile.TemporaryDirectory() as directory:
            with self.assertRaises(AssertionError):
                heavy.runtime_input(self.manifest(Path(directory)), {"CDK_RSX_WIRE_RUNTIME": "wire-runtime.mjs"})

    def test_codec_must_be_the_selected_modules_companion(self):
        with tempfile.TemporaryDirectory() as directory:
            manifest = self.manifest(Path(directory))
            manifest["wireRuntime"]["codec"]["path"] = directory + "/other/wire-codec.mjs"
            with self.assertRaisesRegex(AssertionError, "codec must share"):
                heavy.runtime_input(manifest, {})


spec = importlib.util.spec_from_file_location("reducers", Path(__file__).parents[1] / "controls/reducers.py")
reducers = importlib.util.module_from_spec(spec)
spec.loader.exec_module(reducers)


class ReducerComparisonTests(unittest.TestCase):
    def cases(self):
        return {name: {"features": features, "context": {"target": "wasm64"}, "checks": {"keep": True},
                       "work": {"ledgerResults": [{"total": 123}]}, "wireSha256": "wire",
                       "sourceClosureSha256": "sources",
                       "metrics": {"instructions": str(100 + index), "physicalCalls": str(500 - index)}}
                for index, (name, features) in enumerate(reducers.IMAGES.items())}

    def test_matched_variants_retain_costs_and_compare_against_direct(self):
        report = reducers.compare(self.cases())
        self.assertEqual(report["work"]["ledgerResults"], [{"total": 123}])
        self.assertEqual(report["variants"]["recorded-owner"]["instructionDelta"], 1)
        self.assertEqual(report["variants"]["nested-owners"]["instructionDelta"], 2)
        self.assertEqual(report["variants"]["nested-owners"]["metrics"]["physicalCalls"], "498")

    def test_changed_context_work_features_or_missing_controls_are_rejected(self):
        for field in ("context", "work", "features", "wireSha256", "sourceClosureSha256", "checks"):
            cases = self.cases()
            cases["nested-owners"][field] = []
            with self.subTest(field=field), self.assertRaisesRegex(ValueError, field):
                reducers.compare(cases)
        cases = self.cases()
        del cases["recorded-owner"]
        with self.assertRaisesRegex(ValueError, "Incomplete"):
            reducers.compare(cases)


if __name__ == "__main__":
    unittest.main()
