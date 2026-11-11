#!/usr/bin/env python3
"""Result, comparison and trusted exact-base history contract tests."""
import copy
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "tools"))
import results

BASE, TESTED, PR_HEAD, HASH = "a" * 40, "b" * 40, "c" * 40, "d" * 64
CONTEXT = {"compiler": {"rustc": "pinned-rustc"}, "target": "wasm64-unknown-unknown", "features": [],
           "profile": {"optimization": 3, "lto": "thin"}, "flags": [], "runtime": HASH,
           "workload": {"seed": 42, "operations": 32}}


def benchmark(commit=TESTED, cost="100"):
    return {"suite": "crypto", "sourceCommit": commit, "status": "passed", "sourceClean": True,
            "sourceUnchanged": True, "sourceCommitKind": "clean-head", "sdkTree": BASE,
            "serverSha256": HASH, "workloadSha256": HASH, "wasmSha256": HASH, "sourceClosureSha256": HASH,
            "wasmBytes": 1000, "context": copy.deepcopy(CONTEXT), "work": {"operations": 32},
            "rows": [{"id": "sha256/sample1", "workSha256": HASH,
                      "metrics": {"instructions": cost, "heapCapacityBytes": "65536"}}]}


def dirty_benchmark():
    value = benchmark()
    value.update(sourceClean=False, sourceCommitKind="head-with-local-changes",
                 sourceBefore={"commit": TESTED, "trackedDiffSha256": HASH, "untracked": {"new.rs": HASH}})
    value["sourceAfter"] = copy.deepcopy(value["sourceBefore"])
    return value


def document(*tasks, source=None, **extra):
    return results.document({"source": source or {"commit": TESTED, "clean": True},
        "sourceUnchanged": True, "tasks": list(tasks), **extra}, base=BASE, pr_head=PR_HEAD, tested=TESTED)


