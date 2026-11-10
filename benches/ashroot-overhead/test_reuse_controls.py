"""Shared-control receipts keep the same source boundary after Ashroot's move."""
import importlib.util
from pathlib import Path
import unittest

spec = importlib.util.spec_from_file_location("reuse_controls", Path(__file__).with_name("reuse-controls.py"))
reuse = importlib.util.module_from_spec(spec)
spec.loader.exec_module(reuse)


class SharedClosureTests(unittest.TestCase):
    def manifest(self):
        names = set(reuse.SHARED_FILES) | {
            "cdk-rsx/ver1/crates/cdk-rsx-store/src/lib.rs",
            "benches/ashroot-overhead/src/lib.rs",
            reuse.ASHROOT_PREFIX + "src/database.rs",
            reuse.ASHROOT_PREFIX + "src/index.rs",
        }
        return {"canonicalBuild": {"manifest_path": "/checkout/benches/ashroot-overhead/Cargo.toml"},
                "sources": [{"path": "/checkout/" + name, "bytes": 1, "sha256": name} for name in names]}

    def test_measured_implementation_is_separate_from_shared_sdk_and_definitions(self):
        manifest = self.manifest()
        before = reuse.closure(manifest)
        database = next(row for row in manifest["sources"] if row["path"].endswith("/src/database.rs"))
        database["sha256"] = "changed-measured-implementation"
        self.assertEqual(before, reuse.closure(manifest))
        shared = next(row for row in manifest["sources"] if row["path"].endswith("cdk-rsx-store/src/lib.rs"))
        shared["sha256"] = "changed-shared-sdk"
        self.assertNotEqual(before, reuse.closure(manifest))
        self.assertIn(reuse.ASHROOT_PREFIX + "src/key.rs", before)
        self.assertNotIn(reuse.ASHROOT_PREFIX + "src/index.rs", before)

    def test_a_receipt_missing_shared_key_definitions_is_rejected(self):
        manifest = self.manifest()
        manifest["sources"] = [row for row in manifest["sources"] if not row["path"].endswith("/src/key.rs")]
        with self.assertRaisesRegex(AssertionError, "missing required shared input"):
            reuse.closure(manifest)


if __name__ == "__main__":
    unittest.main()
