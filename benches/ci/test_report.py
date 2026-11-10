"""Regression and trust-boundary tests for benchmark summaries."""
import copy
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch


def module(name):
    spec = importlib.util.spec_from_file_location("ci_benchmark_" + name, Path(__file__).with_name(name + ".py"))
    value = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(value)
    return value


report, runner, comment = module("report"), module("run"), module("comment")
BASE, HEAD, HASH = "a" * 40, "b" * 40, "c" * 64
URL = "https://github.com/Neutrinomic/cdk-rsx-harness/actions/runs/123"


def sample(commit=BASE, instruction="100", work=HASH):
    return {"schema": "newstack-pr-bench-v1", "status": "passed", "suite": "crypto", "sourceCommit": commit,
            "sdkTree": BASE, "sourceUnchanged": True, "sourceClosureSha256": HASH,
            "sourceClean": True, "sourceCommitKind": "clean-head", "wasmSha256": HASH,
            "serverSha256": report.CONFIG["pocketIcSha256"], "planSha256": HASH, "runnerSha256": HASH,
            "workloadSha256": HASH, "wasmBytes": 1000,
            "work": {"operations": 100}, "rows": [{"id": "sha256/256B/N100/sample1", "workSha256": work,
            "metrics": {"instructions": instruction, "heapCapacityBytes": "65536"}}]}


class Comparison(unittest.TestCase):
    def test_large_instruction_totals_remain_exact(self):
        result = report.compare(sample(instruction="10000000000000000000"), sample(HEAD, "11000000000000000000"))
        self.assertEqual(report.Decimal(result["rows"][0]["deltaPercent"]["instructions"]), 10)
        self.assertEqual(len(result["warnings"]), 1)

    def test_threshold_warning_does_not_fail_correctness(self):
        self.assertEqual(report.compare(sample(), sample(HEAD, "104"))["status"], "warning")
        self.assertEqual(report.compare(sample(), sample(HEAD, "103"))["status"], "passed")

    def test_zero_baseline_and_new_cost(self):
        self.assertEqual(report.change("0", "0"), 0)
        self.assertIsNone(report.change("0", "1"))
        self.assertEqual(report.compare(sample(instruction="0"), sample(HEAD, "1"))["status"], "warning")

    def test_work_or_population_mismatch_refused(self):
        for key, value in (("workloadSha256", "d" * 64), ("serverSha256", "d" * 64),
                           ("runnerSha256", "d" * 64), ("work", {"operations": 99})):
            candidate = sample(HEAD)
            candidate[key] = value
            with self.subTest(key=key), self.assertRaises(ValueError):
                report.compare(sample(), candidate)
        candidate = sample(HEAD)
        candidate["rows"] = []
        with self.assertRaises(ValueError):
            report.compare(sample(), candidate)

    def test_same_recipe_different_result_refused(self):
        with self.assertRaises(ValueError):
            report.compare(sample(), sample(HEAD, work="d" * 64))

    def test_cost_counters_do_not_change_logical_work(self):
        a = runner.clean_work({"count": 32, "checksum": "77", "measurement": {"body_instructions": "100"}, "temporary_blocks": 1})
        b = runner.clean_work({"count": 32, "checksum": "77", "measurement": {"body_instructions": "200"}, "temporary_blocks": 3})
        self.assertEqual(a, b)
        self.assertNotEqual(a, runner.clean_work({"count": 31, "checksum": "77"}))

    def test_metric_coverage_mismatch_refused(self):
        candidate = sample(HEAD)
        del candidate["rows"][0]["metrics"]["heapCapacityBytes"]
        with self.assertRaises(ValueError):
            report.compare(sample(), candidate)


