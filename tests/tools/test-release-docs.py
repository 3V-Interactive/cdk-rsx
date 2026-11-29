"""Check the SDK release layout, package inputs, and pinned documentation."""

from contextlib import redirect_stderr
from pathlib import Path
import io
import runpy
import shutil
import subprocess
import tempfile
import tomllib
import unittest

import release_docs


STAGER = runpy.run_path(str(Path(__file__).with_name("rehearse-packaged-sdk.py")))


class ReleaseCrates(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)

    def write(self, path, content):
        output = self.root / path
        output.parent.mkdir(parents=True, exist_ok=True)
        output.write_text(content)
        return output

    def test_consumer_uses_workspace_versions_and_keeps_dependency_aliases(self):
        release = {"version": "0.1.0", "edition": "2024", "rust-version": "1.100"}
        members = ["facade", "vendor/hash"]
        self.write("sdk/facade/Cargo.toml", '[package]\nname = "cdk-rsx"\nversion.workspace = true\n')
        self.write("sdk/vendor/hash/Cargo.toml", '[package]\nname = "cdk-rsx-hash"\nversion = "1.8.7"\n')
        versions = STAGER["release_versions"](self.root / "sdk", {"members": members, "package": release})
        self.write("fixture/src/lib.rs", "")
        self.write("fixture/Cargo.toml", """\
[package]
name = "fixture"

[dependencies]
cdk-rsx = { path = "../sdk/facade" }
hash = { workspace = true, features = ["extra"] }

[workspace.dependencies]
hash = { package = "cdk-rsx-hash", path = "../sdk/vendor/hash", version = "=1.8.7", features = ["base"] }
""")
        output = self.root / "consumer"
        packages = STAGER["create_app"](output, release, versions, self.root / "fixture", "fixture")
        self.assertEqual(packages, ["cdk-rsx", "cdk-rsx-hash"])
        dependencies = tomllib.loads((output / "Cargo.toml").read_text())["dependencies"]
        self.assertEqual(dependencies, {
            "cdk-rsx": {"version": "=0.1.0"},
            "hash": {"package": "cdk-rsx-hash", "version": "=1.8.7", "features": ["base", "extra"]},
        })

    def test_vendored_archive_keeps_implementation_license_and_provenance(self):
        for name in ("src/lib.rs", "c/backend.c", "build.rs", "LICENSE-MIT", "upstream-source.json"):
            self.write(name, name)
        files = {path.relative_to(self.root).as_posix(): STAGER["digest"](path)
                 for path in self.root.rglob("*") if path.is_file()}
        self.write("c/.gitignore", "target/\n")
        files["Cargo.toml"] = "normalized metadata"
        STAGER["verify_vendor_sources"](self.root, files)
        for name in ("src/lib.rs", "c/backend.c", "build.rs", "LICENSE-MIT", "upstream-source.json"):
            without_input = {key: value for key, value in files.items() if key != name}
            with self.assertRaisesRegex(ValueError, "published vendor input differs"):
                STAGER["verify_vendor_sources"](self.root, without_input)
        files["src/lib.rs"] = "stock source checksum"
        with self.assertRaisesRegex(ValueError, "published vendor input differs: src/lib.rs"):
            STAGER["verify_vendor_sources"](self.root, files)


