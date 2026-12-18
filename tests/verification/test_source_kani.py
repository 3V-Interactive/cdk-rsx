"""Verify the common source runner without starting the solver."""
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import rechain_pure
import rechain_reader
import source_kani as source


class SourceKani(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.output = Path(temp.name)
        self.files = {'main.rs': b'mod owner;', 'owner/mod.rs': b''}
        self.enterContext(patch.dict(source.kani.EXPECTED_HARNESSES))
        self.enterContext(patch.dict(source.kani.NEGATIVE_CONTROLS))
        environment = dict.fromkeys(('KANI_HOME', 'RUSTUP_HOME', 'RUSTUP_AUTO_INSTALL',
                                     'RUSTC', 'CARGO', 'RUSTUP_TOOLCHAIN', 'PYTHONDONTWRITEBYTECODE'), 'x')
        self.enterContext(patch.object(source.kani, 'environment', return_value=environment))

    def test_rechain_routes_each_harness_and_exact_negative_to_shared_runner(self):
        for module in (rechain_pure, rechain_reader):
            with self.subTest(module=module.__name__), patch('sys.argv', ['runner', 'all']), \
                    patch.object(source, 'run') as run:
                module.main()
                self.assertTrue(set(source.INPUTS) <= set(module.inputs()))
                self.assertEqual(run.call_count, len(module.SUITES))
                for (suite, harnesses), call in zip(module.SUITES.items(), run.call_args_list, strict=True):
                    self.assertEqual(call.args, (module.PREFIX.rstrip('-'), suite, harnesses))
                    self.assertEqual(call.kwargs, dict(scope=module.SCOPE, inputs=module.inputs,
                                                       audit=module.audit_source, stage=module.staged_sources,
                                                       negative=module.NEGATIVES.get(suite)))

    def test_isolated_stage_with_exact_selection(self):
        staged, command, env = source.prepare(self.output, 'demo', {'right', 'left'}, self.files,
                                               cbmc_args=('--unwindset', 'memcmp.0:36'))
        self.assertIn('--exact', command)
        self.assertEqual(command[-7:], ['--harness', 'left', '--harness', 'right',
                                       '--cbmc-args', '--unwindset', 'memcmp.0:36'])
        self.assertEqual(env['CARGO_HOME'], str(self.output / 'cargo-home'))
        self.assertEqual(env['TMPDIR'], str(self.output / 'temp'))
        source.run_receipt.verify_staged(self.output, staged)
        (self.output / 'owner/mod.rs').write_text('changed')
        with self.assertRaisesRegex(RuntimeError, 'Staged input changed'):
            source.run_receipt.verify_staged(self.output, staged)

    def test_freshness_and_exact_control_marker(self):
        (self.output / 'result.json').write_text('{}')
        with self.assertRaisesRegex(RuntimeError, 'fresh'):
            source.prepare(self.output, 'demo', {'example'}, self.files)
        (self.output / 'result.json').unlink()
        source.prepare(self.output, 'demo', {'example'}, self.files, negative='designated')
        self.assertEqual(source.kani.NEGATIVE_CONTROLS['demo'], 'designated')
        self.assertEqual(source.kani.EXPECTED_HARNESSES['demo'], {'example'})

    def test_invalid_selection_rejected_before_writing(self):
        for files in ({}, {'main.rs': b'', '../outside.rs': b''},
                      {'main.rs': b'', 'result.json': b''}):
            with self.subTest(files=files), self.assertRaises(RuntimeError):
                source.prepare(self.output, 'demo', {'example'}, files)
            self.assertFalse(any(self.output.iterdir()))
