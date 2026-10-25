#!/usr/bin/env python3
"""Offline checks against completed gates; render in memory without publishing."""
import copy
import importlib.util
from pathlib import Path
import unittest
from unittest.mock import patch

SPEC = importlib.util.spec_from_file_location("round_no_point_report", Path(__file__).with_name("report-gate.py"))
report = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(report)
PIN = report.ROOT / "research/artifacts/2026-10-17-round2/baseline.json"
RTREE = report.ROOT / "bench/results/2026-10-17-round2-rtree-access"
SEQUENCE = report.ROOT / "bench/results/2026-10-17-round2-sequence-windows"


class GateReportTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.rtree = report.load(RTREE, PIN)

    def test_actual_gate_scope_and_no_points(self):
        output = Path(__file__).with_name("unpublished-test-output.md")
        with patch.object(report, "load", return_value=self.rtree):
            rendered = report.render(RTREE, PIN, output)
        self.assertFalse(output.exists())
        self.assertIn("132 complete-catalog cases and 132 verified samples", rendered)
        self.assertIn("No Map point evidence is included and no Map point rerun is claimed", rendered)
        self.assertIn("repeatability is unestablished", rendered)
        self.assertIn("decoded cursors readmit their frames", rendered)
        residuals = rendered.split("## Every regression in body or inner — baseline", 1)[1].split("## Population memory", 1)[0]
        self.assertEqual(sum(line.startswith("|") for line in residuals.splitlines()) - 2, 31)
        self.assertIn("114 of 114 population-memory comparison rows are unchanged", rendered)

    def test_rejects_wrong_base_identity(self):
        _, summary, identity, rows, memory = self.rtree
        for key, value in (("baseline_commit", "0" * 40),
                           ("baseline_api", "bench/results/2026-10-16-234007/merged/api.json")):
            bad = copy.deepcopy(identity); bad[key] = value
            with patch.object(report.report, "load_gate_report", return_value=(summary, bad, rows, memory, {}, {})):
                with self.assertRaisesRegex(ValueError, "different baseline"):
                    report.load(RTREE, PIN)

    def test_reports_inner_only_regression_and_memory_delta(self):
        data = copy.deepcopy(self.rtree)
        row = data[3][0]
        row.update(delta_instructions="-10", delta_loop_instructions="1")
        memory = data[4][0]
        memory.update(old="100", new="120", delta="20")
        with patch.object(report, "load", return_value=data):
            rendered = report.render(RTREE, PIN, Path(__file__).with_name("unpublished-test-output.md"))
        residuals = rendered.split("## Every regression in body or inner — baseline", 1)[1].split("## Population memory", 1)[0]
        self.assertIn(f"| {row['kind']} / {row['placement']} | {report.number(row['size'])} | {row['operation']} |", residuals)
        self.assertIn("113 of 114 population-memory comparison rows are unchanged", rendered)
        self.assertIn("| 100 | 120 | 20 |", rendered)

    def test_sequence_catalog_is_derived_and_complete(self):
        data = report.load(SEQUENCE, PIN)
        _, summary, _, rows, memory = data
        self.assertEqual((len(summary["cohorts"]), summary["case_rows"], summary["samples"]), (18, 588, 588))
        self.assertEqual(report.round_report.counts(rows, "instructions"), "24 / 564 / 0")
        self.assertEqual(report.round_report.counts(rows, "loop_instructions"), "24 / 564 / 0")
        self.assertEqual(len(memory), 342)
        with patch.object(report, "load", return_value=data):
            rendered = report.render(SEQUENCE, PIN, Path(__file__).with_name("unpublished-test-output.md"))
        residuals = rendered.split("## Every regression in body or inner — baseline", 1)[1].split("## Population memory", 1)[0]
        self.assertEqual(sum(line.startswith("|") for line in residuals.splitlines()) - 2, 564)
        self.assertIn("get_hit_batch32", rendered)


if __name__ == "__main__":
    unittest.main()
