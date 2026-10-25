#!/usr/bin/env python3
"""Small real-process cancellation gates; no Rust compilation or network."""
from contextlib import redirect_stderr
import hashlib
import importlib.util
import io
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import threading
import time
import unittest
from unittest.mock import patch

SPEC = importlib.util.spec_from_file_location("parallel_trial", Path(__file__).with_name("build-parallel.py"))
trial = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(trial)


def wait_for(path, seconds=5):
    deadline = time.monotonic() + seconds
    while not path.exists():
        if time.monotonic() > deadline:
            raise TimeoutError(path)
        time.sleep(0.005)


class Guard:
    def __init__(self):
        self.checks = 0

    def verify(self):
        self.checks += 1

    def validate(self, *_):
        self.verify()


class ParallelTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory(prefix="parallel-stage-tests-", dir=trial.SDK / "tmp")
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.interface = self.root / "app.wire.json"
        self.raw = self.root / "app.raw.wasm"
        self.guard = Guard()
        self.stages = trial.Stages(self.root / "native", self.guard, self.root / "evidence")
        self.env = os.environ.copy()

    def execute(self, script):
        with redirect_stderr(io.StringIO()):
            return trial.builder.run([sys.executable, "-c", script], cwd=self.root,
                                     env=self.env, capture=True)

    def native(self):
        self.interface.write_text('{"methods": []}' )
        return {"features": [], "fresh": False}

    def wasm(self):
        self.raw.write_bytes(b"raw")
        return self.raw, {"features": [], "fresh": False}

    def test_success_overlaps_and_joins_both_workers(self):
        barrier = threading.Barrier(2)

        def native():
            barrier.wait(timeout=2)
            return self.native()

        def wasm():
            barrier.wait(timeout=2)
            return self.wasm()

        result = self.stages.run(native, wasm, self.interface)
        self.assertEqual(result[0]["features"], result[1][1]["features"])
        self.assertEqual(self.guard.checks, 2)
        self.assertFalse(self.stages.processes.children)
        self.assertEqual((self.root / "evidence/native-success.wire.json").read_text(), '{"methods": []}' )

    def test_sequential_control_uses_the_same_actions_and_artifact_recording(self):
        self.stages.parallel = False
        self.stages.run(self.native, self.wasm, self.interface)
        self.assertEqual(set(self.stages.results), {"native", "wasm"})
        events = [json.loads(line) for line in (self.root / "evidence/events.jsonl").read_text().splitlines()]
        self.assertEqual([(r["event"], r.get("stage")) for r in events[:4]],
                         [("stage-start", "native"), ("stage-end", "native"),
                          ("stage-start", "wasm"), ("stage-end", "wasm")])

    def test_failure_stops_and_reaps_process_group_with_escalation(self):
        # Grandchild accepts TERM and is reaped by its parent. Parent ignores
        # TERM, so the coordinator must escalate to KILL and reap that process.
        script = """
import os,pathlib,signal,subprocess,sys,time
signal.signal(signal.SIGTERM,signal.SIG_IGN)
child=subprocess.Popen([sys.executable,'-c','import pathlib,signal,time;signal.signal(signal.SIGTERM,signal.SIG_DFL);pathlib.Path("child-ready").touch();time.sleep(60)'])
while not pathlib.Path('child-ready').exists(): time.sleep(.005)
pathlib.Path('pid').write_text(str(os.getpid()))
pathlib.Path('ready').touch()
child.wait()
pathlib.Path('grandchild-reaped').touch()
while True: time.sleep(.1)
"""

        def native():
            self.execute(script)
            return self.native()

        def wasm():
            wait_for(self.root / "ready")
            raise ValueError("raw Wasm failed")

        started = time.monotonic()
        with self.assertRaisesRegex(ValueError, "raw Wasm failed"):
            self.stages.run(native, wasm, self.interface)
        self.assertLess(time.monotonic() - started, 4)
        self.assertTrue((self.root / "grandchild-reaped").exists())
        with self.assertRaises(ProcessLookupError):
            os.kill(int((self.root / "pid").read_text()), 0)
        self.assertFalse(self.stages.processes.children)
        self.assertEqual(self.guard.checks, 2)

    def test_keyboard_interrupt_cancels_a_running_peer_and_reaps_before_return(self):
        def native():
            self.execute("import pathlib,time;pathlib.Path('ready').touch();time.sleep(60)")
            return self.native()

        def interrupted(_):
            wait_for(self.root / "ready")
            raise KeyboardInterrupt()

        with patch.object(trial, "as_completed", side_effect=interrupted), self.assertRaises(KeyboardInterrupt):
            self.stages.run(native, self.wasm, self.interface)
        self.assertFalse(self.stages.processes.children)
        self.assertEqual(self.guard.checks, 2)

    def test_spawn_after_cancellation_is_immediately_stopped(self):
        registry = trial.Processes(grace=0.01)
        registry.cancel()
        child = subprocess.Popen([sys.executable, "-c", "import time;time.sleep(60)"], start_new_session=True)
        registry.add(child)
        self.assertLess(child.wait(timeout=2), 0)
        registry.remove(child)
        self.assertFalse(registry.children)

    def test_source_is_rechecked_after_failure_without_masking_primary_error(self):
        def verify():
            self.guard.checks += 1
            if self.guard.checks > 1:
                raise ValueError("source changed")

        self.guard.verify = verify

        def failed():
            raise ValueError("compiler failed")

        with self.assertRaisesRegex(ValueError, "compiler failed") as caught:
            self.stages.run(failed, self.wasm, self.interface)
        self.assertTrue(any("source changed" in note for note in caught.exception.__notes__))
        self.assertFalse(self.stages.processes.children)

    def test_source_change_after_success_is_rejected(self):
        def verify():
            self.guard.checks += 1
            if self.guard.checks > 1:
                raise ValueError("source changed")

        self.guard.verify = verify
        with self.assertRaisesRegex(ValueError, "source changed"):
            self.stages.run(self.native, self.wasm, self.interface)

    def test_same_physical_target_is_rejected(self):
        self.stages.native_target = self.root
        with self.assertRaisesRegex(ValueError, "distinct physical"):
            self.stages.validate({}, {}, {}, [], None, {"CARGO_TARGET_DIR": str(self.root)})

    def test_manifest_hash_and_relative_input_hash_are_both_checked(self):
        source = self.root / "input.rs"
        source.write_text("fixed")
        manifest = self.root / "inputs.json"
        manifest.write_text(json.dumps({"format": 1, "inputs": {
            "input.rs": hashlib.sha256(source.read_bytes()).hexdigest(),
        }}))
        frozen = trial.FrozenInputs(manifest, self.root)
        source.write_text("other")
        with self.assertRaisesRegex(ValueError, "frozen input changed"):
            frozen.verify()
        source.write_text("fixed")
        manifest.write_text(manifest.read_text() + "\n")
        with self.assertRaisesRegex(ValueError, "manifest changed"):
            frozen.verify()


if __name__ == "__main__":
    unittest.main()
