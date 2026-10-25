#!/usr/bin/env python3
"""Focused source guards and process-boundary checks; no Rust compilation."""
import argparse
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

HERE = Path(__file__).resolve().parent


def module(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    result = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(result)
    return result


screen = module("interface_screen", HERE / "build-screen.py")
fixture = module("canonical_builder_tests", screen.SDK / "tools/test-build-app.py")


class GuardTests(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory(prefix="frozen-interface-", dir=screen.SDK / "tmp")
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        self.sdk = self.root / "sdk"
        self.enterContext(patch.object(screen.builder, "SDK", self.sdk))
        self.app = self.root / "app"
        (self.app / "src").mkdir(parents=True)
        (self.app / "Cargo.toml").write_text("[workspace]\n")
        (self.app / "Cargo.lock").write_text("version=4\n")
        self.dto = self.app / "src/lib.rs"
        self.dto.write_text("pub struct Reply { pub amount:u32 }\n")
        for relative in screen.SERIALIZER_INPUTS:
            path = self.sdk / relative
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text("serializer fixture\n")
        control = self.root / "control"
        control.mkdir()
        self.control_build = {"package": "app", "library": "app_lib", "features": ["default"],
                              "feature_options": [], "target": screen.builder.WASM_TARGET,
                              "candid_source": "root::candid() from the application's native rlib"}
        for suffix in screen.SUFFIXES:
            contents = json.dumps(self.control_build) if suffix == "build.json" else "canonical fixture\n"
            (control / f"app.{suffix}").write_text(contents)
        sums = "".join(f"{screen.sha(control / f'app.{suffix}')}  app.{suffix}\n" for suffix in screen.SUFFIXES)
        (control / "app.SHA256SUMS").write_text(sums)
        self.data = {"format": 1, "control": {"directory": "control", "name": "app",
                      "hashes": {suffix: screen.sha(control / f"app.{suffix}")
                                 for suffix in (*screen.SUFFIXES, "SHA256SUMS")}},
                     "inputs": {str(p.relative_to(self.root)): screen.sha(p)
                                for p in self.root.rglob("*") if p.is_file() and control not in p.parents}}
        self.manifest = self.root / "frozen.json"
        self.write_manifest()
        self.args = argparse.Namespace(manifest_path=str(self.app / "Cargo.toml"),
                                       out_dir=str(self.root / "screen"), locked=True)
        self.package = {"name": "app", "manifest_path": str(self.app / "Cargo.toml")}

    def write_manifest(self):
        self.manifest.write_text(json.dumps(self.data))

    def validate(self, frozen, options=()):
        frozen.validate(self.package, {"name": "app_lib"}, {"workspace_root": str(self.app)}, list(options), self.args)

    def test_valid_frozen_inputs_and_resolved_features(self):
        frozen = screen.FrozenInterface(self.manifest, self.root)
        self.validate(frozen)
        frozen.verify(["default"])
        self.assertEqual(frozen.receipt()["manifest_sha256"], screen.sha(self.manifest))

    def test_same_length_changed_dto_rejects_even_with_old_timestamp(self):
        frozen = screen.FrozenInterface(self.manifest, self.root)
        self.dto.write_text(self.dto.read_text().replace("u32", "u64"))
        import os
        os.utime(self.dto, (1700000000, 1700000000))
        with self.assertRaisesRegex(ValueError, "frozen interface input changed"):
            self.validate(frozen)

    def test_feature_selection_and_resolved_features_reject(self):
        frozen = screen.FrozenInterface(self.manifest, self.root)
        with self.assertRaisesRegex(ValueError, "feature selection"):
            self.validate(frozen, ["--all-features"])
        with self.assertRaisesRegex(ValueError, "resolved Wasm features"):
            frozen.verify(["default", "extra"])

    def test_cargo_lock_and_serializer_files_must_be_guarded(self):
        for relative in ("app/Cargo.lock", "sdk/" + screen.SERIALIZER_INPUTS[0]):
            with self.subTest(relative=relative):
                old = self.data["inputs"].pop(relative)
                self.write_manifest()
                with self.assertRaisesRegex(ValueError, "omits required"):
                    self.validate(screen.FrozenInterface(self.manifest, self.root))
                self.data["inputs"][relative] = old

    def test_control_hash_and_manifest_mutation_reject(self):
        frozen = screen.FrozenInterface(self.manifest, self.root)
        self.manifest.write_text(self.manifest.read_text() + " ")
        with self.assertRaisesRegex(ValueError, "manifest changed"):
            frozen.verify(["default"])
        self.write_manifest()
        (self.root / "control/app.did").write_text("changed interface")
        with self.assertRaisesRegex(ValueError, "frozen interface input changed"):
            screen.FrozenInterface(self.manifest, self.root)

    def test_source_overlap_cannot_mask_a_changed_control_artifact(self):
        did = self.root / "control/app.did"
        did.write_text("changed control interface\n")
        self.data["inputs"]["control/app.did"] = screen.sha(did)
        self.write_manifest()
        with self.assertRaisesRegex(ValueError, "frozen interface input changed"):
            screen.FrozenInterface(self.manifest, self.root)

    def test_unlocked_or_control_overwrite_rejects(self):
        frozen = screen.FrozenInterface(self.manifest, self.root)
        self.args.locked = False
        with self.assertRaisesRegex(ValueError, "--locked"):
            self.validate(frozen)
        self.args.locked = True
        self.args.out_dir = str(self.root / "control")
        with self.assertRaisesRegex(ValueError, "overwrite"):
            self.validate(frozen)

    def test_provisional_artifact_cannot_become_a_control(self):
        self.control_build["candid_source"] = "frozen control interface for provisional performance screen"
        control = self.root / "control"
        (control / "app.build.json").write_text(json.dumps(self.control_build))
        sums = "".join(f"{screen.sha(control / f'app.{suffix}')}  app.{suffix}\n" for suffix in screen.SUFFIXES)
        (control / "app.SHA256SUMS").write_text(sums)
        self.data["control"]["hashes"] = {suffix: screen.sha(control / f"app.{suffix}")
                                           for suffix in (*screen.SUFFIXES, "SHA256SUMS")}
        self.write_manifest()
        with self.assertRaisesRegex(ValueError, "canonical native interface"):
            screen.FrozenInterface(self.manifest, self.root)


class PipelineTests(fixture.BuildTests):
    def test_canonical_build_invalidates_old_screen_before_compilation(self):
        self.output.mkdir()
        screen_marker = self.output / f"{self.args.name}.SCREEN_SHA256SUMS"
        screen_marker.write_text("obsolete provisional completion")
        compile = self.cargo_build

        def compile_without_old_marker(*args, **kwargs):
            self.assertFalse(screen_marker.exists())
            return compile(*args, **kwargs)

        with patch.object(fixture.builder, "cargo_build", side_effect=compile_without_old_marker):
            fixture.builder.build(self.args)
        self.assertTrue(self.drivers)
        self.assertFalse(screen_marker.exists())
        self.assertTrue((self.output / f"{self.args.name}.SHA256SUMS").is_file())
        report = json.loads((self.output / f"{self.args.name}.build.json").read_text())
        self.assertNotIn("qualification", report)

    def test_screen_skips_native_app_and_driver_and_uses_distinct_marker(self):
        class Frozen:
            did = b"service : { value : () -> (nat64) query }\n"
            def validate(self, *args):
                pass
            def verify(self, features):
                self.features = features
            def receipt(self):
                return {"manifest_sha256": "fixture"}
        frozen = Frozen()
        self.output.mkdir()
        canonical = self.output / f"{self.args.name}.SHA256SUMS"
        canonical.write_text("obsolete canonical completion")
        fixture.builder.build(self.args, _screen_interface=frozen)
        self.assertEqual(len(self.builds), 2)
        self.assertEqual(self.builds[-1][2]["CARGO_BUILD_TARGET"], fixture.builder.WASM_TARGET)
        self.assertFalse(self.drivers)
        self.assertFalse(canonical.exists())
        self.assertTrue((self.output / f"{self.args.name}.SCREEN_SHA256SUMS").is_file())
        report = json.loads((self.output / f"{self.args.name}.build.json").read_text())
        self.assertIn("provisional screen", report["qualification"])
        self.assertEqual(frozen.features, self.wasm_features)

    def test_failed_post_build_guard_publishes_no_completion(self):
        class Frozen:
            did = b"service : {}\n"
            def validate(self, *args):
                pass
            def verify(self, features):
                raise ValueError("post-build frozen input mismatch")
        with self.assertRaisesRegex(ValueError, "post-build frozen input mismatch"):
            fixture.builder.build(self.args, _screen_interface=Frozen())
        self.assertFalse(self.drivers)
        for suffix in ("SHA256SUMS", "SCREEN_SHA256SUMS"):
            self.assertFalse((self.output / f"{self.args.name}.{suffix}").exists())
        self.assertFalse(any(len(argv) > 1 and argv[1] == "prepare" for argv, *_ in self.processes))


def load_tests(loader, tests, pattern):
    return unittest.TestSuite([loader.loadTestsFromTestCase(GuardTests),
                              PipelineTests("test_canonical_build_invalidates_old_screen_before_compilation"),
                              PipelineTests("test_screen_skips_native_app_and_driver_and_uses_distinct_marker"),
                              PipelineTests("test_failed_post_build_guard_publishes_no_completion")])


if __name__ == "__main__":
    unittest.main()