class ReleaseLinks(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.checkout = Path(temporary.name) / "checkout"
        self.checkout.mkdir()
        self.bundle = Path(temporary.name) / "bundle"
        self.repository = "https://example.com/owner/sdk"
        subprocess.run(["git", "init", "--quiet"], cwd=self.checkout, check=True)
        for guide in release_docs.SHARED_GUIDES:
            self.write(f"docs/{guide}", "# Guide\n")
        self.write("cdk-rsx/README.md", "[Guide](../docs/evolution.md)\n"
                   "[Owner](../tests/canisters/quickstart/src/root.rs#L1)\n"
                   "[Chat](../tests/canisters/rrt-chat/README.md)\n")
        for name in release_docs.EXAMPLES:
            self.write(name / "README.md", "[Local source](src/root.rs)\n")
            self.write(name / "src/root.rs", "// Root\n")
        self.write("tests/canisters/hylix-quickstart/README.md", "[Local source](src/root.rs)\n"
                   "[Installed runner](../../pocketic/hylix-quickstart/run.mjs)\n")
        runner = self.write("tests/pocketic/hylix-quickstart/run.mjs", "// Runner\n")
        self.write("tests/fixture with space/source.rs", "// Fixture\n")
        self.write("cdk-rsx/crates/facade/docs/authoring.md", "# Authoring\n")
        self.package_doc = self.write("cdk-rsx/crates/facade/README.md", """\
[Guide](docs/authoring.md#authoring)
[Workflow][flow], or see [flow].
[Fixture directory](<../../../tests/fixture with space>)

[flow]: <../../../tests/fixture with space/source.rs:12> "Workflow source"

```
[This stays literal](../../../missing.md)
```
""")
        subprocess.run(["git", "add", "."], cwd=self.checkout, check=True)
        subprocess.run(["git", "-c", "user.name=Release Test", "-c", "user.email=test@example.com",
                        "commit", "--quiet", "-m", "fixtures"], cwd=self.checkout, check=True)
        self.commit = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=self.checkout, text=True).strip()
        shutil.copytree(self.checkout / "cdk-rsx", self.bundle)
        for source, destination in release_docs.EXAMPLES.items():
            shutil.copytree(self.checkout / source / "src", self.bundle / destination / "src")
        runner_target = self.bundle / release_docs.POCKETIC_RELEASE / "hylix-quickstart/run.mjs"
        runner_target.parent.mkdir(parents=True)
        shutil.copy2(runner, runner_target)

    def write(self, path, text):
        path = self.checkout / path
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
        return path

    def project(self):
        release_docs.project(self.checkout, self.bundle, self.repository, self.commit, ["crates/facade"])

    def test_shared_and_standalone_package_links(self):
        original = self.package_doc.read_bytes()
        self.project()
        package = self.bundle / "crates/facade"
        readme = (package / "README.md").read_text()
        hosted = f"{self.repository}/blob/{self.commit}/tests/fixture%20with%20space/source.rs#L12"
        directory = f"{self.repository}/tree/{self.commit}/tests/fixture%20with%20space"
        self.assertIn("[Guide](docs/authoring.md#authoring)", readme)
        self.assertIn(f'[flow]: <{hosted}> "Workflow source"', readme)
        self.assertIn(f"[Fixture directory](<{directory}>)", readme)
        self.assertIn("[This stays literal](../../../missing.md)", readme)
        self.assertEqual(self.package_doc.read_bytes(), original)
        self.assertIn("(docs/evolution.md)", (self.bundle / "README.md").read_text())
        self.assertIn("(examples/quickstart/src/root.rs#L1)", (self.bundle / "README.md").read_text())
        self.assertIn("(examples/rrt-chat/README.md)", (self.bundle / "README.md").read_text())
        hylix = (self.bundle / "examples/hylix-quickstart/README.md").read_text()
        self.assertIn("(../../tools/pocketic-quickstart/hylix-quickstart/run.mjs)", hylix)
        with redirect_stderr(io.StringIO()):
            release_docs.check(self.bundle)
            release_docs.check(package)
            (package / "docs/authoring.md").unlink()
            with self.assertRaisesRegex(ValueError, "unresolved documentation links"):
                release_docs.check(package)

    def test_omitted_target_must_exist_at_release_commit(self):
        self.write("tests/untracked.md", "# Untracked\n")
        (self.bundle / "crates/facade/README.md").write_text("[Untracked](../../../tests/untracked.md)\n")
        with self.assertRaisesRegex(ValueError, "link target absent at"):
            self.project()


if __name__ == "__main__":
    unittest.main()
