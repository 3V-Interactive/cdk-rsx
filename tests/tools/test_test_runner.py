#!/usr/bin/env python3
"""Exercise real runner subprocesses, isolated workers and failure reports."""
from __future__ import annotations

import argparse
import importlib.util
import json
import os
import signal
from pathlib import Path
import subprocess
import sys
import tempfile
import threading
import time
import unittest
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("newstack_test_runner", ROOT / "tools/test.py")
runner = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = runner
SPEC.loader.exec_module(runner)


class RunnerProcesses(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="runner tests ")
        self.root = Path(self.temporary.name)
        self.output = self.root / "tmp/results"
        self.output.mkdir(parents=True)
        self.harness = runner.Runner(self.root, self.output, jobs=2, test_threads=2,
                                     build_jobs=1, cargo_home=self.root / "seed")

    def tearDown(self):
        self.temporary.cleanup()

    def task(self, name, program, **options):
        return runner.Task(name, "test", [[sys.executable, "-c", program]], **options)

    def test_qualification_prerequisite_blocks_dirty_source_and_runs_after_commit(self):
        subprocess.run(['git', 'init', '--quiet', str(self.root)], check=True)
        (self.root / '.gitignore').write_text('/tmp/\n')
        subprocess.run(['git', 'add', '.gitignore'], cwd=self.root, check=True)
        commit = ['git', '-c', 'user.name=Test Runner', '-c', 'user.email=runner@example.invalid',
                  'commit', '--quiet', '-m', 'test source']
        subprocess.run(commit, cwd=self.root, check=True)
        source = self.root / 'source.txt'
        source.write_text('changed')
        task = self.task('qualification', 'print("admitted")', clean_checkout=True)
        refused = self.harness.run_task(task)
        self.assertEqual(refused['status'], 'blocked')
        self.assertIn('clean committed checkout', refused['reason'])
        self.assertEqual(refused['commands'], [])
        subprocess.run(['git', 'add', 'source.txt'], cwd=self.root, check=True)
        subprocess.run(commit, cwd=self.root, check=True)
        admitted = self.harness.run_task(task)
        self.assertEqual(admitted['status'], 'passed')
        self.assertIn('admitted', Path(admitted['log']).read_text())

    def execute(self, tasks):
        report = self.harness.execute(tasks, {"schema": runner.SCHEMA, "status": "running"})
        self.assertEqual(report, json.loads((self.output / "report.json").read_text()))
        return {record["id"]: record for record in report["tasks"]}, report

    def test_installed_coverage_uses_only_the_matching_full_plan_companion(self):
        tasks = [runner.Task("downstream:ic-" + name, "downstream",
                             [[sys.executable, "-c", "pass", "{tlc_coverage}"]])
                 for name in ("services", "cycles")]
        # Only the installed tasks are local. The frozen plan also requires
        # the service model checks on another shard.
        plan = {"tasks": [{"id": task.id} for task in tasks] + [{"id": "tla:ic-services"}]}
        report = self.harness.execute(tasks, {"schema": runner.SCHEMA, "status": "running", "plan": plan})
        self.assertEqual(report["status"], "passed")
        self.assertEqual({row["id"]: row["commands"][0][-1] for row in report["tasks"]},
                         {"downstream:ic-services": "projection", "downstream:ic-cycles": "full"})

    def test_nonbenchmark_worker_cannot_inherit_github_tokens(self):
        task = self.task("environment", "import os; assert 'GH_TOKEN' not in os.environ and 'GITHUB_TOKEN' not in os.environ")
        with mock.patch.dict(os.environ, {"GH_TOKEN": "fixture-token", "GITHUB_TOKEN": "fixture-token"}):
            results, _ = self.execute([task])
            self.assertEqual(os.environ["GH_TOKEN"], "fixture-token")
        self.assertEqual(results["environment"]["status"], "passed")

    def test_independent_processes_actually_overlap_and_keep_private_temp(self):
        # Both processes must reach the barrier; a sequential scheduler times out.
        barrier = self.root / "barrier"
        barrier.mkdir()
        program = '''import os,time,pathlib,json
root=pathlib.Path({barrier!r}); (root/{name!r}).touch()
deadline=time.monotonic()+4
while len(list(root.iterdir())) < 2:
    assert time.monotonic()<deadline, "workers did not overlap"
    time.sleep(.01)
print(json.dumps({{"temp":os.environ["TMPDIR"]}}))
'''
        tasks = [self.task(name, program.format(barrier=str(barrier), name=name)) for name in ("left", "right")]
        results, report = self.execute(tasks)
        self.assertEqual(report["status"], "passed")
        directories = []
        for record in results.values():
            self.assertEqual(record["status"], "passed")
            directories.append(json.loads(Path(record["log"]).read_text().splitlines()[-1])["temp"])
        self.assertEqual(len(set(directories)), 2)

    def test_failure_retains_exit_code_command_and_tail_then_blocks_dependent(self):
        failed = self.task("failed", "print('specific diagnostic'); raise SystemExit(7)")
        dependent = self.task("dependent", "raise AssertionError('must not run')", dependencies=["failed"])
        independent = self.task("independent", "print('still runs')")
        results, report = self.execute([failed, dependent, independent])
        self.assertEqual(results["failed"]["status"], "failed")
        self.assertEqual(results["failed"]["exitCode"], 7)
        self.assertIn("specific diagnostic", results["failed"]["failureTail"])
        self.assertEqual(results["failed"]["commands"], failed.commands)
        self.assertEqual(results["dependent"]["status"], "blocked")
        self.assertIn("failed", results["dependent"]["reason"])
        self.assertEqual(results["independent"]["status"], "passed")
        self.assertEqual(report["counts"]["blocked"], 1)

    def test_missing_executable_is_blocked_and_never_passes(self):
        task = runner.Task("unavailable", "test", [["newstack-test-tool-that-does-not-exist"]])
        results, report = self.execute([task])
        self.assertEqual(results["unavailable"]["status"], "blocked")
        self.assertEqual(report["status"], "failed")
        self.assertIn("executable", results["unavailable"]["reason"])

    def test_timeout_finishes_and_records_log(self):
        task = self.task("slow", "import time; print('started', flush=True); time.sleep(20)", timeout=1)
        start = time.monotonic()
        results, _ = self.execute([task])
        self.assertLess(time.monotonic() - start, 5)
        self.assertEqual(results["slow"]["status"], "timeout")
        self.assertIn("started", results["slow"]["failureTail"])

    def test_arguments_are_not_interpreted_by_shell(self):
        literal = "literal; $(false) `false` $HOME 'quote'\nsecond line"
        task = runner.Task("literal", "test", [[sys.executable, "-c", "import sys; print(repr(sys.argv[1]))", literal]])
        results, report = self.execute([task])
        self.assertEqual(report["status"], "passed")
        self.assertEqual(results["literal"]["commands"][0][-1], literal)
        self.assertIn(repr(literal), Path(results["literal"]["log"]).read_text())

    def test_failed_prerequisite_does_not_hide_missing_second_dependency(self):
        failed = self.task("prepare", "raise SystemExit(2)")
        dependent = self.task("consumer", "print('never')", dependencies=["prepare"])
        results, _ = self.execute([failed, dependent])
        self.assertEqual(results["consumer"]["status"], "blocked")
        self.assertNotIn("durationSeconds", results["consumer"])

    def test_empty_run_is_explicit_and_never_reports_pass(self):
        results, report = self.execute([])
        self.assertEqual(results, {})
        self.assertEqual(report["status"], "no-tests")
        self.assertEqual(sum(report["counts"].values()), 0)

    def test_cancellation_before_start_never_spawns_task(self):
        self.harness.cancel.set()
        results, _ = self.execute([self.task("cancelled", "raise AssertionError('must not run')")])
        self.assertEqual(results["cancelled"]["status"], "cancelled")


    def test_interrupt_writes_final_report_and_stops_launched_process(self):
        output = self.root / "tmp/interrupted"
        output.mkdir()
        marker = self.root / "started"
        program = f"import pathlib,time; pathlib.Path({str(marker)!r}).touch(); time.sleep(30)"
        helper = f"""import importlib.util,sys,pathlib
spec=importlib.util.spec_from_file_location('interrupt_runner',{str(ROOT / 'tools/test.py')!r})
m=importlib.util.module_from_spec(spec); sys.modules[spec.name]=m; spec.loader.exec_module(m)
h=m.Runner(pathlib.Path({str(self.root)!r}),pathlib.Path({str(output)!r}),jobs=1,test_threads=1,build_jobs=1,cargo_home=pathlib.Path({str(self.root / 'seed')!r}))
t=m.Task('interrupt','test',[[sys.executable,'-c',{program!r}]])
r=h.execute([t],{{'schema':m.SCHEMA,'status':'running'}})
raise SystemExit(130 if r['status']=='interrupted' else 1)
"""
        process = subprocess.Popen([sys.executable, "-c", helper], stdout=subprocess.PIPE,
                                   stderr=subprocess.STDOUT, text=True, start_new_session=True)
        try:
            deadline = time.monotonic() + 5
            while not marker.exists():
                self.assertIsNone(process.poll())
                self.assertLess(time.monotonic(), deadline)
                time.sleep(.01)
            process.send_signal(signal.SIGINT)
            output_text, _ = process.communicate(timeout=5)
            self.assertEqual(process.returncode, 130, output_text)
            report = json.loads((output / "report.json").read_text())
            self.assertEqual(report["status"], "interrupted")
            self.assertEqual(report["tasks"][0]["status"], "cancelled")
            self.assertTrue((output / "summary.md").is_file())
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()

    def test_cargo_workers_copy_seed_and_never_share_writable_cache(self):
        seed = self.root / "seed/registry/cache"
        seed.mkdir(parents=True)
        original = seed / "archive"
        original.write_text("immutable")
        barrier = self.root / "cache-barrier"
        barrier.mkdir()
        program = """import os,pathlib,time,json
home=pathlib.Path(os.environ['CARGO_HOME']); (home/'registry/cache/archive').write_text('private mutation')
barrier=pathlib.Path({barrier!r}); (barrier/{name!r}).touch(); deadline=time.monotonic()+4
while len(list(barrier.iterdir())) < 2:
    assert time.monotonic()<deadline
    time.sleep(.01)
print(json.dumps({{'home':str(home),'target':os.environ['CARGO_TARGET_DIR']}}))
"""
        environment = dict(os.environ, RUSTC="/fake/pinned/rustc", ICRUSTMEM_HOST_TARGET="host-test")
        tasks = [self.task(name, program.format(barrier=str(barrier), name=name), rust=True)
                 for name in ("first", "second")]
        with mock.patch.object(runner, "pinned_environment", return_value=environment):
            results, report = self.execute(tasks)
        self.assertEqual(report["status"], "passed")
        contexts = [json.loads(Path(record["log"]).read_text().splitlines()[-1]) for record in results.values()]
        self.assertEqual(len({context["home"] for context in contexts}), 2)
        self.assertEqual(len({context["target"] for context in contexts}), 2)
        self.assertEqual(original.read_text(), "immutable")


    def test_warm_worker_refreshes_read_only_git_graph(self):
        relative = Path("git/db/example/objects/info/commit-graphs/commit-graph-chain")
        original = self.root / "seed" / relative
        original.parent.mkdir(parents=True)
        cache = self.root / "tmp/warm"
        for step in ("first", "second"):
            original.unlink(missing_ok=True)
            original.write_text(step)
            original.chmod(0o400)
            worker = runner.Runner(self.root, self.output / step, jobs=1, test_threads=1,
                                   build_jobs=1, cargo_home=self.root / "seed", cache_root=cache)
            with mock.patch.object(runner, "pinned_environment", return_value={}):
                home = Path(worker.worker_environment(0, True)["CARGO_HOME"])
            self.assertEqual((home / relative).read_text(), step)
            self.assertEqual((home / relative).stat().st_mode & 0o777, 0o400)
            self.assertFalse((home / relative).samefile(original))

    def fake_node(self):
        path = self.root / "fake-node"
        path.write_text("#!" + sys.executable + "\nprint('v24.0.0')\n")
        path.chmod(0o755)
        original = runner.shutil.which
        return mock.patch.object(runner.shutil, "which", side_effect=lambda executable, path=None:
                                 str(self.root / "fake-node") if executable == "node" else original(executable, path=path))

    def test_wire_and_runtime_preparation_need_no_unrelated_npm_install(self):
        runtime = self.output / "wire-runtime/wire-runtime.mjs"
        prepare = self.task("prepare:wire-runtime", f"from pathlib import Path; p=Path({str(runtime)!r}); p.parent.mkdir(); p.write_text('prepared')",
                            rust=True, node=True)
        consumer = self.task("host:wire-codec", f"from pathlib import Path; assert Path({str(runtime)!r}).read_text()=='prepared'",
                             node=True, dependencies=[prepare.id])
        environment = dict(os.environ, RUSTC="/fake/pinned/rustc", ICRUSTMEM_HOST_TARGET="host-test")
        with self.fake_node(), mock.patch.object(runner, "pinned_environment", return_value=environment):
            results, report = self.execute([prepare, consumer])
        self.assertEqual(report["status"], "passed")
        self.assertTrue(all(not (self.root / package / "node_modules").exists()
                            for package in ("tests/pocketic", "tests/rrt-chat", "benches/rrt")))
        self.assertEqual(results[consumer.id]["nodePackages"], [])

    def test_missing_declared_node_package_set_is_explicitly_blocked(self):
        task = self.task("needs-chat", "raise AssertionError('should not run')", node=True,
                         node_packages=["tests/rrt-chat"])
        with self.fake_node():
            results, report = self.execute([task])
        self.assertEqual(report["status"], "failed")
        self.assertEqual(results[task.id]["status"], "blocked")
        self.assertIn("npm ci --ignore-scripts --prefix tests/rrt-chat", results[task.id]["reason"])

    def test_live_pending_and_running_records_have_commands_and_log_paths(self):
        self.harness = runner.Runner(self.root, self.output, jobs=1, test_threads=1,
                                     build_jobs=1, cargo_home=self.root / "seed")
        release = self.root / "release-live-task"
        program = f"import pathlib,time; p=pathlib.Path({str(release)!r}); deadline=time.monotonic()+10\nwhile not p.exists():\n assert time.monotonic()<deadline\n time.sleep(.01)"
        first = self.task("first-live", program)
        second = self.task("second-pending", "print('after first')")
        errors = []
        def observe():
            try:
                deadline = time.monotonic()+8
                while time.monotonic()<deadline:
                    try:
                        records = {item['id']:item for item in json.loads((self.output/'report.json').read_text())['tasks']}
                    except (OSError,ValueError,KeyError):
                        time.sleep(.01); continue
                    if records[first.id]['status']=='running' and records[second.id]['status']=='pending':
                        for task in (first,second):
                            self.assertEqual(records[task.id]['plannedCommands'],task.commands)
                            self.assertEqual(records[task.id]['log'],str(self.harness.log_path(task.id)))
                        self.assertIn('submitted',records[first.id]); self.assertIn('started',records[first.id])
                        self.assertTrue(Path(records[first.id]['log']).is_file())
                        return
                    time.sleep(.01)
                raise AssertionError('live bounded scheduling state not observed')
            except Exception as error:
                errors.append(error)
            finally:
                release.touch()
        observer = threading.Thread(target=observe)
        observer.start()
        _, report = self.execute([first,second])
        observer.join(timeout=10)
        self.assertFalse(observer.is_alive())
        if errors:
            raise errors[0]
        self.assertEqual(report['status'],'passed')


