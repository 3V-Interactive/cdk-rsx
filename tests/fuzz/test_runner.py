"""Coverage campaign accounting without a compiler or live fuzz workers."""
from argparse import Namespace
from contextlib import redirect_stdout
from io import StringIO
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest import mock

import run as runner


class CoverageRun(unittest.TestCase):
    def setUp(self):
        runner.TMP.mkdir(exist_ok=True)
        tmp = Path(self.enterContext(tempfile.TemporaryDirectory(dir=runner.TMP)))
        tool = tmp / "tools/bin/cargo-fuzz"
        tool.parent.mkdir(parents=True)
        tool.touch()
        self.enterContext(mock.patch.object(runner, "TMP", tmp))
        self.enterContext(mock.patch.object(runner.subprocess, "check_output",
                                            return_value=f"cargo-fuzz {runner.CARGO_FUZZ_VERSION}"))
        self.enterContext(mock.patch.object(runner, "call", self.worker))
        self.launches = []
        self.outcomes = {}

    def worker(self, command, env, **kwargs):
        if command[1] == "metadata":
            return
        boundary = command.index("--")
        name, corpus = command[boundary - 2:boundary]
        flags = command[boundary + 1:]
        directory = Path(next(f.split("=", 1)[1] for f in flags if f.startswith("-artifact_prefix=")))
        self.launches.append((name, corpus, directory, flags))
        code, files = self.outcomes.get(name, (0, []))
        for filename in files:
            (directory / filename).write_bytes(b"input")
        if code:
            raise subprocess.CalledProcessError(code, command)

    def campaign(self, target="wire", jobs=2):
        args = Namespace(action="fuzz", target=target, jobs=jobs, seconds=10, seed=42)
        self.output = StringIO()
        with redirect_stdout(self.output):
            runner.coverage_run({"RUSTC": "rustc"}, args)

    def test_all_campaign_seeds_each_target_with_its_authored_inputs(self):
        self.campaign("all")
        self.assertEqual(tuple(name for name, *_ in self.launches), runner.TARGETS)
        for name, corpus, *_ in self.launches:
            with self.subTest(target=name):
                seeds = list((runner.ROOT / "seeds" / name).glob("*.hex"))
                self.assertTrue(seeds)
                self.assertEqual(
                    {path.name: path.read_bytes() for path in corpus.iterdir()},
                    {"seed-" + path.stem: runner.decode_hex(path) for path in seeds},
                )

    def test_last_worker_success_does_not_hide_earlier_failure(self):
        for artifact in ("crash-1", "timeout-2", "oom-3", "leak-4"):
            with self.subTest(artifact=artifact):
                self.outcomes["wire"] = (0, [artifact])
                with self.assertRaisesRegex(RuntimeError, "fuzz targets failed: wire$"):
                    self.campaign()
                _, _, directory, flags = self.launches[-1]
                self.assertIn("-fork=2", flags)
                self.assertIn(str(directory), self.output.getvalue())
                self.assertIn(artifact, self.output.getvalue())

    def test_new_campaign_reuses_corpus_and_isolates_both_old_and_repeated_crashes(self):
        self.outcomes["wire"] = (0, ["crash-same"])
        with self.assertRaises(RuntimeError):
            self.campaign()
        _, corpus, first, _ = self.launches[-1]
        (corpus / "interesting").write_bytes(b"retain me")
        self.outcomes.clear()
        self.campaign()
        _, reused, clean, _ = self.launches[-1]
        self.assertNotEqual(clean, first)
        self.assertNotIn("crash-same", self.output.getvalue())
        self.assertEqual((reused / "interesting").read_bytes(), b"retain me")
        self.outcomes["wire"] = (0, ["crash-same"])
        with self.assertRaises(RuntimeError):
            self.campaign()
        _, _, last, _ = self.launches[-1]
        self.assertEqual(len({first, clean, last}), 3)
        for directory in (first, last):
            self.assertTrue((directory / "crash-same").is_file())

    def test_nonzero_and_saved_failure_count_once_and_remaining_targets_run(self):
        self.outcomes.update(wire=(77, ["crash-a", "crash-b"]), heap=(1, []))
        targets = ("wire", "heap", "executor")
        with mock.patch.object(runner, "TARGETS", targets):
            with self.assertRaisesRegex(RuntimeError, "fuzz targets failed: wire, heap$"):
                self.campaign("all")
        self.assertEqual(tuple(name for name, *_ in self.launches), targets)
        self.assertIn("3 targets, 2 failed, 1 with saved inputs", self.output.getvalue())
        self.assertIn("failed wire: exit 77", self.output.getvalue())
        self.assertIn("failed heap: exit 1", self.output.getvalue())

    def test_slow_inputs_are_advisory(self):
        self.outcomes["wire"] = (0, ["slow-unit-1"])
        self.campaign(jobs=1)
        self.assertIn("0 failed, 1 with saved inputs", self.output.getvalue())
        self.assertIn("slow-unit-1", self.output.getvalue())


if __name__ == "__main__":
    unittest.main()
