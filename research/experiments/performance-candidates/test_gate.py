#!/usr/bin/env python3
"""Offline fixtures only: never start a canister, compile, or alter benchmark evidence."""
import argparse
import contextlib
import copy
import importlib.util
import io
import json
from pathlib import Path
import tarfile
import tempfile
import unittest

SPEC = importlib.util.spec_from_file_location("candidate_gate_tested", Path(__file__).with_name("gate.py"))
gate = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(gate)


class GateTest(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="gate-self-check-", dir=Path(__file__).parent)
        self.root = Path(self.temporary.name).resolve()
        self.original_root, self.original_bench = gate.ROOT, gate.BENCH
        gate.ROOT, gate.BENCH = self.root, self.root / "bench"
        self.bench = gate.BENCH
        (self.bench / "artifacts/api").mkdir(parents=True)
        self.catalog = {k: [{"operation": "populate", "methods": ["new"]},
                            {"operation": "get", "methods": ["get"]}] for k in gate.PLANNER.KINDS}
        self.write(self.bench / "api-coverage.json", {"case_catalog": self.catalog})
        (self.bench / "fixture.rs").write_text("frozen fixture\n")
        self.manifest = {p: gate.digest(self.bench / p) for p in ("fixture.rs", "api-coverage.json")}
        self.write(self.bench / "artifacts/source-manifest.json", self.manifest)
        (self.bench / "artifacts/toolchain.txt").write_text("offline fixture\n")
        self.runner = self.root / "fixture-runner"
        self.runner.write_text("#!/bin/sh\nexit 99\n")
        self.runner.chmod(0o700)

    def tearDown(self):
        gate.ROOT, gate.BENCH = self.original_root, self.original_bench
        self.temporary.cleanup()

    @staticmethod
    def write(path, value):
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(value, indent=2) + "\n")

    def prepare(self, label="candidate", screen=False, selected=None, identity=False):
        selected = selected or [["cell", "retained", 10000], ["blob", "stable", 100]]
        directory = self.bench / "results" / label
        directory.mkdir(parents=True)
        request = self.root / f"{label}-cohorts.json"
        self.write(request, selected)
        for kind, placement, _ in selected:
            (self.bench / f"artifacts/api/{kind}-{placement}.wasm").write_bytes(b"fixture wasm: " + kind.encode() + placement.encode())
        for name in ("source-before-build.json", "source-manifest.json"):
            self.write(directory / name, self.manifest)
        self.write(directory / "compiler-input-audit.json", {"missing": [], "dependencies": {f"{k}-{p}": [] for k, p, _ in selected}})
        with tarfile.open(directory / "source-inputs.tar.gz", "w:gz") as archive:
            for name in self.manifest:
                archive.add(self.bench / name, arcname="inputs/" + name)
        candidate = self.root / f"{label}-identity.json" if identity else None
        if candidate:
            self.write(candidate, {"base": "fixture-base", "patch_sha256": "fixture-patch"})
        with contextlib.redirect_stdout(io.StringIO()):
            gate.plan(argparse.Namespace(directory=directory, cohorts=request, runner=self.runner, label=label, screen=screen, candidate=candidate))
        return directory, gate.read(directory / "plan.json")

    def raw(self, selected, trials, values=None):
        samples = []
        for kind, placement, size in selected:
            for case in self.catalog[kind]:
                for trial in range(1, trials + 1):
                    memory = {"wasm_capacity_bytes": 1000, "stable_capacity_bytes": 2000,
                              "total_capacity_bytes": 3000, "state": {"counters": [["allocated_block_bytes", 500]]}}
                    samples.append(dict(kind=kind, placement=placement, size=size, operation=case["operation"], trial=trial,
                        verified=True, methods=case["methods"], operations=1, unit="call", messages=1,
                        instructions=(values or [100] * trials)[trial-1], loop_instructions=50,
                        memory_before=memory, memory_after=memory, steps=[]))
        return dict(status="complete", samples=samples, trials=trials,
            kinds=list(dict.fromkeys(c[0] for c in selected)), placements=list(dict.fromkeys(c[1] for c in selected)),
            sizes=list(dict.fromkeys(c[2] for c in selected)), metric="body", memory_metric="capacity",
            fixture="fixture", workload="complete catalog", provenance={"source_manifest": self.manifest,
                "runner_sha256": gate.digest(self.runner), "pocketic_sha256": "offline", "pocketic_version": "16", "toolchain": "fixture"})

    def complete(self, directory, plan):
        receipts = []
        for index, worker in enumerate(plan["workers"]):
            raw = self.raw([gate.selection(worker)], plan["trials"])
            kind, placement, _ = gate.selection(worker)
            artifact = f"{kind}-{placement}"
            raw["artifacts"] = {artifact: {"target": "wasm64", "sha256": plan["artifacts"][f"artifacts/api/{artifact}.wasm"]}}
            output = directory / f"workers/worker-{index}/api.json"
            self.write(output, raw)
            output.with_suffix(".jsonl").write_text("recovery journal\n")
            receipts.append(dict(id=worker["id"], status="complete", exit_code=0, driver_cleanup={"reaped": True},
                server_cleanup=[{"stopped": True}], temporary_removed=True, output=str(output.relative_to(directory)),
                sha256=gate.digest(output), samples=len(raw["samples"])))
        execution = dict(status="complete", workers=receipts, plan_sha256=gate.digest(directory / "plan.json"),
            launcher_sha256=plan["input_hashes"]["candidate-inputs/launcher.py"], before={"status": "verified"}, after={"status": "verified"})
        self.receipts(directory, plan, execution)
        return execution

    def receipts(self, directory, plan, execution):
        self.write(directory / "execution.json", execution)
        self.write(directory / "candidate-run.json", dict(status="complete", before=plan["input_hashes"], after=plan["input_hashes"],
            plan_sha256=gate.digest(directory / "plan.json"), execution_sha256=gate.digest(directory / "execution.json")))

    def test_explicit_union_and_frozen_inputs(self):
        directory, plan = self.prepare(identity=True)
        self.assertEqual(set(plan["artifacts"]), {"artifacts/api/cell-retained.wasm", "artifacts/api/blob-stable.wasm"})
        self.assertEqual(len(plan["workers"]), 2)
        self.assertEqual(plan["candidate_identity"]["sha256"], gate.digest(directory / "candidate-inputs/candidate.json"))
        for name in ("candidate-inputs/api-runner", "candidate-inputs/artifacts/cell-retained.wasm", "source-inputs.tar.gz", "candidate-inputs/candidate.json"):
            path = directory / name
            original = path.read_bytes()
            path.write_bytes(original + b"changed")
            with self.assertRaisesRegex(ValueError, "frozen candidate input changed"):
                gate.frozen(directory, plan)
            path.write_bytes(original)
        with self.assertRaisesRegex(ValueError, "duplicate cohort"):
            gate.cohorts([["cell", "stable", 100], ["cell", "stable", 100]])

    def test_matrix_and_receipts(self):
        directory, plan = self.prepare(screen=True)
        execution = self.complete(directory, plan)
        rows, _, _, _, _ = gate.load_gate(directory)
        self.assertEqual(len(rows), 4)
        for mutation in ("missing", "duplicate", "unverified", "unselected", "methods"):
            raw = self.raw([("cell", "retained", 10000)], 3)
            if mutation == "missing": raw["samples"].pop()
            elif mutation == "duplicate": raw["samples"][-1] = raw["samples"][0]
            elif mutation == "unverified": raw["samples"][-1]["verified"] = False
            elif mutation == "unselected": raw["samples"][-1]["placement"] = "stable"
            else: raw["samples"][-1]["methods"] = ["wrong"]
            with self.assertRaises(ValueError):
                gate.sample_matrix(raw, self.catalog, [("cell", "retained", 10000)], 3)
        for mutation in ("duplicate", "cleanup"):
            bad = copy.deepcopy(execution)
            if mutation == "duplicate": bad["workers"][1] = bad["workers"][0]
            else: bad["workers"][-1]["server_cleanup"][0]["stopped"] = False
            self.receipts(directory, plan, bad)
            with self.assertRaises(ValueError): gate.load_gate(directory)

    def test_independent_trial_medians_and_repetition(self):
        selected = [("cell", "retained", 10000)]
        for current_trials, reference_trials in ((1, 3), (3, 1), (3, 3)):
            current = gate.sample_matrix(self.raw(selected, current_trials, [80] * current_trials), self.catalog, selected, current_trials)
            reference = gate.sample_matrix(self.raw(selected, reference_trials, [90, 100, 300][:reference_trials]), self.catalog, selected, reference_trials)
            plan = dict(scope=gate.scope(selected, current_trials), mode="screen" if current_trials == 1 else "confirm",
                        candidate_label="test", cohorts=selected, trials=current_trials)
            output = self.root / f"compare-{current_trials}-{reference_trials}"
            with contextlib.redirect_stdout(io.StringIO()): gate.summarize(current, {"baseline": reference}, output, {}, plan)
            summary = gate.read(output / "summary.json")
            import csv
            with (output / "instructions.csv").open() as stream:
                row = next(csv.DictReader(stream))
            self.assertEqual(float(row["old_instructions"]), 100 if reference_trials == 3 else 90)
            self.assertEqual(float(row["new_instructions"]), 80)
            self.assertEqual(int(row["reference_trials"]), reference_trials)
            self.assertEqual(summary["exact_instruction_repetition"], None if current_trials == 1 else True)
            if current_trials == 1:
                self.assertIsNone(summary["exact_memory_repetition"])
                self.assertIsNone(summary["repetition"][0]["instructions_spread"])
                self.assertEqual(row["new_instructions_spread"], "")

    def baseline(self):
        selected = [(k, p, n) for k in gate.PLANNER.KINDS for p in gate.PLANNER.PLACEMENTS for n in gate.PLANNER.SIZES]
        raw = self.raw(selected, 3)
        raw["artifacts"] = {}
        for kind in gate.PLANNER.KINDS:
            for placement in gate.PLANNER.PLACEMENTS:
                path = self.root / f"reference-artifacts/{kind}-{placement}.wasm"
                path.parent.mkdir(exist_ok=True); path.write_bytes(b"offline artifact")
                raw["artifacts"][f"{kind}-{placement}"] = {"target": "wasm64", "path": str(path.relative_to(self.root)), "sha256": gate.digest(path)}
        path = self.root / "full.json"
        self.write(path, raw)
        return path, raw

    def test_reference_metadata_and_full_matrix(self):
        path, raw = self.baseline()
        self.assertEqual(len(gate.load_baseline(path, self.catalog)[0]), 324)
        subset = copy.deepcopy(raw); subset["samples"] = subset["samples"][:6]
        self.write(path, subset)
        with self.assertRaises(ValueError): gate.load_baseline(path, self.catalog)
        changed = copy.deepcopy(raw); changed["workload"] = "different"
        with self.assertRaisesRegex(ValueError, "workload/metric differs"): gate.compatible(raw, changed)

    def test_compare_previous_superset_and_missing_cohort(self):
        baseline, _ = self.baseline()
        previous, previous_plan = self.prepare("previous", selected=[
            ["cell", "retained", 10000], ["blob", "stable", 100], ["cell", "stable", 10000]])
        previous_execution = self.complete(previous, previous_plan)
        directory, plan = self.prepare(screen=True)
        execution = self.complete(directory, plan)
        with contextlib.redirect_stdout(io.StringIO()):
            gate.compare(argparse.Namespace(directory=directory, baseline=baseline, previous=previous))
        summary = gate.read(directory / "comparison/summary.json")
        self.assertEqual(summary["samples"], 4)
        self.assertEqual(summary["comparisons"]["baseline"]["body_unchanged"], 4)
        self.assertEqual(summary["comparisons"]["previous-candidate"]["body_unchanged"], 4)
        self.assertIsNone(summary["exact_instruction_repetition"])
        self.assertTrue(all((previous / w["output"]).with_suffix(".jsonl").exists() for w in previous_execution["workers"]))
        self.assertTrue(all(not (directory / w["output"]).with_suffix(".jsonl").exists() for w in execution["workers"]))
        unmatched, unmatched_plan = self.prepare("unmatched", selected=[["map", "retained", 100000]])
        unmatched_execution = self.complete(unmatched, unmatched_plan)
        with self.assertRaisesRegex(ValueError, "previous gate lacks requested cohorts"):
            gate.compare(argparse.Namespace(directory=unmatched, baseline=baseline, previous=previous))
        self.assertTrue(all((unmatched / w["output"]).with_suffix(".jsonl").exists() for w in unmatched_execution["workers"]))

    def test_cleanup_preflights_all_paths_and_hashes(self):
        directory, plan = self.prepare()
        original = self.complete(directory, plan)
        journals = [(directory / w["output"]).with_suffix(".jsonl") for w in original["workers"]]
        unlisted = directory / "workers/unlisted.jsonl"; unlisted.write_text("keep")
        def publish(execution):
            self.receipts(directory, plan, execution)
            proof = {"execution_sha256": gate.digest(directory / "execution.json")}
            self.write(directory / "comparison/summary.json", dict(status="complete", cohorts=plan["cohorts"], provenance=proof))
            return proof
        external = self.root / "external"; external.mkdir()
        (external / "api.json").symlink_to(directory / original["workers"][0]["output"])
        outside_journal = external / "api.jsonl"; outside_journal.write_text("keep")
        for mutation in ("failed", "late-hash", "symlink", "escape"):
            bad = copy.deepcopy(original)
            if mutation == "failed": bad["status"] = "failed"
            elif mutation == "late-hash": bad["workers"][-1]["sha256"] = "wrong"
            elif mutation == "symlink": bad["workers"][0]["output"] = str(external / "api.json")
            else:
                outside = self.root / "api.json"; outside.write_text("outside")
                bad["workers"][0]["output"] = str(outside)
            with self.assertRaises(ValueError): gate.cleanup_journals(directory, publish(bad))
            self.assertTrue(all(p.exists() for p in journals))
        gate.cleanup_journals(directory, publish(original))
        self.assertTrue(all(not p.exists() for p in journals))
        self.assertTrue(unlisted.exists() and outside_journal.exists())
        self.assertTrue(all(gate.digest(directory / w["output"]) == w["sha256"] for w in original["workers"]))
        self.assertEqual(len(gate.read(directory / "comparison/journal-cleanup.json")["removed"]), 2)


if __name__ == "__main__":
    unittest.main()
