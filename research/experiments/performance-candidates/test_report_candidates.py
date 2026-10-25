#!/usr/bin/env python3
"""Lightweight report checks; no builds, benchmark execution or evidence writes."""
import copy
import importlib.util
from pathlib import Path
import unittest
from unittest.mock import patch

SPEC = importlib.util.spec_from_file_location("candidate_report_tested", Path(__file__).with_name("report-candidates.py"))
report = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(report)


class ReportTest(unittest.TestCase):
    def fixture(self):
        key = ("map", "retained", 100000, "get")
        def sample(body, inner):
            return dict(instructions=body, loop_instructions=inner, operations=1, unit="entry", messages=1)
        candidate = {key: [sample(80, 60)]}
        references = {"baseline": {key: [sample(n, 50) for n in (90, 100, 300)]}}
        row = dict(kind="map", placement="retained", size="100000", operation="get", reference="baseline",
                   candidate_trials="1", reference_trials="3", operations="1", unit="entry", messages="1",
                   old_instructions="100", new_instructions="80", delta_instructions="-20", percent_instructions="-20",
                   old_loop_instructions="50", new_loop_instructions="60", delta_loop_instructions="10", percent_loop_instructions="20")
        return candidate, references, row

    def test_independent_medians_and_complete_csv(self):
        candidate, references, row = self.fixture()
        report.verify_csv([row], candidate, references)
        for mutation in ("missing", "duplicate", "baseline-trial-one", "trial-count", "workload", "delta"):
            changed = copy.deepcopy(row)
            rows = [changed]
            if mutation == "missing": rows = []
            elif mutation == "duplicate": rows *= 2
            elif mutation == "baseline-trial-one": changed["old_instructions"] = "90"
            elif mutation == "trial-count": changed["reference_trials"] = "1"
            elif mutation == "workload": changed["unit"] = "batch"
            else: changed["delta_loop_instructions"] = "0"
            with self.assertRaises(ValueError, msg=mutation):
                report.verify_csv(rows, candidate, references)

    def test_inner_regression_is_not_hidden_by_body_improvement(self):
        _, _, row = self.fixture()
        self.assertEqual(report.regressions([row]), [row])
        row["delta_loop_instructions"] = "-10"
        self.assertEqual(report.regressions([row]), [])

    def test_frozen_points_and_distribution_completeness(self):
        path = report.ROOT / "research/artifacts/2026-10-17-performance-candidates/allocator-handoff/points-comparison.json"
        summary, rows, _ = report.load_points(path)
        self.assertEqual(len(rows), 104)
        original_read = report.gate.read
        for mutation in ("missing", "duplicate", "wrong-median"):
            bad = copy.deepcopy(summary)
            if mutation == "missing": bad["position_distributions"].pop()
            elif mutation == "duplicate": bad["position_distributions"][-1] = bad["position_distributions"][0]
            else: bad["position_distributions"][0]["old_instructions"]["median"] += 1
            def read(source, bad=bad):
                return bad if Path(source) == path else original_read(source)
            with patch.object(report.gate, "read", side_effect=read):
                with self.assertRaises(ValueError, msg=mutation):
                    report.load_points(path)


if __name__ == "__main__":
    unittest.main()
