#!/usr/bin/env python3
"""Exercise plan-to-execution contracts in real, compiler-free Git checkouts."""
from __future__ import annotations

from contextlib import redirect_stderr, redirect_stdout
import copy
import importlib.util
import io
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

REPOSITORY = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("newstack_harness_cli", REPOSITORY / "tools/test.py")
runner = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = runner
SPEC.loader.exec_module(runner)


class HarnessCLI(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="harness cli tests ")
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.git("init", "--quiet")
        (self.root / ".gitignore").write_text("/tmp/\n/tests/tmp/\n")
        (self.root / "tools").mkdir()
        (self.root / "docs").mkdir()
        (self.root / "docs/guide.md").write_text("Developer guide.\n")
        (self.root / "README.md").write_text("Fixture SDK.\n")
        (self.root / "known.rs").write_text("fn known() {}\n")
        self.registry([
            self.task("static:docs", "print('documentation checked')", suite="static"),
            self.task("test:known", self.mark("known"), inputs=["known.rs"]),
        ])
        self.commit()
        environment = dict(os.environ)
        for key in tuple(environment):
            if key.startswith("NEWSTACK_") or key in {"GITHUB_ACTIONS", "CARGO_HOME"}:
                environment.pop(key)
        for patcher in (mock.patch.dict(os.environ, environment, clear=True),
                        mock.patch.object(runner, "ROOT", self.root),
                        mock.patch.object(runner, "pinned_environment", side_effect=lambda *_: dict(os.environ))):
            patcher.start()
            self.addCleanup(patcher.stop)

    def git(self, *arguments):
        return subprocess.check_output(["git", *arguments], cwd=self.root, text=True,
                                       stderr=subprocess.PIPE).strip()

    def commit(self):
        self.git("add", ".")
        self.git("-c", "user.name=Harness Tests", "-c", "user.email=harness@example.invalid",
                 "commit", "--quiet", "--allow-empty", "-m", "fixture source")

    def mark(self, name):
        return f"from pathlib import Path; Path('{{run}}/{name}').write_text('executed')"

    def task(self, identifier, program, *, suite="test", **extra):
        return {"id": identifier, "suite": suite, "command": [sys.executable, "-c", program], **extra}

    def registry(self, tasks):
        suites = sorted({task["suite"] for task in tasks})
        lines = ["[selection]", "default = " + json.dumps(suites)]
        for task in tasks:
            lines.append("\n[[task]]")
            lines += [key + " = " + json.dumps(value) for key, value in task.items()]
        (self.root / "tools/tests.toml").write_text("\n".join(lines) + "\n")

    def cli(self, *arguments):
        stdout, stderr = io.StringIO(), io.StringIO()
        with redirect_stdout(stdout), redirect_stderr(stderr):
            code = runner.main([*map(str, arguments), "--cargo-home", str(self.root / "tmp/seed")])
        return code, stdout.getvalue(), stderr.getvalue()

    def plan(self, *arguments):
        code, stdout, stderr = self.cli("plan", "--json", *arguments)
        self.assertEqual(code, 0, stderr)
        return json.loads(stdout)

    def save_plan(self, plan, name="plan.json"):
        path = self.root / "tmp" / name
        path.parent.mkdir(exist_ok=True)
        path.write_text(json.dumps(plan))
        return path

    def run_plan(self, plan, name="run", *arguments):
        output = self.root / "tmp" / name
        code, stdout, stderr = self.cli("run", "--plan", self.save_plan(plan), "--output", output,
                                      "--jobs", "2", *arguments)
        return code, output, stdout, stderr

    def test_frozen_plan_executes_real_commands_and_writes_both_reports(self):
        plan = self.plan("--task", "test:known")
        self.assertEqual(list((self.root / "tmp").rglob("known")), [])
        code, output, _, stderr = self.run_plan(plan)
        self.assertEqual(code, 0, stderr)
        self.assertEqual((output / "known").read_text(), "executed")
        result = json.loads((output / "results.json").read_text())
        detail = json.loads((output / "report.json").read_text())
        self.assertEqual(result["status"], "passed")
        self.assertTrue(result["qualifiesSource"])
        self.assertEqual(result["identity"], plan["identity"])
        self.assertEqual([task["id"] for task in result["tasks"]], ["test:known"])
        self.assertEqual(detail["tasks"][0]["commands"][0][:2], [sys.executable, "-c"])
        self.assertTrue((output / result["tasks"][0]["log"]).is_file())
        self.assertTrue((output / "summary.md").is_file())

    def test_edited_commands_unknown_ids_and_duplicates_are_refused_before_execution(self):
        original = self.plan("--task", "test:known")
        for kind in ("command", "unknown", "duplicate"):
            with self.subTest(kind=kind):
                plan = copy.deepcopy(original)
                if kind == "command":
                    plan["tasks"][0]["commands"][0][-1] = self.mark("forged")
                elif kind == "unknown":
                    plan["tasks"][0]["id"] = "test:not-registered"
                else:
                    plan["tasks"].append(copy.deepcopy(plan["tasks"][0]))
                code, output, _, stderr = self.run_plan(plan, "refused-" + kind)
                self.assertEqual(code, 2, stderr)
                self.assertFalse((output / "known").exists())
                self.assertFalse((output / "forged").exists())

    def test_frozen_plan_tested_revision_is_checked_before_commands(self):
        plan = self.plan("--task", "test:known")
        plan["identity"]["tested"] = "f" * 40
        code, output, _, stderr = self.run_plan(plan)
        self.assertEqual(code, 2, stderr)
        self.assertFalse((output / "known").exists(), "a forged tested revision reached command execution")

    def test_frozen_plan_cannot_cross_an_explicit_ci_revision_context(self):
        context = {"NEWSTACK_BASE_REVISION": "a" * 40, "NEWSTACK_PR_HEAD": "b" * 40,
                   "NEWSTACK_TESTED_REVISION": self.git("rev-parse", "HEAD")}
        with mock.patch.dict(os.environ, context):
            plan = self.plan("--task", "test:known")
            for key in context:
                with self.subTest(revision=key), mock.patch.dict(os.environ, {key: "c" * 40}):
                    code, output, _, stderr = self.run_plan(plan, "context-" + key.lower())
                    self.assertEqual(code, 2, stderr)
                    self.assertFalse((output / "known").exists(), "a stale CI identity reached execution")

    def test_frozen_plan_rejects_changed_source_before_commands(self):
        plan = self.plan("--task", "test:known")
        (self.root / "known.rs").write_text("fn changed() {}\n")
        code, output, _, stderr = self.run_plan(plan)
        self.assertEqual(code, 2, stderr)
        self.assertFalse((output / "known").exists())

    def test_source_mutating_input_adapter_cannot_publish_a_plan(self):
        directory = self.root / "verification/tools"
        directory.mkdir(parents=True)
        (directory / "checks.py").write_text(
            "import json, pathlib, sys\n"
            "root = pathlib.Path(__file__).resolve().parents[2]\n"
            "if '--tooling' in sys.argv:\n"
            "    print('{}')\n"
            "else:\n"
            "    (root / 'README.md').write_text('changed by description adapter')\n"
            "    print(json.dumps({'tasks': []}))\n")
        self.commit()
        code, stdout, stderr = self.cli("plan", "--json")
        self.assertEqual(code, 2, stderr)
        self.assertEqual(stdout, "")
        self.assertIn("Source changed", stderr)

    def test_prose_changes_select_only_documentation_checks(self):
        (self.root / "README.md").write_text("Updated SDK introduction.\n")
        (self.root / "docs/guide.md").write_text("Updated guide.\n")
        plan = self.plan("--changed", "HEAD")
        self.assertEqual([task["id"] for task in plan["tasks"]], ["static:docs"])
        self.assertEqual(plan["fallbacks"], [])
        code, output, _, stderr = self.run_plan(plan)
        self.assertEqual(code, 0, stderr)
        result = json.loads((output / "results.json").read_text())
        self.assertFalse(result["qualifiesSource"])
        self.assertEqual(result["status"], "passed")
        self.assertFalse((output / "known").exists())

    def test_prose_preflight_and_execution_never_require_compiler_or_metadata(self):
        (self.root / "README.md").write_text("Compiler-free documentation edit.\n")
        with mock.patch.object(runner, "pinned_environment", side_effect=AssertionError("compiler setup")), \
             mock.patch.object(runner.impact, "load_graph", side_effect=AssertionError("Cargo metadata")):
            plan = self.plan("--changed", "HEAD", "--prose-only")
            self.assertEqual([task["id"] for task in plan["tasks"]], ["static:docs"])
            code, _, _, stderr = self.run_plan(plan)
            self.assertEqual(code, 0, stderr)

    def test_prose_preflight_reports_metadata_required_without_compiler_setup(self):
        (self.root / "known.rs").write_text("fn changed() {}\n")
        with mock.patch.object(runner, "pinned_environment", side_effect=AssertionError("compiler setup")):
            code, stdout, stderr = self.cli("plan", "--changed", "HEAD", "--prose-only", "--json")
        self.assertEqual((code, stdout, stderr), (3, "", ""))

    def test_explicit_benchmark_plan_always_names_a_comparison_base(self):
        self.registry([self.task("benchmark:fixture", "print('fixture')", suite="benchmark")])
        self.commit()
        plan = self.plan("--suite", "benchmark")
        self.assertEqual(plan["identity"]["base"], self.git("rev-parse", "HEAD"))
        base = self.git("rev-parse", "HEAD")
        self.git("update-ref", "refs/remotes/origin/main", base)
        (self.root / "known.rs").write_text("fn branch_edit() {}\n")
        self.commit()
        self.assertEqual(self.plan("--suite", "benchmark")["identity"]["base"], base)

    def test_unknown_functional_source_falls_back_to_the_complete_default_set(self):
        (self.root / "unregistered.rs").write_text("fn new_functionality() {}\n")
        plan = self.plan("--changed", "HEAD")
        self.assertEqual({task["id"] for task in plan["tasks"]}, {"static:docs", "test:known"})
        self.assertTrue(any("unregistered.rs" in reason for reason in plan["fallbacks"]))
        code, output, _, stderr = self.run_plan(plan)
        self.assertEqual(code, 0, stderr)
        self.assertTrue((output / "known").is_file())

    def test_declared_input_changes_select_only_its_consumer(self):
        (self.root / "known.rs").write_text("fn known_changed() {}\n")
        plan = self.plan("--changed", "HEAD")
        self.assertEqual([task["id"] for task in plan["tasks"]], ["test:known"])
        self.assertEqual(plan["fallbacks"], [])

    def test_one_run_command_records_success_for_an_empty_change_plan(self):
        output = self.root / "tmp/no-work"
        code, _, stderr = self.cli("run", "--changed", "HEAD", "--output", output)
        self.assertEqual(code, 0, stderr)
        result = json.loads((output / "results.json").read_text())
        self.assertEqual(result["status"], "passed")
        self.assertEqual(result["tasks"], [])
        self.assertTrue(result["qualifiesSource"])
        self.assertIn("No execution tasks", (output / "summary.md").read_text())

    def test_shards_own_disjoint_tasks_but_run_local_prerequisites_and_merge_completely(self):
        tasks = [self.task("prepare:shared", self.mark("prepared"), suite="prepare")]
        for number in range(5):
            program = ("from pathlib import Path; "
                       "assert Path('{run}/prepared').read_text() == 'executed'; "
                       f"Path('{{run}}/consumer-{number}').write_text('executed')")
            tasks.append(self.task(f"test:consumer-{number}", program, dependencies=["prepare:shared"]))
        self.registry(tasks)
        self.commit()
        plan = self.plan()
        plan_ids = {task["id"] for task in plan["tasks"]}
        documents, owned, auxiliary = [], set(), False
        for number in range(1, 4):
            code, output, _, stderr = self.run_plan(plan, f"shard-{number}", "--shard", f"{number}/3")
            self.assertEqual(code, 0, stderr)
            result = json.loads((output / "results.json").read_text())
            detail = json.loads((output / "report.json").read_text())
            identifiers = {task["id"] for task in result["tasks"]}
            self.assertTrue(owned.isdisjoint(identifiers))
            owned.update(identifiers)
            self.assertTrue(result["qualifiesSource"])
            self.assertTrue(all(task["status"] == "passed" for task in detail["tasks"]))
            detail_ids = {task["id"] for task in detail["tasks"]}
            auxiliary |= "prepare:shared" in detail_ids - identifiers
            for identifier in identifiers:
                if identifier.startswith("test:consumer-"):
                    self.assertTrue((output / identifier.split(":", 1)[1]).is_file())
            documents.append(result)
        self.assertTrue(auxiliary, "the fixture must exercise repeated local prerequisite execution")
        self.assertEqual(owned, plan_ids)
        merged = runner.common_results.merge(documents, expected_tasks=plan["tasks"],
                                             identity=plan["identity"], require_clean=True)
        self.assertEqual(merged["status"], "passed")
        self.assertEqual({task["id"] for task in merged["tasks"]}, plan_ids)
        self.assertEqual(len(merged["tasks"]), len(plan_ids))
        incomplete = runner.common_results.merge(documents[:-1], expected_tasks=plan["tasks"],
                                                 identity=plan["identity"], require_clean=True)
        self.assertEqual(incomplete["status"], "failed")
        self.assertTrue(any(task["status"] == "blocked" for task in incomplete["tasks"]))

    def test_task_mutating_source_preserves_details_but_cannot_qualify_the_source(self):
        self.registry([self.task("test:mutates", "from pathlib import Path; "
                                "Path('known.rs').write_text('changed during execution')")])
        self.commit()
        code, output, _, stderr = self.run_plan(self.plan())
        self.assertEqual(code, 1, stderr)
        detail = json.loads((output / "report.json").read_text())
        result = json.loads((output / "results.json").read_text())
        self.assertEqual(detail["tasks"][0]["status"], "passed")
        self.assertFalse(detail["sourceUnchanged"])
        self.assertEqual(result["status"], "failed")
        self.assertFalse(result["qualifiesSource"])
        self.assertFalse(result["source"]["unchanged"])


if __name__ == "__main__":
    unittest.main()
