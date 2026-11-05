"""Caller regressions for indexed/permission erasure qualification gates."""
from contextlib import ExitStack, redirect_stdout
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch
import io
import json
import tempfile
import unittest

import creusot
import creusot_index


class IndexedCallerAdmission(unittest.TestCase):
    def run_fixture(self, *, omission=False, source_change=False, stage_change=False,
                    unrelated_error=False, green_rejection=False):
        with tempfile.TemporaryDirectory(dir=creusot.TEMP) as directory, ExitStack() as mocks:
            temp = Path(directory)
            fixture = temp / 'fixture.rs'
            fixture.write_text('mod proof { fn checked() {} }\n')
            expected = {'checked/proof.json': frozenset({'vc_checked', 'vc_dependency'} if omission else {'vc_checked'})}
            rejects = unrelated_error or green_rejection
            rows = lambda source: [('control', source, 'proof', 'proof::checked')] if rejects else [('logical', source, 'proof', None)]

            def run(argv, *, cwd, stdout, **_kwargs):
                cwd = Path(cwd)
                root = cwd / 'verif/page_pool_creusot_rlib/proof'
                root.mkdir(parents=True, exist_ok=True)
                if '--only=prove' in argv:
                    target = root / 'checked/proof.json'
                    target.parent.mkdir()
                    target.write_text(json.dumps({'profile': [], 'proofs': {'Coma': {'vc_checked': {'prover': 'z3', 'time': 0.001}}}}))
                    if source_change:
                        fixture.write_text('changed after translation\n')
                if stage_change:
                    (cwd / 'src/lib.rs').write_text('changed staged source\n')
                if unrelated_error:
                    stdout.write('error: failed #[erasure] check for proof::unrelated\n')
                    return SimpleNamespace(returncode=1)
                return SimpleNamespace(returncode=0)

            mocks.enter_context(patch.object(creusot, 'TEMP', temp))
            mocks.enter_context(patch.object(creusot, 'validate_source'))
            mocks.enter_context(patch.object(creusot, 'git', return_value='fixture-source'))
            mocks.enter_context(patch.object(creusot, 'validate_binaries', return_value={'fixture': 'pinned'}))
            mocks.enter_context(patch.object(creusot_index.subprocess, 'run', side_effect=run))
            inventory = mocks.enter_context(patch.object(creusot_index.creusot_report, 'goal_inventory', return_value=expected))
            with redirect_stdout(io.StringIO()):
                creusot_index.qualify(fixture, ('checked',), rows)
            return inventory.call_count

    def test_missing_imported_goal_is_rejected_even_with_green_process(self):
        with self.assertRaisesRegex(RuntimeError, 'Missing or unexpected verification goals'):
            self.run_fixture(omission=True)

    def test_original_source_change_before_consumption_is_rejected(self):
        with self.assertRaisesRegex(RuntimeError, 'Index proof input changed'):
            self.run_fixture(source_change=True)

    def test_staged_source_change_before_inventory_is_rejected(self):
        with self.assertRaisesRegex(RuntimeError, 'Index staged input changed'):
            self.run_fixture(stage_change=True)

    def test_wrong_function_rejection_is_not_control_success(self):
        with self.assertRaisesRegex(RuntimeError, 'unexpected reason'):
            self.run_fixture(unrelated_error=True)

    def test_green_process_is_not_control_success(self):
        with self.assertRaisesRegex(RuntimeError, 'Altered builtin indexing accepted'):
            self.run_fixture(green_rejection=True)

    def test_complete_independently_scoped_fixture_passes(self):
        self.assertEqual(self.run_fixture(), 1)


if __name__ == '__main__':
    unittest.main()
