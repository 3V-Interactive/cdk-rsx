"""Calculation contracts only; synthetic samples are never published as measurements."""
import importlib.util
import os
from pathlib import Path
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

SPEC = importlib.util.spec_from_file_location("report_suite", Path(__file__).with_name("report-suite.py"))
report = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(report)


def snapshot(entries, allocated=20):
    return {"wasm_capacity_bytes": 65536, "stable_capacity_bytes": 65536, "total_capacity_bytes": 131072,
            "state": {"entries": entries, "counters": [["allocated_block_bytes", allocated]]}}


def sample(kind="map", trial=1, body=100, inner=80, entries=100):
    return dict(kind=kind, placement="retained", size=100, operation="populate", trial=trial,
                operations=100, unit="entry", messages=1, methods=[], instructions=body, loop_instructions=inner,
                memory_before=snapshot(0 if entries is not None else None), memory_after=snapshot(entries))


KEY = ("map", "retained", 100, "populate")
BLOOM = ("bloom-filter", "stable", 100, "populate")


class AbsoluteContracts(unittest.TestCase):
    def test_absolute_intervals_and_no_historical_numeric_columns(self):
        groups = {KEY: [sample(trial=t, body=n, inner=81) for t, n in enumerate((80, 90, 100), 1)],
                  BLOOM: [sample("bloom-filter", t, 200, 150, None) for t in (1, 2, 3)]}
        rows = report.instruction_rows(groups)
        self.assertEqual(len(rows), 2)
        item = next(r for r in rows if r["kind"] == "map")
        self.assertEqual(item["instructions_median"], 90)
        self.assertEqual(item["loop_instructions_median"], 81)
        self.assertEqual(item["instructions_spread"], 20)
        self.assertFalse(any(name.startswith(("old_", "new_", "delta_", "percent_", "baseline_")) for row in rows for name in row))

    def test_null_entries_and_missing_memory_never_become_zero(self):
        groups = {KEY: [sample(trial=t) for t in (1, 2, 3)],
                  BLOOM: [sample("bloom-filter", t, entries=None) for t in (1, 2, 3)]}
        rows = report.memory_rows(groups, populations=True)
        bloom = next(r for r in rows if r["kind"] == "bloom-filter" and r["metric"] == "state.entries")
        self.assertIsNone(bloom["median"])
        self.assertFalse(bloom["available"])
        absent = report.memory_stats([snapshot(100)] * 3, "counter.absent")
        self.assertIsNone(absent["median"])
        self.assertFalse(absent["available"])
        self.assertEqual(report.number(None), "unavailable")

    def test_trial_variation_is_reported_and_mixed_availability_rejected(self):
        values = [snapshot(100, n) for n in (10, 12, 14)]
        self.assertEqual(report.memory_stats(values, "counter.allocated_block_bytes"),
                         dict(available=True, median=12, min=10, max=14, repeated=False))
        with self.assertRaisesRegex(ValueError, "availability varies"):
            report.memory_stats([snapshot(100), snapshot(None)], "state.entries")

    def test_reviewed_history_pin_and_path_independence(self):
        saved = report.lineage(report.ROOT / "research/artifacts/2026-10-17-new-collections/baseline.json")
        self.assertEqual(saved["baseline_commit"], "3c6aacb62e2199a9c9277ce7dd85db4db698b943")
        absolute = Path(__file__).resolve()
        relative = Path(os.path.relpath(absolute))
        self.assertEqual(report.records([absolute, relative]), report.records([absolute]))

    def test_render_keeps_every_case_and_explicit_absolute_scope(self):
        groups = {KEY: [sample(trial=t, body=90, inner=81) for t in (1, 2, 3)],
                  BLOOM: [sample("bloom-filter", t, body=200, inner=150, entries=None) for t in (1, 2, 3)]}
        tables = {"instructions.csv": report.instruction_rows(groups),
                  "population-memory.csv": report.memory_rows(groups, populations=True),
                  "operation-memory.csv": report.memory_rows(groups, populations=False)}
        with tempfile.TemporaryDirectory(dir=Path(__file__).parent) as temporary:
            directory = Path(temporary)
            full = directory / "full.md"
            full.write_text("[api.json.gz](contract.json.gz)\n")
            decision = directory / "decision.md"
            decision.write_text("Synthetic renderer contract only.\n")
            summary = dict(cases=2, samples=6, kinds=["map", "bloom-filter"], trials=3,
                           historical_lineage=dict(commit="contract", metadata=report.record(decision), api=report.record(decision)),
                           metric="body/inner", memory_metric="snapshots", inputs=[], tables={},
                           candidate={"path": str((directory / "contract.json.gz").relative_to(report.ROOT))},
                           exact_counter_repetition=True, exact_population_memory_repetition=True,
                           workload={name: "new-only trace" for name in ("new_collection_trace", "radix_auxiliary_trace", "hash_split_probe", "bloom_size_unit")})
            (directory / "summary.json").write_text("{}\n")
            args = SimpleNamespace(summary=directory, full_report=full, decision_record=decision,
                                   qualification=[f"native={decision}", f"ic={decision}"], output=directory / "never-written.md")
            with patch.object(report, "load_summary", return_value=(summary, tables)):
                rendered = report.render(args)
            self.assertIn("| map / retained | 100 | populate | 100 / entry | 1 | 90 | 81 |", rendered)
            self.assertIn("| bloom-filter / stable | 100 | populate | 100 / entry | 1 | 200 | 150 |", rendered)
            self.assertIn("| bloom-filter / stable | 100 | unavailable |", rendered)
            self.assertIn("**absolute results**", rendered)
            self.assertIn("no nine-family before/after percentage", rendered)
            self.assertFalse(args.output.exists())


if __name__ == "__main__":
    unittest.main()
