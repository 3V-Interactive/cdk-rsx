#!/usr/bin/env python3
"""Synthetic planner contract tests; no builds, canisters or measured results."""
from contextlib import redirect_stderr, redirect_stdout
import hashlib
import importlib.util
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("plan_api", HERE / "plan-api-shards.py")
planner = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(planner)


class PlannerTest(unittest.TestCase):
    def setUp(self):
        temporary = HERE.parent / "tmp"
        temporary.mkdir(exist_ok=True)
        self.temporary = tempfile.TemporaryDirectory(prefix="plan-test-", dir=temporary)
        self.addCleanup(self.temporary.cleanup)
        self.repo = Path(self.temporary.name).resolve()
        self.bench = self.repo / "bench"
        (self.bench / "artifacts/api").mkdir(parents=True)
        self.source = self.repo / "source.rs"
        self.source.write_text("synthetic source fixture\n")
        self.manifest = self.bench / "artifacts/source-manifest.json"
        self.manifest.write_text(json.dumps({"../source.rs": planner.sha_file(self.source)}))
        (self.bench / "artifacts/toolchain.txt").write_text("rustc fixture\nhost: fixture-test-host\n")
        self.runner = self.bench / "target/fixture-test-host/release/api"
        self.runner.parent.mkdir(parents=True)
        self.runner.write_bytes(b"synthetic executable fixture; never run")
        self.runner.chmod(0o700)
        for kind in planner.KINDS:
            for placement in planner.PLACEMENTS:
                (self.bench / f"artifacts/api/{kind}-{placement}.wasm").write_bytes(f"synthetic {kind} {placement}".encode())

    def make(self, environment=None, **kwargs):
        return planner.make_plan(self.bench, environment={} if environment is None else environment, **kwargs)

    def test_default_matrix_is_exact_disjoint_and_deterministic(self):
        plan = self.make()
        self.assertEqual(plan, self.make())
        expected = {(kind, placement, size) for kind in planner.KINDS for placement in planner.PLACEMENTS for size in planner.SIZES}
        actual = {(job["kinds"][0], job["placements"][0], job["sizes"][0]) for job in plan["workers"]}
        self.assertEqual(actual, expected)
        self.assertEqual(len(plan["workers"]), len(expected))
        self.assertEqual(len({job["id"] for job in plan["workers"]}), len(expected))
        self.assertTrue(all(job["trials"] == 3 and job["role"] == "measurement" for job in plan["workers"]))
        self.assertEqual([job["id"] for job in plan["workers"][:4]], ["map-retained-100000", "map-stable-100000", "set-retained-100000", "set-stable-100000"])
        self.assertEqual(plan["configuration"], {"kinds": list(planner.KINDS), "placements": list(planner.PLACEMENTS), "sizes": list(planner.SIZES), "trials": 3})
        self.assertEqual(len(plan["artifacts"]), len(planner.KINDS) * len(planner.PLACEMENTS))
        self.assertEqual(plan["runner_sha256"], planner.sha_file(self.runner))
        self.assertEqual(plan["source_manifest_sha256"], hashlib.sha256(self.manifest.read_bytes()).hexdigest())

    def test_selected_matrix_preserves_requested_configuration(self):
        plan = self.make({"BENCH_KINDS": "blob,map", "BENCH_PLACEMENTS": "stable", "BENCH_SIZES": "64,100000", "BENCH_TRIALS": "10"})
        self.assertEqual(plan["configuration"], {"kinds": ["blob", "map"], "placements": ["stable"], "sizes": [64, 100000], "trials": 10})
        self.assertEqual(len(plan["workers"]), 4)
        self.assertEqual(set(plan["artifacts"]), {"artifacts/api/blob-stable.wasm", "artifacts/api/map-stable.wasm"})
        self.assertTrue(all(job["trials"] == 10 for job in plan["workers"]))

    def test_new_collection_kinds_can_run_independently(self):
        for kind in ("radix-map", "hash-map", "hash-set", "bloom-filter"):
            with self.subTest(kind=kind):
                plan = self.make({"BENCH_KINDS": kind, "BENCH_SIZES": "100", "BENCH_TRIALS": "1"})
                self.assertEqual(plan["configuration"]["kinds"], [kind])
                self.assertEqual(len(plan["workers"]), len(planner.PLACEMENTS))
                self.assertEqual(set(plan["artifacts"]), {f"artifacts/api/{kind}-{placement}.wasm" for placement in planner.PLACEMENTS})

    def test_rejects_invalid_selectors(self):
        invalid = {"BENCH_KINDS": ["", "map,", "map,map", "map,unknown", " map"],
                   "BENCH_PLACEMENTS": ["", "retained,retained", "transient", "stable,"],
                   "BENCH_SIZES": ["", "100,100", "0100,100", "63", "100001", "-100", "100.0", "100,", "+100", " 100"],
                   "BENCH_TRIALS": ["", "0", "11", "-1", "1.0", "1,2", " 3"]}
        for name, values in invalid.items():
            for value in values:
                with self.subTest(name=name, value=value), self.assertRaisesRegex(ValueError, name):
                    self.make({name: value})

    def test_default_runner_uses_explicit_host(self):
        self.assertEqual(self.make({"ICRUSTMEM_HOST_TARGET": "fixture-test-host"})["runner"], str(self.runner))
        with self.assertRaisesRegex(ValueError, "host target"):
            self.make({"ICRUSTMEM_HOST_TARGET": "../../outside"})
        with self.assertRaisesRegex(ValueError, "missing compiled runner"):
            self.make({"ICRUSTMEM_HOST_TARGET": "missing-test-host"})

    def test_explicit_runner_does_not_need_host_discovery(self):
        (self.bench / "artifacts/toolchain.txt").write_text("synthetic toolchain provenance without a host line\n")
        self.assertEqual(self.make(runner=self.runner)["runner"], str(self.runner))
        with self.assertRaisesRegex(ValueError, "one host target"):
            self.make()

    def test_toolchain_provenance_is_required_with_either_runner_selection(self):
        (self.bench / "artifacts/toolchain.txt").unlink()
        for runner in (None, self.runner):
            with self.subTest(runner=runner), self.assertRaisesRegex(ValueError, "missing toolchain provenance"):
                self.make(runner=runner)

    def test_missing_or_nonexecutable_runner_fails(self):
        self.runner.chmod(0o600)
        with self.assertRaisesRegex(ValueError, "not executable"):
            self.make()
        self.runner.unlink()
        with self.assertRaisesRegex(ValueError, "missing compiled runner"):
            self.make()

    def test_missing_selected_artifact_fails_but_unselected_is_unneeded(self):
        (self.bench / "artifacts/api/map-stable.wasm").unlink()
        with self.assertRaisesRegex(ValueError, "missing compiled artifact"):
            self.make()
        self.assertEqual(len(self.make({"BENCH_KINDS": "cell", "BENCH_PLACEMENTS": "retained"})["artifacts"]), 1)

    def test_manifest_missing_malformed_or_changed_fails(self):
        self.source.write_text("changed synthetic source")
        with self.assertRaisesRegex(ValueError, "changed frozen source"):
            self.make()
        self.manifest.write_text("[]")
        with self.assertRaisesRegex(ValueError, "nonempty object"):
            self.make()
        self.manifest.write_text("{")
        with self.assertRaises(ValueError):
            self.make()
        self.manifest.unlink()
        with self.assertRaisesRegex(ValueError, "missing frozen source manifest"):
            self.make()

    def test_manifest_rejects_invalid_hash_paths_and_missing_source(self):
        for manifest, message in [({"../source.rs": "bad"}, "invalid source hash"),
                                  ({str(self.source): "a" * 64}, "relative"),
                                  ({"../../../outside": "a" * 64}, "outside repository"),
                                  ({"missing.rs": "a" * 64}, "missing frozen source")]:
            with self.subTest(manifest=manifest):
                self.manifest.write_text(json.dumps(manifest))
                with self.assertRaisesRegex(ValueError, message):
                    self.make()

    def test_write_is_exclusive_and_restricted_to_repository(self):
        output = self.bench / "plan.json"
        plan = self.make()
        planner.write_plan(plan, output, self.repo)
        self.assertEqual(json.loads(output.read_text()), plan)
        with self.assertRaises(FileExistsError):
            planner.write_plan(plan, output, self.repo)
        with self.assertRaisesRegex(ValueError, "within this repository"):
            planner.write_plan(plan, self.repo.parent / "outside.json", self.repo)
        with self.assertRaisesRegex(ValueError, "parent must already exist"):
            planner.write_plan(plan, self.bench / "absent/plan.json", self.repo)

    def test_cli_publishes_plan_and_rejects_existing_output(self):
        output = self.bench / "plan.json"
        with patch.object(planner, "BENCH", self.bench), patch.dict(planner.os.environ, {}, clear=True):
            with redirect_stdout(io.StringIO()) as stdout:
                planner.main([str(output), "--runner", str(self.runner)])
            self.assertIn(f"{len(planner.KINDS) * len(planner.PLACEMENTS) * len(planner.SIZES)} independent cohorts", stdout.getvalue())
            before = output.read_bytes()
            with redirect_stderr(io.StringIO()), self.assertRaises(SystemExit) as failure:
                planner.main([str(output), "--runner", str(self.runner)])
            self.assertEqual(failure.exception.code, 2)
            self.assertEqual(before, output.read_bytes())

    def test_cli_failure_leaves_no_plan(self):
        output = self.bench / "plan.json"
        with patch.object(planner, "BENCH", self.bench), patch.dict(planner.os.environ, {"BENCH_KINDS": "unknown"}, clear=True):
            with redirect_stderr(io.StringIO()), self.assertRaises(SystemExit) as failure:
                planner.main([str(output), "--runner", str(self.runner)])
            self.assertEqual(failure.exception.code, 2)
        self.assertFalse(output.exists())


if __name__ == "__main__":
    unittest.main()