class Validation(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.path = Path(self.directory.name) / "report.json"

    def load(self, value):
        self.path.write_text(json.dumps(value))
        return report.load(self.path, "crypto", BASE)

    def test_valid_report(self):
        self.assertEqual(self.load(sample())["sourceCommit"], BASE)

    def test_missing_failed_or_wrong_revision_rejected(self):
        for key, value in (("status", "failed"), ("sourceCommit", HEAD), ("serverSha256", "d" * 64), ("rows", []),
                           ("sourceClean", False), ("sourceUnchanged", False), ("sourceCommitKind", "head-with-local-changes")):
            candidate = sample()
            candidate[key] = value
            with self.subTest(key=key), self.assertRaises(ValueError):
                self.load(candidate)

    def test_artifact_cannot_inject_markdown_or_metrics(self):
        for bad in ("@everyone", "x|[bad](https://example.com)", "<script>alert(1)</script>", "x\nmalicious"):
            candidate = sample()
            candidate["rows"][0]["id"] = bad
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                self.load(candidate)
        for bad in ("NaN", "Infinity", "-1", "1e1000000", "123 [click](https://example.com)"):
            candidate = sample(instruction=bad)
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                self.load(candidate)

    def test_duplicate_rows_and_symlinks_rejected(self):
        candidate = sample()
        candidate["rows"] *= 2
        with self.assertRaises(ValueError):
            self.load(candidate)
        self.path.unlink()
        target = self.path.with_name("data.json")
        target.write_text(json.dumps(sample()))
        self.path.symlink_to(target)
        with self.assertRaises(ValueError):
            report.load(self.path, "crypto", BASE)

    def test_missing_reports_are_explicit_failure(self):
        result, markdown = report.summarize(Path(self.directory.name), BASE, HEAD, URL)
        self.assertEqual(result["status"], "failed")
        self.assertEqual(markdown.count("incomplete or unmatched"), 4)
        self.assertNotIn("improved", markdown)

    def test_complete_summary(self):
        for role, commit in (("base", BASE), ("head", HEAD)):
            for suite in report.CONFIG["suites"]:
                path = Path(self.directory.name) / f"bench-{role}-{suite}" / "report.json"
                path.parent.mkdir()
                value = sample(commit, "104" if role == "head" else "100")
                value["suite"] = suite
                path.write_text(json.dumps(value))
        result, markdown = report.summarize(Path(self.directory.name), BASE, HEAD, URL)
        self.assertEqual(result["status"], "warning")
        self.assertEqual(len(result["suites"]), 4)
        self.assertIn("+4.00%", markdown)
        self.assertIn("**4**", markdown)


class CommentTrust(unittest.TestCase):
    def setUp(self):
        self.current = {"number": 4, "state": "open", "head": {"sha": HEAD},
                        "base": {"sha": BASE, "repo": {"full_name": comment.REPOSITORY}}}
        self.run = {"name": "Benchmarks", "path": ".github/workflows/benchmarks.yml", "event": "pull_request",
                    "repository": {"full_name": comment.REPOSITORY},
                    "pull_requests": [{"number": 4, "head": {"sha": HEAD}, "base": {"sha": BASE}}]}

    def test_matching_associated_open_pr(self):
        self.assertEqual(comment.associated_pr(self.run, self.current), (BASE, HEAD))

    def test_stale_or_closed_comparison_does_not_overwrite(self):
        for field in ("head", "base"):
            candidate = copy.deepcopy(self.current)
            candidate[field]["sha"] = "d" * 40
            self.assertIsNone(comment.associated_pr(self.run, candidate))
        self.current["state"] = "closed"
        self.assertIsNone(comment.associated_pr(self.run, self.current))

    def test_unassociated_or_wrong_origin_rejected(self):
        self.run["pull_requests"] = []
        self.assertIsNone(comment.associated_pr(self.run, self.current))
        self.run["event"] = "pull_request_target"
        with self.assertRaises(ValueError):
            comment.associated_pr(self.run, self.current)


class RawNormalization(unittest.TestCase):
    """Shapes mirror the maintained runner/auditor public result contracts."""
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.root = Path(self.directory.name)

    def write(self, name, value):
        (self.root / name).write_text(json.dumps(value))

    def test_heavy16_full_trace_and_latency_fields(self):
        self.write("heavy16-audit.json", {"status": "PASS", "exact_work": {"rootWorkflows": 18000, "workflowSteps": 594000},
            "complete": {"replicated": {"instructions": "900000000000", "pageAccessInstructions": "1000000"}},
            "workflow_latency_millis": {"p95": 1200}, "complete_millis": 24000, "physical_calls": 2000,
            "memory_after_drain": {"wasm_memory_size": 100000000, "stable_memory_size": 0}})
        rows, work = runner.normalized("heavy16", self.root)
        self.assertEqual(rows[0]["metrics"]["instructions"], "900000000000")
        self.assertEqual(rows[0]["metrics"]["workflowLatencyP95Millis"], "1200")
        self.assertEqual(work["workflowSteps"], 594000)

    def test_crypto_and_compression_actual_sample_fields(self):
        for suite in ("crypto", "compression"):
            row = {"batch": 100, "case_id": "sha256-optimized", "message_len": 256} if suite == "crypto" else {
                "batch": 32, "name": "repeat-128", "direction": "compress", "buffer": "cohort"}
            endpoint = {"instructions": 1234, "heapPageInstructions" if suite == "crypto" else "pageAccessInstructions": 80000}
            value = {"status": "PASS", "plannedRows": 1, "measuredRows": 1,
                "results": [{"status": "measured", "row": row,
                    "samples": [{"ok": True, "reply": {"ok": True, "logical_operations": row["batch"], "written": [128] * row["batch"]}, "endpoint": endpoint}] * 2,
                    "footprintAfter": {"heap_capacity_bytes": "65536"}}]}
            self.write("results.json", value)
            rows, work = runner.normalized(suite, self.root)
            self.assertEqual(len(rows), 2)
            self.assertEqual(rows[0]["metrics"]["heapPageInstructions"], "80000")
            value["results"][0]["samples"] = []
            self.write("results.json", value)
            with self.assertRaises(ValueError):
                runner.normalized(suite, self.root)

    def test_graph_mean_and_mixed_update_scope(self):
        self.write("result.json", {"status": "PASS", "samples": 2, "vertices": 128,
            "protocol": {"name": "bounded-performance-screen-v1"}, "rows": [{"layout": "packed", "shape": "sparse",
                "name": "mixed-upsert-remove-read", "instructions": {"mean": "900.5"}, "samples": 2,
                "physicalUpdatesPerStep": 2, "logicalMutationsPerStep": 8, "logicalLookupsPerStep": 32,
                "inputs": [], "replies": [{"mutation": {"revision": "9"}, "lookup": {"checksum": "11"}}]}]})
        rows, _ = runner.normalized("collections", self.root)
        self.assertEqual(rows[0]["metrics"]["instructions"], "900.5")
        original = rows[0]["workSha256"]
        value = json.loads((self.root / "result.json").read_text())
        value["rows"][0]["physicalUpdatesPerStep"] = 1
        self.write("result.json", value)
        self.assertNotEqual(original, runner.normalized("collections", self.root)[0][0]["workSha256"])

    def test_host_workload_changes_affect_identity(self):
        path = self.root / "benches/rrt/host/load.mjs"
        path.parent.mkdir(parents=True)
        path.write_text("const RATE=1000; // cdk-rsx/ver1/crates\n")
        first = runner.workload_hash(self.root, "heavy16")
        path.write_text("const RATE=1000; // cdk-rsx/crates\n")
        self.assertEqual(first, runner.workload_hash(self.root, "heavy16"))
        path.write_text("const RATE=999; // cdk-rsx/crates\n")
        self.assertNotEqual(first, runner.workload_hash(self.root, "heavy16"))


class DownloadPin(unittest.TestCase):
    def test_bad_download_is_never_executed_or_installed(self):
        setup = module("setup")
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "pocket-ic"
            calls = []
            def fake_run(command, **kwargs):
                calls.append(command)
                Path(command[-1]).write_bytes(b"untrusted binary")
            with patch("sys.argv", ["setup.py", "--skip-runtime", "--output", str(path)]), patch.object(setup.subprocess, "run", fake_run):
                with self.assertRaisesRegex(ValueError, "checksum"):
                    setup.main()
            self.assertEqual(len(calls), 1)
            self.assertFalse(path.exists())
            self.assertFalse(path.with_suffix(".download").exists())

    def test_cached_binary_is_verified_before_execution(self):
        setup = module("setup")
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "pocket-ic"
            path.write_bytes(b"altered cache")
            with patch("sys.argv", ["setup.py", "--skip-runtime", "--output", str(path)]), patch.object(setup.subprocess, "run") as run:
                with self.assertRaisesRegex(ValueError, "checksum"):
                    setup.main()
                run.assert_not_called()


if __name__ == "__main__":
    unittest.main()
