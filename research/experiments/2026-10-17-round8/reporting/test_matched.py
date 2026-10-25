"""Offline arithmetic/contract checks; never publish synthetic measurements."""
import copy
from pathlib import Path
from types import SimpleNamespace
import unittest
from unittest.mock import patch

import matched


def snapshot(entries=10, allocated=50):
    return {"wasm_capacity_bytes": 65536, "stable_capacity_bytes": 65536, "total_capacity_bytes": 131072,
            "state": {"entries": entries, "counters": [["allocated_block_bytes", allocated]]}}


def sample(body=100, inner=80, kind="map", trial=1, entries=10):
    before, after = snapshot(entries), snapshot(entries)
    return dict(kind=kind, placement="stable", size=100, operation="get", trial=trial,
                instructions=body, loop_instructions=inner, operations=1, unit="call", messages=1,
                methods=["get"], read=True, prepare=[], finalize=[], checks=[],
                memory_before=before, memory_after=after,
                steps=[dict(request={"keys": [5], "ids": [], "operation": "get"},
                            output={"values": [5]}, verified=True, instructions=body, loop_instructions=inner,
                            memory_before=before, memory_after=after)])


KEY = ("map", "stable", 100, "get")


class MatchedContracts(unittest.TestCase):
    def test_single_screen_uses_three_trial_control_median(self):
        old = {KEY: [sample(n, 80, trial=t) for t, n in enumerate((90, 100, 300), 1)]}
        new = {KEY: [sample(80, 81)]}
        summary, tables = matched.calculate(new, old)
        row = tables["instructions.csv"][0]
        self.assertEqual((row["old_instructions"], row["new_instructions"], row["delta_instructions"]), (100, 80, -20))
        self.assertEqual(row["percent_instructions"], -20)
        self.assertEqual((row["reference_trials"], row["candidate_trials"]), (3, 1))
        self.assertIsNone(row["new_instructions_spread"])
        self.assertIsNone(summary["exact_instruction_repetition"])
        self.assertIsNone(summary["exact_memory_repetition"])
        self.assertIsNone(summary["exact_step_repetition"])
        self.assertEqual(len(tables["regressions.csv"]), 1)  # inner-only regression
        self.assertEqual(summary["counts"]["instructions"], dict(improved=1, regressed=0, unchanged=0))
        self.assertEqual(summary["counts"]["loop_instructions"], dict(improved=0, regressed=1, unchanged=0))

    def test_three_trial_spreads_and_committed_memory_changes(self):
        old = {KEY: [sample(trial=t) for t in (1, 2, 3)]}
        new = {KEY: [sample(90, 70, trial=t) for t in (1, 2, 3)]}
        for row in new[KEY]:
            row["memory_after"] = snapshot(10, 75)
            row["steps"][0]["memory_after"] = row["memory_after"]
        summary, tables = matched.calculate(new, old)
        self.assertTrue(summary["exact_instruction_repetition"])
        self.assertTrue(summary["exact_memory_repetition"])
        changes = tables["memory-changes.csv"]
        self.assertEqual({r["snapshot"] for r in changes}, {"after", "max_observed"})
        self.assertTrue(all(r["old"] == 50 and r["new"] == 75 and r["delta"] == 25 for r in changes))
        self.assertEqual(tables["regressions.csv"], [])
        new[KEY][1]["instructions"] += 1
        summary, _ = matched.calculate(new, old)
        self.assertFalse(summary["exact_instruction_repetition"])

    def test_null_bloom_is_unavailable_not_zero(self):
        key = ("bloom-filter", "stable", 100, "get")
        old = {key: [sample(kind="bloom-filter", entries=None, trial=t) for t in (1, 2, 3)]}
        new = {key: [sample(kind="bloom-filter", entries=None)]}
        _, tables = matched.calculate(new, old)
        entries = [r for r in tables["operation-memory.csv"] if r["metric"] == "state.entries"]
        self.assertEqual(len(entries), 3)
        self.assertTrue(all(r["old"] is None and r["new"] is None and r["delta"] is None and r["change"] == "unavailable" for r in entries))

    def test_missing_counter_is_not_zero_filled(self):
        a, b = sample(), sample()
        b["memory_after"] = snapshot()
        b["memory_after"]["state"]["counters"].append(["new_metric", 7])
        rows = matched.memory_comparison(KEY, [a] * 3, [b], "after")
        row = next(r for r in rows if r["metric"] == "counter.new_metric")
        self.assertIsNone(row["old"])
        self.assertEqual(row["new"], 7)
        self.assertIsNone(row["delta"])
        self.assertEqual(row["change"], "added metric")

    def test_only_nodestore_request_identity_bytes_normalize(self):
        a = sample(kind="node-store")
        a["steps"][0]["request"]["ids"] = [[1] * 32]
        b = copy.deepcopy(a)
        b["steps"][0]["request"]["ids"] = [[2] * 32]
        self.assertEqual(matched.request_contract(a), matched.request_contract(b))
        b["steps"][0]["request"]["keys"] = [6]
        self.assertNotEqual(matched.request_contract(a), matched.request_contract(b))
        b = copy.deepcopy(a)
        b["steps"][0]["request"]["ids"] = [[2] * 16]
        self.assertNotEqual(matched.request_contract(a), matched.request_contract(b))
        a["kind"] = b["kind"] = "hash-map"
        self.assertNotEqual(matched.request_contract(a), matched.request_contract(b))

    def test_changed_request_or_entry_contract_rejected(self):
        old = {KEY: [sample(trial=t) for t in (1, 2, 3)]}
        for kind in ("request", "unit", "entries", "prepare"):
            new = {KEY: [sample()]}
            row = new[KEY][0]
            if kind == "request": row["steps"][0]["request"]["keys"] = [7]
            elif kind == "unit": row["unit"] = "different"
            elif kind == "entries": row["memory_after"] = snapshot(11)
            else: row["prepare"] = [{"keys": [8]}]
            with self.subTest(kind=kind), self.assertRaisesRegex(ValueError, "logical request"):
                matched.calculate(new, old)

    def wording_pair(self):
        source = {"runner/src/bin/api.rs": "old-source", "api-coverage.json": "catalog"}
        pin = dict(runner_sha256="old-runner", candidate_runner_sha256="new-runner",
                   benchmark_source_sha256=source,
                   candidate_benchmark_source_sha256=dict(source, **{"runner/src/bin/api.rs": "new-source"}),
                   editorial_successor=dict(workload_field="hash_split_probe", old_text="old description", new_text="new description"))
        raw = dict(metric="body", memory_metric="snapshots", fixture="fixed",
                   workload={"fixed": 1, "hash_split_probe": "old description"},
                   provenance=dict(pocketic_sha256="server", pocketic_version="16", runner_sha256="old-runner", toolchain="rust",
                                   source_manifest=dict(source, **{"../ver1/impl.rs": "old-implementation"})))
        candidate = copy.deepcopy(raw)
        candidate["workload"]["hash_split_probe"] = "new description"
        candidate["provenance"]["runner_sha256"] = "new-runner"
        candidate["provenance"]["source_manifest"].update(pin["candidate_benchmark_source_sha256"])
        candidate["provenance"]["source_manifest"]["../ver1/impl.rs"] = "optimized"
        return raw, candidate, pin

    def test_exact_directional_wording_pair_preserves_raw(self):
        raw, candidate, pin = self.wording_pair()
        originals = copy.deepcopy((raw, candidate, pin))
        matched.compatible(candidate, raw, {"catalog": 1}, {"catalog": 1}, pin)
        self.assertEqual((raw, candidate, pin), originals)

    def test_protocol_fixture_or_runner_changes_rejected(self):
        raw, candidate, pin = self.wording_pair()
        for field in ("runner_sha256", "pocketic_sha256", "pocketic_version", "toolchain"):
            bad = copy.deepcopy(candidate)
            bad["provenance"][field] = "changed"
            with self.subTest(field=field), self.assertRaisesRegex(ValueError, "runner/runtime"):
                matched.compatible(bad, raw, {}, {}, pin)
        for field in ("metric", "memory_metric", "fixture"):
            bad = copy.deepcopy(candidate)
            bad[field] = "changed"
            with self.subTest(field=field), self.assertRaisesRegex(ValueError, "measurement/workload"):
                matched.compatible(bad, raw, {}, {}, pin)
        for path in ("runner/src/bin/api.rs", "api-coverage.json", "new-fixture.rs"):
            bad = copy.deepcopy(candidate)
            bad["provenance"]["source_manifest"][path] = "changed"
            with self.subTest(path=path), self.assertRaisesRegex(ValueError, "fixture/catalog"):
                matched.compatible(bad, raw, {}, {}, pin)
        with self.assertRaisesRegex(ValueError, "coverage"):
            matched.compatible(candidate, raw, {"catalog": 2}, {"catalog": 1}, pin)

    def test_only_exact_workload_field_replacement_allowed(self):
        raw, candidate, pin = self.wording_pair()
        for field, value in (("hash_split_probe", "old description"), ("hash_split_probe", "almost new"),
                             ("fixed", 2), ("new-field", 3)):
            bad = copy.deepcopy(candidate)
            bad["workload"][field] = value
            with self.subTest(field=field, value=value), self.assertRaisesRegex(ValueError, "workload"):
                matched.compatible(bad, raw, {}, {}, pin)
        bad = copy.deepcopy(raw)
        bad["workload"]["hash_split_probe"] = "new description"
        with self.assertRaisesRegex(ValueError, "predecessor"):
            matched.compatible(candidate, bad, {}, {}, pin)

    def test_predecessor_runner_or_source_is_not_a_candidate(self):
        raw, candidate, pin = self.wording_pair()
        candidate["provenance"]["runner_sha256"] = raw["provenance"]["runner_sha256"]
        with self.assertRaisesRegex(ValueError, "binary pair"):
            matched.compatible(candidate, raw, {}, {}, pin)
        candidate["provenance"]["runner_sha256"] = pin["candidate_runner_sha256"]
        candidate["provenance"]["source_manifest"] = raw["provenance"]["source_manifest"]
        with self.assertRaisesRegex(ValueError, "fixture/catalog"):
            matched.compatible(candidate, raw, {}, {}, pin)

    def test_pinned_baseline_metadata(self):
        pin = matched.baseline_metadata(matched.ROOT / "research/artifacts/2026-10-17-round8/baseline.json")
        self.assertEqual(pin["baseline_commit"], "80b18c3033a065ad1305d2163fa5f6d3c4932197")
        self.assertEqual(pin["baseline_trials"], 3)
        self.assertEqual(len(matched.full_cohorts(pin)), 78)


    def test_previous_or_superseded_pin_is_rejected(self):
        for relative in ("research/artifacts/2026-10-17-round7/baseline.json",
                         "research/artifacts/2026-10-17-round6/baseline.json",
                         "research/artifacts/2026-10-17-round6/baseline-initial-e4ea811f.json"):
            with self.subTest(pin=relative), self.assertRaisesRegex(ValueError, "exact reviewed round-8 pin"):
                matched.baseline_metadata(matched.ROOT / relative)

    def test_screen_and_confirmation_require_all_three_sizes(self):
        for mode in ("screen", "confirm"):
            for sizes in ((100,), (100, 100000), (100, 10000, 100000)):
                selected = [["cell", placement, size] for placement in ("retained", "stable") for size in sizes]
                args = SimpleNamespace(mode=mode, profile=Path("profile.json"), baseline_metadata=Path("baseline.json"))
                with self.subTest(mode=mode, sizes=sizes), \
                     patch.object(matched, "baseline_metadata", return_value={"baseline_kinds": ["cell"]}), \
                     patch.object(matched, "read", return_value=selected), \
                     patch.object(matched, "load_baseline", side_effect=RuntimeError("profile accepted")) as load:
                    if len(sizes) == 3:
                        with self.assertRaisesRegex(RuntimeError, "profile accepted"):
                            matched.compare(args)
                        load.assert_called_once()
                    else:
                        with self.assertRaisesRegex(ValueError, "require all three sizes"):
                            matched.compare(args)
                        load.assert_not_called()


if __name__ == "__main__":
    unittest.main()