class WarmCaches(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="warm runner tests ")
        self.root = Path(self.temporary.name)
        (self.root / ".gitignore").write_text("tmp/\ntests/tmp/\nseed/\n")
        (self.root / "README.md").write_text("original source\n")
        for arguments in (["init"], ["add", "."], ["-c", "user.name=Tests", "-c", "user.email=tests@example.invalid", "commit", "-qm", "source"]):
            subprocess.run(["git", *arguments], cwd=self.root, check=True,
                           stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        self.seed = self.root / "seed"
        (self.seed / "registry/cache").mkdir(parents=True)
        (self.seed / "registry/cache/archive").write_text("first seed")
        self.cache = self.root / "tmp/warm"

    def tearDown(self):
        self.temporary.cleanup()

    def harness(self, name):
        output = self.root / "tmp" / name
        output.mkdir(parents=True)
        return runner.Runner(self.root, output, jobs=1, test_threads=1, build_jobs=1,
                             cargo_home=self.seed, cache_root=self.cache)

    def test_warm_artifact_survives_fresh_reports_seed_merges_and_temp_cleanup(self):
        program = """import os,json,pathlib
home=pathlib.Path(os.environ['CARGO_HOME']); target=pathlib.Path(os.environ['CARGO_TARGET_DIR']); target.mkdir(parents=True,exist_ok=True)
artifact=target/'fake-compiled-artifact'; warm=artifact.exists(); artifact.write_text('preserved compilation')
archive=home/'registry/cache/archive'; seed=archive.read_text(); archive.write_text('private cache change')
temporary=pathlib.Path(os.environ['TMPDIR']); (temporary/'owned scratch').write_text('temporary')
assert os.environ['CARGO_BUILD_FINGERPRINT']=='content'
assert os.environ['CARGO_UNSTABLE_CHECKSUM_FRESHNESS']=='true'
print(json.dumps({'warm':warm,'seed':seed,'temporary':str(temporary),'target':str(target),'home':str(home)}))
"""
        task = runner.Task("warm", "test", [[sys.executable, "-c", program]], rust=True)
        environment = dict(os.environ, RUSTC="/fake/pinned/rustc", ICRUSTMEM_HOST_TARGET="host-test")
        first, second = self.harness("report-one"), self.harness("report-two")
        with mock.patch.object(runner, "pinned_environment", return_value=environment):
            first_report = first.execute([task], {"schema":runner.SCHEMA})
            self.assertEqual((self.seed / "registry/cache/archive").read_text(), "first seed")
            (self.seed / "registry/cache/archive").write_text("second seed")
            second_report = second.execute([task], {"schema":runner.SCHEMA})
        records = [json.loads(Path(report["tasks"][0]["log"]).read_text().splitlines()[-1])
                   for report in (first_report, second_report)]
        self.assertFalse(records[0]["warm"])
        self.assertTrue(records[1]["warm"])
        self.assertEqual([record["seed"] for record in records], ["first seed", "second seed"])
        self.assertEqual(records[0]["target"], records[1]["target"])
        self.assertNotEqual(records[0]["temporary"], records[1]["temporary"])
        self.assertTrue(all(not Path(record["temporary"]).exists() for record in records))
        self.assertTrue((Path(records[0]["target"]) / "fake-compiled-artifact").is_file())
        self.assertFalse((Path(records[0]["home"]) / "registry/registry").exists())
        self.assertEqual(first_report["cache"]["identity"]["id"], second_report["cache"]["identity"]["id"])
        self.assertTrue(second_report["cache"]["leaseReleased"])
        self.assertFalse(json.loads((self.cache / "owner.json").read_text())["active"])
        self.assertTrue(first_report["sourceUnchanged"])
        self.assertEqual(second_report, json.loads((second.output / "report.json").read_text()))

    def test_second_active_owner_is_refused_and_sigint_releases_first_lease(self):
        owner_output = self.root / "tmp/owner-report"
        owner_output.mkdir(parents=True)
        ready = self.root / "tmp/lease-ready"
        helper = f"""import importlib.util,sys,pathlib,time
spec=importlib.util.spec_from_file_location('lease_holder',{str(ROOT / 'tools/test.py')!r})
m=importlib.util.module_from_spec(spec); sys.modules[spec.name]=m; spec.loader.exec_module(m)
with m.CacheLease(pathlib.Path({str(self.root)!r}),pathlib.Path({str(self.cache)!r}),pathlib.Path({str(owner_output)!r}),pathlib.Path({str(self.seed)!r}),'holder'):
    pathlib.Path({str(ready)!r}).touch()
    time.sleep(30)
"""
        process = subprocess.Popen([sys.executable, "-c", helper], stdout=subprocess.PIPE,
                                   stderr=subprocess.STDOUT, text=True, start_new_session=True)
        try:
            deadline = time.monotonic()+5
            while not ready.exists():
                self.assertIsNone(process.poll())
                self.assertLess(time.monotonic(), deadline)
                time.sleep(.01)
            task = runner.Task("consumer", "test", [[sys.executable, "-c", "print('allowed after release')"]])
            contender = self.harness("contender")
            refused = contender.execute([task], {"schema":runner.SCHEMA})
            self.assertEqual(refused["status"], "blocked")
            self.assertIn("already leased", refused["reason"])
            self.assertFalse((contender.output / "logs").exists())
            process.send_signal(signal.SIGINT)
            process.communicate(timeout=5)
            successor = self.harness("successor")
            accepted = successor.execute([task], {"schema":runner.SCHEMA})
            self.assertEqual(accepted["status"], "passed")
            self.assertTrue(accepted["cache"]["leaseReleased"])
        finally:
            if process.poll() is None:
                process.kill(); process.wait()

    def test_source_after_flags_concurrent_edits_without_relabeling_task_pass(self):
        harness = self.harness("source-edit")
        program = "from pathlib import Path; Path('README.md').write_text('changed source\\n')"
        task = runner.Task("edit-docs", "test", [[sys.executable, "-c", program]])
        report = harness.execute([task], {"schema":runner.SCHEMA})
        self.assertEqual(report["status"], "passed")
        self.assertFalse(report["sourceUnchanged"])
        self.assertNotEqual(report["source"]["trackedDiffSha256"], report["sourceAfter"]["trackedDiffSha256"])
        self.assertIn("Source changed", (harness.output / "summary.md").read_text())

    def test_source_or_seed_or_report_overlap_is_refused(self):
        output = self.root / "tmp/reports"
        for cache in (self.root / "cdk-rsx/cache", self.root / "tmp", output / "cache", self.root / "seed"):
            with self.subTest(cache=cache), self.assertRaises(runner.CacheLeaseError):
                runner.validate_cache_root(self.root, cache, output, self.seed)
        with self.assertRaises(runner.CacheLeaseError):
            runner.validate_cache_root(self.root, self.root / "tmp/seed", output, self.root / "tmp/seed/home")

    def test_unknown_nonempty_directory_is_not_adopted(self):
        self.cache.mkdir(parents=True)
        existing = self.cache / "someone-elses-data"
        existing.write_text("preserved")
        report = self.harness("unknown-cache").execute([], {"schema":runner.SCHEMA})
        self.assertEqual(report["status"], "blocked")
        self.assertIn("Refusing to adopt", report["reason"])
        self.assertEqual(existing.read_text(), "preserved")


class Selection(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="runner selection ")
        self.root = Path(self.temporary.name)
        self.workspace = self.root / "cdk-rsx"
        self.workspace.mkdir(parents=True)
        (self.root / ".gitignore").write_text("/.cargo-home/\n/target/\n")
        (self.root / "README.md").write_text("Fixture documentation.\n")
        (self.workspace / "Cargo.toml").write_text(
            '[workspace]\nmembers=["crates/crypto/*", "crates/wire", "crates/app"]\nresolver="3"\n')
        self.environment = dict(os.environ, CARGO_HOME=str(self.root / ".cargo-home"),
                                CARGO_TARGET_DIR=str(self.root / "target"), RUSTUP_AUTO_INSTALL="0")
        # The real metadata API needs Cargo, but no compilation or registry access.
        toolchain = runner.read_toml(ROOT / "cdk-rsx/rust-toolchain.toml")["toolchain"]["channel"]
        self.environment["RUSTUP_HOME"] = str((ROOT / "cdk-rsx/.rustup").resolve())
        self.cargo = subprocess.check_output(["rustup", "which", "--toolchain", toolchain, "cargo"],
                                             env=self.environment, text=True).strip()
        self.environment["RUSTC"] = str(Path(self.cargo).with_name("rustc"))
        self.environment["PATH"] = str(Path(self.cargo).parent) + os.pathsep + self.environment["PATH"]
        self.make_crate("crypto/hash", "crypto-hash")
        self.make_crate("wire", "wire", '\n[dependencies]\ndep={package="crypto-hash",path="../crypto/hash"}\n')
        self.make_crate("app", "app", '\n[dependencies]\ndep={package="wire",path="../wire"}\n')
        (self.workspace / "crates/wire/test.py").write_text("# authoring fixture\n")
        self.config = {"selection": {"default": ["native", "static", "doctest"]},
                       "native": {"workspaces": ["cdk-rsx/Cargo.toml"]},
                       "task": [{"id": "static:docs", "suite": "static", "inputs": ["README.md"],
                                 "command": [sys.executable, "-c", "pass"]},
                                {"id": "authoring:wire", "suite": "authoring", "command": ["python3", "cdk-rsx/crates/wire/test.py"]}]}
        self.refresh()

    def make_crate(self, folder, name, extra=""):
        path = self.workspace / "crates" / folder
        (path / "src").mkdir(parents=True, exist_ok=True)
        (path / "src/lib.rs").write_text("pub fn value() -> u64 { 1 }\n")
        (path / "Cargo.toml").write_text(f'[package]\nname="{name}"\nversion="0.0.0"\nedition="2024"\n' + extra)
        return path

    def write_configuration(self):
        lines = ['[selection]', 'default=' + json.dumps(self.config['selection']['default']),
                 '[native]', 'workspaces=' + json.dumps(self.config['native']['workspaces'])]
        if self.config.get('native_features'):
            lines.append('[native_features]')
            lines.extend(json.dumps(name) + '=' + json.dumps(features)
                         for name, features in self.config['native_features'].items())
        for entry in self.config.get('task', []):
            lines.append('[[task]]')
            lines.extend(key + '=' + json.dumps(value) for key, value in entry.items())
        path = self.root / 'tools/tests.toml'
        path.parent.mkdir(exist_ok=True)
        path.write_text('\n'.join(lines) + '\n')

    def refresh(self):
        self.write_configuration()
        subprocess.run([self.cargo, "generate-lockfile", "--manifest-path", str(self.workspace / "Cargo.toml"),
                        "--offline"], cwd=self.root, env=self.environment, check=True, capture_output=True)
        self.tasks, self.packages = runner.discover(self.root, self.config, env=self.environment)

    def tearDown(self):
        self.temporary.cleanup()

    def args(self, **values):
        base = dict(suite=None, crate=None, task=None, all=False, changed=None, shard=None,
                    metadata_env=self.environment)
        base.update(values)
        return argparse.Namespace(**base)

    def select(self, **values):
        return runner.select(self.tasks, self.packages, self.config, self.args(**values), self.root)

    def git(self, *arguments):
        subprocess.run(["git", *arguments], cwd=self.root, check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)

    def initialize_git(self):
        self.write_configuration()
        self.git("init")
        self.git("-c", "user.name=Tests", "-c", "user.email=tests@example.invalid", "add", ".")
        self.git("-c", "user.name=Tests", "-c", "user.email=tests@example.invalid", "commit", "-qm", "fixture")

    def test_recursive_group_membership_and_crate_owned_checks(self):
        self.assertEqual(set(self.packages), {"crypto-hash", "wire", "app"})
        self.assertEqual({task.id for task in self.select(crate=["wire"])}, {"native:wire", "authoring:wire"})

    def test_unknown_selection_is_an_error(self):
        for values in ({"crate": ["missing"]}, {"suite": ["missing"]}, {"task": ["missing:*"]}):
            with self.subTest(values=values), self.assertRaises(ValueError):
                self.select(**values)

    def test_changed_library_selects_transitive_dependents_without_fallback(self):
        self.initialize_git()
        (self.workspace / "crates/crypto/hash/src/lib.rs").write_text("pub fn value() -> u64 { 2 }\n")
        arguments = self.args(changed="HEAD")
        selected = runner.select(self.tasks, self.packages, self.config, arguments, self.root)
        self.assertEqual({task.owner for task in selected if task.suite == "native"}, {"crypto-hash", "wire", "app"})
        self.assertEqual(arguments.plan_data["fallbacks"], [])

    def test_readme_change_selects_only_documentation_checks(self):
        self.initialize_git()
        (self.root / "README.md").write_text("Updated documentation.\n")
        self.assertEqual({task.id for task in self.select(changed="HEAD")}, {"static:docs"})

    def test_unknown_functional_change_conservatively_selects_default_gate(self):
        self.initialize_git()
        (self.root / "unclassified.py").write_text("raise NotImplementedError\n")
        self.assertEqual({task.id for task in self.select(changed="HEAD")},
                         {task.id for task in self.select()})

    def test_shards_partition_selected_tasks(self):
        all_ids = {task.id for task in self.select()}
        shards = [{task.id for task in self.select(shard=f"{number}/3")} for number in range(1, 4)]
        self.assertEqual(set.union(*shards), all_ids)
        self.assertEqual(sum(map(len, shards)), len(all_ids))

    def test_nested_vendor_dependency_has_its_own_cargo_owner(self):
        self.make_crate("crypto/hash/vendor/backend", "backend")
        app = self.workspace / "crates/app/Cargo.toml"
        app.write_text('[package]\nname="app"\nversion="0.0.0"\nedition="2024"\n'
                       '[dependencies]\nvendored={package="backend",path="../crypto/hash/vendor/backend"}\n')
        manifest = self.workspace / "Cargo.toml"
        manifest.write_text(manifest.read_text() + 'exclude=["crates/crypto/hash/vendor/backend"]\n')
        self.refresh()
        self.assertNotIn("backend", self.packages)
        self.initialize_git()
        vendor = self.workspace / "crates/crypto/hash/vendor/backend/src/lib.rs"
        vendor.write_text("pub fn value() -> u64 { 2 }\n")
        arguments = self.args(changed="HEAD")
        selected = runner.select(self.tasks, self.packages, self.config, arguments, self.root)
        self.assertEqual({task.owner for task in selected if task.suite == "native"}, {"app"})
        self.assertEqual(arguments.plan_data["fallbacks"], [])

    def test_ci_adds_solver_runs_before_impact_filtering(self):
        (self.root / "unrelated").mkdir()
        self.initialize_git()
        self.tasks.extend([
            runner.Task("proof-audit:example", "proof-audit", [["true"]]),
            runner.Task("proof:example", "proof", [["true"]]),
            runner.Task("tla:callback", "tla", [["true"]], inputs=["cdk-rsx/crates/wire/src/**"]),
            runner.Task("downstream:owner", "downstream", [["true"]], packages=["cdk-rsx/crates/wire/Cargo.toml"]),
            runner.Task("tla:unrelated", "tla", [["true"]], inputs=["unrelated/**"]),
        ])
        self.config["selection"]["default"].append("proof-audit")
        hosted = {t.id for t in self.select(suite=["ci"])}
        self.assertIn("proof-audit:example", hosted)
        self.assertIn("tla:unrelated", hosted)
        self.assertNotIn("proof:example", hosted)
        (self.workspace / "crates/wire/src/lib.rs").write_text("pub fn value() -> u64 { 2 }\n")
        affected = {t.id for t in self.select(suite=["ci"], changed="HEAD")}
        self.assertTrue({"tla:callback", "downstream:owner"} <= affected)
        self.assertNotIn("tla:unrelated", affected)
        self.assertIn("proof:example", {t.id for t in self.select(suite=["ci", "proof"])})

    def test_multicrate_suites_require_declared_package_or_input_coverage(self):
        unrelated = self.root / "unrelated"
        unrelated.mkdir()
        (unrelated / "runner.py").write_text("# separate suite\n")
        self.initialize_git()
        (self.workspace / "crates/wire/src/lib.rs").write_text("pub fn value() -> u64 { 2 }\n")
        for suite in ("integration", "fuzz", "verification"):
            attached = runner.Task(f"{suite}:attached", suite, [["true"]], packages=["cdk-rsx/crates/wire/Cargo.toml"])
            unrelated_task = runner.Task(f"{suite}:unrelated", suite, [["true"]], inputs=["unrelated/**"])
            unowned = runner.Task(f"{suite}:unowned", suite, [["true"]])
            self.tasks.extend([attached, unrelated_task, unowned])
            with self.subTest(suite=suite):
                self.assertEqual({item.id for item in self.select(suite=[suite], changed="HEAD")}, {attached.id})

    def test_new_library_is_discovered_from_workspace_membership(self):
        self.initialize_git()
        self.make_crate("crypto/extra", "crypto-extra")
        self.refresh()
        self.assertIn("crypto-extra", self.packages)
        self.assertIn("native:crypto-extra", {task.id for task in self.select(changed="HEAD")})

    def test_optional_supported_feature_adds_its_reverse_dependency(self):
        self.make_crate("crypto/extra", "crypto-extra")
        self.make_crate("app", "cdk-rsx-app", '\n[dependencies]\n'
                        'optional={package="crypto-extra",path="../crypto/extra",optional=true}\n'
                        '[features]\nextra=["dep:optional"]\n')
        self.config["native_features"] = {"cdk-rsx-app": ["extra"]}
        self.refresh()
        self.initialize_git()
        (self.workspace / "crates/crypto/extra/src/lib.rs").write_text("pub fn value() -> u64 { 2 }\n")
        arguments = self.args(changed="HEAD")
        selected = runner.select(self.tasks, self.packages, self.config, arguments, self.root)
        self.assertEqual({task.owner for task in selected if task.suite == "native"}, {"crypto-extra", "cdk-rsx-app"})
        self.assertEqual(arguments.plan_data["fallbacks"], [])

    def test_facade_name_prefix_does_not_steal_crate_owned_checks(self):
        manifest = self.workspace / "Cargo.toml"
        manifest.write_text(manifest.read_text().replace('"crates/app"]', '"crates/app", "crates/cdk-rsx", "crates/cdk-rsx-wire"]'))
        for name in ("cdk-rsx", "cdk-rsx-wire"):
            self.make_crate(name, name)
        check = self.workspace / "crates/cdk-rsx-wire/tests/tools/check.py"
        check.parent.mkdir(parents=True)
        check.write_text("# independent authoring check\n")
        self.config["task"].append({"id":"authoring:cdk-wire", "suite":"authoring",
                                    "command":["python3", "cdk-rsx/crates/cdk-rsx-wire/tests/tools/check.py"]})
        self.refresh()
        selected = self.select(crate=["cdk-rsx-wire"])
        self.assertEqual({task.id for task in selected}, {"native:cdk-rsx-wire", "authoring:cdk-wire"})
        self.assertTrue(all(task.owner == "cdk-rsx-wire" for task in selected))

    def test_node_package_sets_follow_declarations_and_path_overrides(self):
        for relative in ('tests/rrt-chat/example.test.mjs', 'benches/rrt/example.test.mjs',
                         'benches/crypto/example.test.mjs'):
            path=self.root/relative; path.parent.mkdir(parents=True,exist_ok=True); path.write_text('// test\n')
        self.config['discovery']=[{'suite':'host','kind':'node','patterns':['tests/**/*.test.mjs','benches/**/*.test.mjs'],
                                  'exclude':[], 'node_packages':['tests/pocketic']}]
        self.config['node_package_overrides']={'tests/rrt-chat/':['tests/pocketic','tests/rrt-chat'],
                                               'benches/rrt/':['tests/pocketic','benches/rrt']}
        tasks,_=runner.discover(self.root,self.config,env=self.environment)
        by_id={task.id:task for task in tasks}
        self.assertEqual(by_id['prepare:wire-runtime'].node_packages,[])
        self.assertEqual(by_id['host:tests/rrt-chat/example.test.mjs'].node_packages,['tests/pocketic','tests/rrt-chat'])
        self.assertEqual(by_id['host:benches/rrt/example.test.mjs'].node_packages,['tests/pocketic','benches/rrt'])
        self.assertEqual(by_id['host:benches/crypto/example.test.mjs'].node_packages,['tests/pocketic'])

    def test_prerequisites_are_restored_after_selection_and_sharding(self):
        self.tasks += [runner.Task("prepare", "host", [["true"]]),
                       runner.Task("host:one", "host", [["true"]], dependencies=["prepare"])]
        selected = runner.select(self.tasks, self.packages, self.config, self.args(task=["host:one"]), self.root)
        self.assertEqual({task.id for task in selected}, {"prepare", "host:one"})


if __name__ == "__main__":
    unittest.main()
