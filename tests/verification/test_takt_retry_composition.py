"""Check the Takt producer/caller handoff without invoking Kani."""
from pathlib import Path
import unittest
from unittest.mock import call, patch

import takt_retry as t


class TaktManual(unittest.TestCase):
    def test_guard_and_reachability_are_inventoried(self):
        manifest = t.audit_source()
        self.assertIn(t.GUARD, t.inputs())
        self.assertIn('ACCEPT_READ_ONLY: [bool; 8] = [true, true, true, true, false, false, false, false]', t.source())
        self.assertIn('ACCEPT_IDEMPOTENT: [bool; 8] = [true, true, false, false, false, false, false, false]', t.source())
        self.assertIn('ACCEPT_RECONCILE: [bool; 8] = [' + ', '.join(['false'] * 8) + ']', t.source())
        checks = t.kani.kani_obligations.required(t.register('manual-refinement'),
            {'manual_refinement'}, manifest=manifest)['manual_refinement']
        self.assertEqual((len(checks), sum(c.category == 'cover' for c in checks)), (11, 7))
        accepted = manifest['manual']['accept']
        for bad in ([0, 0], [1, 0], [-1], [True], [8], ['0']):
            with self.subTest(slots=bad), self.assertRaises(RuntimeError):
                t.manual_guard({**accepted, 'ReadOnly': bad})
        with self.assertRaises(RuntimeError):
            t.manual_guard({'Reconcile': []})

    def test_both_original_runs_are_required_and_rechecked(self):
        with patch.object(t.kani, 'git', return_value=str(t.ROOT)), \
                patch.object(t.run_receipt, 'checkout', return_value={'factory': 'head'}), \
                patch.object(t.kani.kani_install, 'capture', return_value={}), \
                patch.object(t, 'run', side_effect=lambda suite: (Path(suite), suite + '-seal')) as run, \
                patch.object(t, 'revalidate') as check:
            check.side_effect = [{'status': 'EXPECTED_COUNTEREXAMPLE'}, {'status': 'PASS'}]
            ticket = t.compose()
            actions = ['manual-negative', 'manual-refinement']
            self.assertEqual(run.call_args_list, [call(s) for s in actions])
            self.assertEqual(check.call_args_list, [call(Path(s), s, s + '-seal') for s in actions])
            self.assertEqual(list(ticket['runs']), actions)
            check.side_effect = [{'status': 'EXPECTED_COUNTEREXAMPLE'}, {'status': 'EXPERIMENTAL_UNQUALIFIED'}]
            with self.assertRaisesRegex(RuntimeError, 'Unqualified'):
                t.compose()
            self.assertEqual(run.call_count, 4)
            check.side_effect = [{'status': 'PASS'}]
            with self.assertRaisesRegex(RuntimeError, 'Unqualified'):
                t.compose()
            run.side_effect = RuntimeError('missing verifier')
            with self.assertRaisesRegex(RuntimeError, 'missing verifier'):
                t.compose()

    def test_clean_checkout_and_exact_root_precede_invocation(self):
        with patch.object(t, 'run') as run, patch.object(t.kani, 'git', return_value='/wrong'):
            with self.assertRaisesRegex(RuntimeError, 'Wrong producer root'):
                t.compose()
            run.assert_not_called()
        with patch.object(t, 'run') as run, patch.object(t.kani, 'git', return_value=str(t.ROOT)), \
                patch.object(t.run_receipt, 'checkout', side_effect=RuntimeError('dirty')):
            with self.assertRaisesRegex(RuntimeError, 'dirty'):
                t.compose()
            run.assert_not_called()
