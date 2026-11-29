"""Check the documented release layout and the pinned links to omitted source."""

from contextlib import redirect_stderr
from pathlib import Path
import io
import shutil
import subprocess
import tempfile
import unittest

import release_docs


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
                   "[Owner](../tests/canisters/quickstart/src/root.rs#L1)\n")
        self.write("tests/canisters/quickstart/README.md", "[Local source](src/root.rs)\n")
        self.write("tests/canisters/quickstart/src/root.rs", "// Root\n")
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
        quickstart = self.bundle / release_docs.QUICKSTART_RELEASE
        quickstart.mkdir(parents=True)
        shutil.copytree(self.checkout / release_docs.QUICKSTART / "src", quickstart / "src")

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
