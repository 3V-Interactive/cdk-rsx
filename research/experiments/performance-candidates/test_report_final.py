#!/usr/bin/env python3
"""Small offline checks for the final report's baseline and presentation guards."""
import importlib.util
import copy
from pathlib import Path
import unittest
from unittest.mock import patch

SPEC = importlib.util.spec_from_file_location("final_report_tested", Path(__file__).with_name("report-final.py"))
report = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(report)


class FinalReportTest(unittest.TestCase):
    def test_rejects_older_baseline_before_loading_samples(self):
        with patch.object(report.gate, "read", return_value={"baseline": {"sha256": "old205256"}}):
            with self.assertRaisesRegex(ValueError, "exact accepted234007"):
                report.load_full(Path("unused"))

    def test_missing_qualification_is_not_a_placeholder(self):
        with self.assertRaisesRegex(ValueError, "missing repository-local evidence"):
            report.labeled_path("ic=does-not-exist/qualification.json")
        label, path = report.labeled_path("native=" + str(Path(__file__).resolve()))
        self.assertEqual(label, "native")
        self.assertEqual(path, Path(__file__).resolve())

    def test_body_inner_counts_and_complete_regressions(self):
        rows = [dict(kind="map", placement="stable", size="100000", operation=str(i),
                     delta_instructions=str(body), delta_loop_instructions=str(inner))
                for i, (body, inner) in enumerate(((-10, 5), (20, -5), (0, 0)))]
        self.assertEqual(report.counts(rows, "instructions"), "1 / 1 / 1")
        self.assertEqual(report.counts(rows, "loop_instructions"), "1 / 1 / 1")
        self.assertEqual(len(report.report.regressions(rows)), 2)

    def test_explicit_test_refreeze_identity_and_rejections(self):
        folder = report.ROOT / "research/artifacts/2026-10-17-optimized-store"
        receipt_path = folder / "test-only-refreeze.json"
        receipt = report.gate.read(receipt_path)
        points, _, point_raw = report.report.load_points(folder / "points-comparison.json")
        run = report.ROOT / receipt["final_benchmark_compiler_and_Wasm_identity_check"]["new_run"]
        plan = report.gate.read(run / "parallel-plan.json")
        raw = {"provenance": {"source_manifest": report.gate.read(run / "source-manifest.json"), "runner_sha256": plan["runner_sha256"]},
               "artifacts": {Path(p).stem: {"sha256": h} for p, h in plan["artifacts"].items()}}
        report.validate_test_refreeze(receipt_path, run / "merged/api.json", raw, points, point_raw)
        original_read = report.gate.read
        for mutation in ("production-change", "compiler-audit", "point-evidence"):
            bad = copy.deepcopy(receipt)
            if mutation == "production-change": bad["changed_source_inputs"].append("ver1/crates/cdk-rsx-store/src/storage.rs")
            elif mutation == "compiler-audit": bad["final_benchmark_compiler_and_Wasm_identity_check"]["compiler_input_audit_sha256"] = "wrong"
            else: bad["point_evidence"]["new-stable"]["sha256"] = "wrong"
            def read(path, bad=bad):
                return bad if Path(path) == receipt_path else original_read(path)
            with patch.object(report.gate, "read", side_effect=read):
                with self.assertRaises(ValueError, msg=mutation):
                    report.validate_test_refreeze(receipt_path, run / "merged/api.json", raw, points, point_raw)
        with self.assertRaisesRegex(ValueError, "different final run"):
            report.validate_test_refreeze(receipt_path, run / "wrong/merged/api.json", raw, points, point_raw)
        changed = copy.deepcopy(raw); changed["artifacts"]["map-retained"]["sha256"] = "wrong"
        with self.assertRaisesRegex(ValueError, "final actual Wasm set differs"):
            report.validate_test_refreeze(receipt_path, run / "merged/api.json", changed, points, point_raw)


if __name__ == "__main__":
    unittest.main()