class Documents(unittest.TestCase):
    def test_missing_execution_evidence_is_not_reported_as_a_dirty_checkout(self):
        value = document({"id": "checks:results", "status": "blocked"},
                         source={"commit": TESTED, "clean": False}, sourceUnchanged=None)
        text = results.summary(value)
        self.assertIn("Requested", text)
        self.assertNotIn("Tested", text)
        self.assertNotIn("with local changes", text)
        self.assertFalse(value["qualifiesSource"])

    def test_all_task_kinds_share_one_envelope_and_relative_logs(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            raw = {"source": {"commit": TESTED, "clean": True}, "sourceUnchanged": True,
                "tasks": [{"id": kind + ":one", "suite": kind, "status": "passed", "log": str(root / "logs" / kind)}
                          for kind in ("native", "host", "verification", "fuzz", "benchmark")]}
            value = results.write_results(raw, root, base=BASE, pr_head=PR_HEAD, tested=TESTED)
            self.assertEqual(value["schema"], results.SCHEMA)
            self.assertEqual(value["status"], "passed")
            self.assertTrue(value["qualifiesSource"])
            self.assertTrue(all(task["log"].startswith("logs/") for task in value["tasks"]))
            self.assertEqual(results.read_json(root / "results.json"), value)
            self.assertTrue((root / "summary.md").is_file())

    def test_owned_tasks_are_canonical_and_prerequisites_remain_detail(self):
        value = document({"id": "prepare:runtime", "status": "passed"}, {"id": "host:one", "status": "passed"}, ownedTasks=["host:one"])
        self.assertEqual([task["id"] for task in value["tasks"]], ["host:one"])
        self.assertEqual(value["detailReport"], "report.json")
        with self.assertRaisesRegex(ValueError, "Owned task missing"):
            document(ownedTasks=["missing"])

    def test_changed_source_cannot_pass_aggregate(self):
        value = document({"id": "native:one", "status": "passed"}, sourceUnchanged=False)
        self.assertEqual(value["status"], "failed")
        self.assertFalse(value["qualifiesSource"])

    def test_dirty_local_tests_can_pass_without_qualifying_a_commit(self):
        value = document({"id": "native:one", "status": "passed"}, source={"commit": TESTED, "clean": False})
        self.assertEqual(value["status"], "passed")
        self.assertFalse(value["qualifiesSource"])

    def test_comparison_failure_is_independent_of_measurement_success(self):
        value = document({"id": "bench:crypto", "status": "passed", "comparison": {"status": "blocked", "reason": "missing baseline"}})
        self.assertEqual(value["status"], "failed")

    def test_missing_and_duplicate_shard_tasks_fail(self):
        shard = document({"id": "native:one", "status": "passed"})
        value = results.merge([shard], expected_tasks=["native:one", "native:two"])
        self.assertEqual(value["status"], "failed")
        self.assertEqual(value["tasks"][1]["status"], "blocked")
        with self.assertRaisesRegex(ValueError, "Duplicate task"):
            results.merge([shard, shard])

    def test_no_workers_with_nonempty_plan_is_not_success(self):
        value = results.merge([], identity={"base": BASE, "prHead": PR_HEAD, "tested": TESTED}, expected_tasks=["native:missing"])
        self.assertEqual(value["status"], "failed")
        self.assertEqual(value["tasks"][0]["reason"], "Missing execution result")

    def test_empty_plan_has_successful_no_work_result(self):
        value = results.merge([], identity={"base": BASE, "prHead": PR_HEAD, "tested": TESTED}, expected_tasks=[])
        self.assertEqual(value["status"], "passed")
        self.assertEqual(value["tasks"], [])
        self.assertIn("No execution tasks", results.summary(value))

    def test_wrong_shard_revision_or_unexpected_population_rejected(self):
        shard = document({"id": "native:one", "status": "passed"})
        other = copy.deepcopy(shard)
        other["identity"]["base"] = "e" * 40
        with self.assertRaisesRegex(ValueError, "revisions differ"):
            results.merge([shard, other])
        with self.assertRaisesRegex(ValueError, "Unexpected task"):
            results.merge([shard], expected_tasks=[])

    def test_manifest_status_and_source_claims_cannot_lie(self):
        value = document({"id": "native:one", "status": "blocked"})
        value["status"] = "passed"
        with self.assertRaisesRegex(ValueError, "aggregate"):
            results.validate_document(value)
        value = document(source={"commit": TESTED, "clean": False})
        value["qualifiesSource"] = True
        with self.assertRaisesRegex(ValueError, "qualification"):
            results.validate_document(value)

    def test_summary_sanitizes_free_text_and_refuses_unsafe_ids(self):
        value = document({"id": "proof:one", "status": "blocked", "reason": "@everyone <img> | [click](https://example.com)"})
        text = results.summary(value)
        self.assertNotIn("@everyone", text)
        self.assertNotIn("<img>", text)
        self.assertNotIn("[click]", text)
        with self.assertRaises(ValueError):
            document({"id": "bad|<html>", "status": "passed"})

    def test_references_must_not_escape_the_result_directory(self):
        value = document({"id": "native:one", "status": "passed"})
        value["tasks"][0]["log"] = "../private"
        with self.assertRaisesRegex(ValueError, "relative"):
            results.validate_document(value)

    def test_duplicate_json_and_symlink_reports_are_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            p = Path(directory) / "results.json"
            p.write_text('{"schema":"one","schema":"two"}')
            with self.assertRaisesRegex(ValueError, "Duplicate JSON"):
                results.read_json(p)
            link = p.with_name("link.json")
            link.symlink_to(p)
            with self.assertRaisesRegex(ValueError, "linked"):
                results.read_json(link)


class MergeCommand(unittest.TestCase):
    def test_collector_packages_compact_details_and_names_the_separate_log_artifact(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            folder = root / "artifacts/run-results-2"
            folder.mkdir(parents=True)
            value = document({"id": "native:a", "status": "passed"}, ownedTasks=["native:a"])
            value["tasks"][0].update(log="logs/a.log", details="benchmarks/a/report.json")
            (folder / "results.json").write_text(json.dumps(value))
            (folder / "report.json").write_text('{"raw": true}')
            detail = folder / "benchmarks/a/report.json"
            detail.parent.mkdir(parents=True)
            detail.write_text('{"measurements": []}')
            plan = root / "plan.json"
            plan.write_text(json.dumps({"identity": value["identity"], "tasks": [{"id": "native:a"}]}))
            output = root / "summary"
            completed = subprocess.run([sys.executable, str(Path(results.__file__)), "merge", "--plan", str(plan),
                "--artifacts", str(root / "artifacts"), "--output", str(output)], capture_output=True, text=True)
            self.assertEqual(completed.returncode, 0, completed.stderr)
            merged = results.read_json(output / "results.json")
            task = merged["tasks"][0]
            self.assertNotIn("log", task)
            self.assertEqual(task["logArtifact"], {"name": "run-logs-2", "path": "logs/a.log", "retentionDays": 7})
            self.assertTrue((output / task["details"]).is_file())
            self.assertTrue((output / merged["detailReports"][0]).is_file())

    def test_cli_reports_missing_worker_as_blocked_and_nonzero(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            plan = root / "plan.json"
            plan.write_text(json.dumps({"identity": {"base": BASE, "prHead": PR_HEAD, "tested": TESTED},
                                        "tasks": [{"id": "native:missing"}]}))
            completed = subprocess.run([sys.executable, str(Path(results.__file__)), "merge", "--plan", str(plan),
                "--artifacts", str(root / "not-published"), "--output", str(root / "summary")], capture_output=True, text=True)
            self.assertEqual(completed.returncode, 1, completed.stderr)
            value = results.read_json(root / "summary/results.json")
            self.assertEqual(value["tasks"][0]["status"], "blocked")

    def test_ci_collector_rejects_local_dirty_results(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            plan = root / "plan.json"
            plan.write_text(json.dumps({"identity": {"base": BASE, "prHead": PR_HEAD, "tested": TESTED},
                                        "tasks": [{"id": "native:local"}]}))
            artifacts = root / "artifacts"
            artifacts.mkdir()
            value = document({"id": "native:local", "status": "passed"}, source={"commit": TESTED, "clean": False})
            (artifacts / "results.json").write_text(json.dumps(value))
            completed = subprocess.run([sys.executable, str(Path(results.__file__)), "merge", "--plan", str(plan),
                "--artifacts", str(artifacts), "--output", str(root / "summary")], capture_output=True, text=True)
            self.assertNotEqual(completed.returncode, 0)
            self.assertIn("clean unchanged source", completed.stderr)

    def test_cli_merges_each_owned_task_once(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            plan = root / "plan.json"
            plan.write_text(json.dumps({"identity": {"base": BASE, "prHead": PR_HEAD, "tested": TESTED},
                                        "tasks": [{"id": "native:a"}, {"id": "host:b"}]}))
            for index, name in enumerate(("native:a", "host:b")):
                value = document({"id": name, "status": "passed"}, {"id": "prepare:shared", "status": "passed"}, ownedTasks=[name])
                folder = root / "artifacts" / str(index)
                folder.mkdir(parents=True)
                (folder / "results.json").write_text(json.dumps(value))
            completed = subprocess.run([sys.executable, str(Path(results.__file__)), "merge", "--plan", str(plan),
                "--artifacts", str(root / "artifacts"), "--output", str(root / "summary")], capture_output=True, text=True)
            self.assertEqual(completed.returncode, 0, completed.stderr)
            value = results.read_json(root / "summary/results.json")
            self.assertEqual(len(value["tasks"]), 2)
            self.assertEqual(value["status"], "passed")


class Benchmarks(unittest.TestCase):
    def test_product_and_global_recipe_hashes_may_differ(self):
        before, after = benchmark(BASE), benchmark()
        before.update(planSha256="a" * 64, runnerSha256="b" * 64)
        after.update(planSha256="e" * 64, runnerSha256="f" * 64, sourceClosureSha256="e" * 64, wasmSha256="f" * 64)
        self.assertEqual(results.compare_benchmarks(before, after)["status"], "passed")

    def test_measurement_adapter_identity_must_match_for_cached_result(self):
        before, after = benchmark(BASE), benchmark()
        before["context"]["workload"]["adapterSha256"] = "a" * 64
        after["context"]["workload"]["adapterSha256"] = "b" * 64
        with self.assertRaisesRegex(ValueError, "Unmatched"):
            results.compare_benchmarks(before, after)

    def test_malformed_rows_raise_validation_error_instead_of_crashing_reporter(self):
        for row in (None, 1, "text", []):
            with self.subTest(row=row):
                value = benchmark()
                value["rows"] = [row]
                with self.assertRaisesRegex(ValueError, "row must be an object"):
                    results.validate_benchmark(value)
                value = {"status": "passed", "rows": [row]}
                with self.assertRaisesRegex(ValueError, "row must be an object"):
                    results.validate_comparison(value)

    def test_unserializable_or_nonfinite_context_is_a_validation_error(self):
        for compiler in ({"set"}, float("nan")):
            value = benchmark()
            value["context"]["compiler"] = compiler
            with self.assertRaisesRegex(ValueError, "Invalid measurement context"):
                results.validate_benchmark(value)

    def test_all_actual_context_fields_must_match(self):
        for key, value in (("compiler", {"rustc": "other"}), ("target", "wasm32-unknown-unknown"),
                           ("features", ["tripwire"]), ("profile", {"optimization": 2}),
                           ("flags", ["-Copt-level=2"]), ("runtime", "e" * 64), ("workload", {"seed": 43})):
            after = benchmark()
            after["context"][key] = value
            with self.subTest(key=key), self.assertRaisesRegex(ValueError, "Unmatched"):
                results.compare_benchmarks(benchmark(BASE), after)

    def test_changed_work_or_missing_samples_never_looks_like_improvement(self):
        for change in (lambda d: d.update(rows=[]), lambda d: d.update(work={"operations": 31}),
                       lambda d: d["rows"][0].update(workSha256="e" * 64),
                       lambda d: d["rows"][0]["metrics"].pop("heapCapacityBytes")):
            after = benchmark(cost="10")
            change(after)
            with self.assertRaises(ValueError):
                results.compare_benchmarks(benchmark(BASE), after)

    def test_definition_only_change_can_establish_a_baseline_without_delta(self):
        after = benchmark()
        after["context"]["workload"]["seed"] = 43
        value = results.compare_benchmarks(benchmark(BASE), after, allow_new=True)
        self.assertEqual(value["status"], "new-baseline")
        self.assertEqual(value["rows"], [])
        self.assertNotIn("deltaPercent", str(value))
        self.assertEqual(results.compare_benchmarks(None, after, allow_new=True)["status"], "new-baseline")
        with self.assertRaisesRegex(ValueError, "baseline unavailable"):
            results.compare_benchmarks(None, after)

    def test_dirty_candidate_is_explicit_local_opt_in(self):
        after = dirty_benchmark()
        with self.assertRaisesRegex(ValueError, "Dirty results"):
            results.compare_benchmarks(benchmark(BASE), after)
        value = results.compare_benchmarks(benchmark(BASE), after, allow_dirty_candidate=True)
        self.assertEqual(value["status"], "passed")
        value = document({"id": "bench:crypto", "status": "passed", "benchmark": after, "comparison": value},
                         source={"commit": TESTED, "clean": False})
        results.validate_document(value)
        self.assertFalse(value["qualifiesSource"])
        self.assertIn("with local changes", results.summary(value))

    def test_opt_in_never_allows_dirty_baseline(self):
        before, after = dirty_benchmark(), dirty_benchmark()
        with self.assertRaisesRegex(ValueError, "Dirty results"):
            results.compare_benchmarks(before, after, allow_dirty_candidate=True)

    def test_dirty_candidate_needs_actual_unchanged_source_closure(self):
        for mutation in (lambda d: d.pop("sourceBefore"), lambda d: d.pop("sourceAfter"),
                         lambda d: d.update(sourceUnchanged=False), lambda d: d.pop("sourceClosureSha256"),
                         lambda d: d["sourceAfter"].update(trackedDiffSha256="e" * 64)):
            after = dirty_benchmark()
            mutation(after)
            with self.assertRaises(ValueError):
                results.validate_benchmark(after, allow_dirty=True)

    def test_dirty_measurement_cannot_hide_inside_a_qualified_envelope(self):
        value = document({"id": "bench:crypto", "status": "passed", "benchmark": dirty_benchmark()})
        with self.assertRaisesRegex(ValueError, "Dirty results"):
            results.validate_document(value)
        value = document({"id": "bench:crypto", "status": "passed", "benchmark": dirty_benchmark()},
                         source={"commit": TESTED, "clean": False})
        with self.assertRaisesRegex(ValueError, "Unqualified"):
            results.benchmark_from_document(value, "bench:crypto")

    def test_large_and_tiny_instruction_changes_are_exact(self):
        value = results.compare_benchmarks(benchmark(BASE, "10000000000000000000"), benchmark(cost="11000000000000000000"))
        self.assertEqual(results.Decimal(value["rows"][0]["deltaPercent"]["instructions"]), 10)
        results.validate_comparison(value)
        value = results.compare_benchmarks(benchmark(BASE, "100000000000000000000000000000"), benchmark(cost="100000000000000000000000000001"))
        results.validate_comparison(value)

    def test_untrusted_percentages_are_recomputed_before_rendering(self):
        comparison = results.compare_benchmarks(benchmark(BASE), benchmark(cost="104"))
        comparison["rows"][0]["deltaPercent"]["instructions"] = "-99"
        with self.assertRaisesRegex(ValueError, "delta"):
            results.validate_comparison(comparison)

    def test_zero_baseline_and_unsafe_metrics(self):
        self.assertIsNone(results.change("0", "1"))
        for cost in ("NaN", "Infinity", "1e100", "-1", "1|click"):
            with self.subTest(cost=cost), self.assertRaises(ValueError):
                results.validate_benchmark(benchmark(cost=cost))


class History(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.run = {"id": 17, "event": "push", "head_branch": "main", "head_sha": BASE,
                    "status": "completed", "conclusion": "success", "path": ".github/workflows/tests.yml",
                    "repository": {"full_name": "Owner/Repo"}}
        self.value = results.document({"source": {"commit": BASE, "clean": True}, "sourceUnchanged": True,
            "tasks": [{"id": "bench:crypto", "status": "passed", "benchmark": benchmark(BASE)}]},
            base=BASE, pr_head=PR_HEAD, tested=BASE)
        self.calls = []
        self.runs = [self.run]
        self.expired = False

    def cli(self, args):
        self.calls.append(args)
        if "download" in args:
            output = Path(args[args.index("--dir") + 1])
            (output / "results.json").write_text(json.dumps(self.value))
            return ""
        if "/artifacts?" in args[-1]:
            return json.dumps({"artifacts": [{"name": "results", "expired": self.expired}]})
        return json.dumps({"workflow_runs": self.runs})

    def lookup(self):
        return results.lookup_baseline("Owner/Repo", BASE, "bench:crypto", CONTEXT, self.root, run_cli=self.cli)

    def test_exact_successful_main_result_is_reused(self):
        value = self.lookup()
        self.assertEqual(value["runId"], 17)
        self.assertEqual(value["task"]["benchmark"]["sourceCommit"], BASE)

    def test_pr_latest_other_workflow_or_other_repo_never_supplies_baseline(self):
        for key, value in (("event", "pull_request"), ("head_sha", TESTED), ("head_branch", "branch"),
                           ("conclusion", "failure"), ("path", ".github/workflows/untrusted.yml"),
                           ("repository", {"full_name": "Other/Repo"})):
            old = self.run[key]
            self.run[key] = value
            with self.subTest(key=key):
                self.assertIsNone(self.lookup())
            self.run[key] = old
        self.assertFalse(any("download" in args for args in self.calls))

    def test_expiry_absence_and_context_mismatch_fall_back_to_execution(self):
        self.expired = True
        self.assertIsNone(self.lookup())
        self.expired = False
        self.value["tasks"][0]["benchmark"]["context"]["flags"] = ["-Copt-level=2"]
        self.assertIsNone(self.lookup())

    def test_json_source_identity_cannot_override_producing_run(self):
        self.value["identity"]["tested"] = TESTED
        self.assertIsNone(self.lookup())

    def test_missing_auth_or_artifact_service_is_cache_miss(self):
        def unavailable(_):
            raise subprocess.CalledProcessError(1, "gh")
        self.assertIsNone(results.lookup_baseline("Owner/Repo", BASE, "bench:crypto", CONTEXT,
                                               self.root, run_cli=unavailable))


if __name__ == "__main__":
    unittest.main()
