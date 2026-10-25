#!/usr/bin/env python3
"""Offline evidence/guard checks; no builds, canister calls or published reports."""
import copy
import importlib.util
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

SPEC = importlib.util.spec_from_file_location("round2_final_report", Path(__file__).with_name("report-final.py"))
report = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(report)
PIN = report.ROOT / "research/artifacts/2026-10-17-round2/baseline.json"


class RoundBaselineTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.baseline = report.baseline_metadata(PIN)
        cls.api = report.gate.read(report.ROOT / cls.baseline["baseline_api"])
        cls.historical, _, cls.points = report.report.load_points(
            report.ROOT / cls.baseline["baseline_point_lineage"]["comparison"])

    def test_actual_pin_and_unchanged_historical_validator(self):
        self.assertEqual(self.baseline["baseline_commit"], "d8635bfe951e98561d0b25703155a030d6e7054d")
        self.assertEqual(report.gate.digest(report.core.__file__), "6116d1125908afce0122996877fea6db4f991c949e3b8dbbc76217f0eeec29cd")
        self.assertEqual(self.baseline["inputs"][self.baseline["baseline_api"]],
                         "3728d40d1ebe26763e3862278e0d406470abe1530689836ec342c056bed256bc")

    def test_rejects_modified_or_missing_pin(self):
        original_read = report.gate.read
        for mutation in ("hash", "missing-point", "missing-lineage"):
            bad = copy.deepcopy(self.baseline)
            if mutation == "hash":
                bad["inputs"][bad["baseline_api"]] = "0" * 64
            elif mutation == "missing-point":
                del bad["inputs"][bad["baseline_points"] + "/new-stable/results.json"]
            else:
                del bad["inputs"][bad["baseline_point_lineage"]["test_only_refreeze"]]
            with patch.object(report.gate, "read", side_effect=lambda p: bad if Path(p) == PIN else original_read(p)):
                with self.assertRaises(ValueError, msg=mutation):
                    report.baseline_metadata(PIN)

    def test_rejects_old_direction_before_sample_loading(self):
        with self.assertRaisesRegex(ValueError, "pinned full baseline"):
            report.load_full(report.ROOT / "research/artifacts/2026-10-17-optimized-store/comparison", self.baseline)

    def test_full_control_self_comparison_is_complete(self):
        # Recompute a disposable zero-delta comparison from existing actual raw
        # measurements. It is an offline tool check, never candidate evidence.
        with tempfile.TemporaryDirectory(prefix="offline-self-check-", dir=Path(__file__).parent) as temporary:
            subprocess.run([sys.executable, str(report.ROOT / "research/experiments/compact-access-bench/compare.py"),
                            self.baseline["baseline_api"], self.baseline["baseline_api"], temporary],
                           cwd=report.ROOT, check=True, capture_output=True, text=True)
            summary, rows, _, populations = report.load_full(Path(temporary), self.baseline)
            self.assertEqual((summary["rows"], summary["samples"]), (2004, 6012))
            self.assertFalse(report.report.regressions(rows))
            self.assertEqual(len(populations["baseline"]), 54)

    def test_historical_bridge_is_baseline_only(self):
        # In-memory provenance fixtures exercise the boundary only. They are
        # never serialized or represented as candidate measurements.
        comparison = {"evidence": {}}
        points = {}
        for placement in ("retained", "stable"):
            comparison["evidence"][f"old-{placement}"] = self.historical["evidence"][f"new-{placement}"]
            points[f"old-{placement}"] = self.points[f"new-{placement}"]
            points[f"new-{placement}"] = copy.deepcopy(self.points[f"new-{placement}"])
            points[f"new-{placement}"]["provenance"]["artifact_build"]["content"] = self.api["provenance"]["source_manifest"]
        api = {"baseline": self.api, "candidate": self.api}
        self.assertEqual(report.point_bindings(self.baseline, comparison, points, api),
                         report.ROOT / self.baseline["baseline_point_lineage"]["test_only_refreeze"])
        for mutation in ("candidate-source", "old-control", "candidate-artifact", "candidate-server"):
            bad_points, bad_comparison = copy.deepcopy(points), copy.deepcopy(comparison)
            if mutation == "candidate-source":
                bad_points["new-stable"]["provenance"]["artifact_build"]["content"] = {}
            elif mutation == "old-control":
                bad_comparison["evidence"]["old-stable"] = self.historical["evidence"]["old-stable"]
            elif mutation == "candidate-artifact":
                bad_points["new-stable"]["provenance"]["artifact"]["sha256"] = "wrong"
            else:
                bad_points["new-stable"]["provenance"]["pocketic_sha256"] = "wrong"
            with self.assertRaises(ValueError, msg=mutation):
                report.point_bindings(self.baseline, bad_comparison, bad_points, api)

    def test_both_counter_regressions_remain_visible(self):
        rows = [dict(kind="map", placement="stable", size="100000", operation=str(i),
                     delta_instructions=str(body), delta_loop_instructions=str(inner))
                for i, (body, inner) in enumerate(((-10, 5), (20, -5), (0, 0)))]
        self.assertEqual(report.counts(rows, "instructions"), "1 / 1 / 1")
        self.assertEqual(len(report.report.regressions(rows)), 2)


if __name__ == "__main__":
    unittest.main()
