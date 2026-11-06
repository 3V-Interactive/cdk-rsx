"""The reusable CLI must schedule every registered negative control."""
from pathlib import Path
import tempfile
import unittest
from unittest.mock import call, patch

import creusot


class ControlDispatch(unittest.TestCase):
    def dispatch(self, arguments):
        with tempfile.TemporaryDirectory() as directory, patch.object(creusot, 'TEMP', Path(directory)), \
                patch.object(creusot, 'run') as run:
            creusot.main(arguments)
            return run.call_args_list

    def controls(self):
        return [call(False, name) for name in (*creusot.ERASURE_CONTROLS, 'semantic', *creusot.MODEL_CONTROLS)]

    def test_controls_cli_includes_both_handoff_models_and_every_registry_entry(self):
        calls = self.dispatch(['controls'])
        self.assertEqual(calls, self.controls())
        self.assertIn(call(False, 'payload-bound-model'), calls)
        self.assertIn(call(False, 'dirty-handoff'), calls)
        self.assertEqual(len(calls), len({args.args[1] for args in calls}))
        with patch.dict(creusot.MODEL_CONTROLS, {'future-model-control': ()}):
            self.assertIn(call(False, 'future-model-control'), self.dispatch(['controls']))

    def test_normal_run_automates_the_same_complete_controls(self):
        self.assertEqual(self.dispatch(['run']), [call(False, scope='all'), *self.controls()])

    def test_focused_runs_select_only_the_named_scope(self):
        for scope in set(creusot.PROOF_SCOPES) - {'all'}:
            with self.subTest(scope=scope):
                self.assertEqual(self.dispatch(['run', '--scope', scope]), [call(False, scope=scope)])

    def test_initializer_scope_selects_and_admits_actual_initializer_reports(self):
        self.assertEqual(creusot.scope_paths('initializer'), ('page_pool/proof/initialize',))
        expected = creusot.scope_reports('initializer')
        self.assertEqual(set(expected), {name for name in creusot.creusot_report.EXPECTED
                                        if name.startswith('initialize/')})
        self.assertIn('initialize/impl_Pool_B/initialize_proof/proof.json', expected)
        self.assertFalse(any(name.startswith(('claim/', 'provider/')) for name in expected))
        self.assertEqual(creusot.scope_paths('handoff'),
                         ('page_pool/proof/claim', 'page_pool/proof/provider'))
        self.assertEqual(set(creusot.scope_reports('claim')),
                         {'claim/impl_Pool_B/claim_proof/proof.json'})
        self.assertEqual(creusot.scope_paths('all'), ('page_pool/proof',))
        self.assertEqual(creusot.scope_reports('all'), creusot.creusot_report.EXPECTED)

    def test_completeness_scope_checks_actual_consumer_and_every_search_lemma(self):
        selected = set(creusot.scope_reports('claim-completeness'))
        self.assertIn('claim/impl_Pool_B/claim_proof/proof.json', selected)
        self.assertIn('claim/claim_committed_without_growth/proof.json', selected)
        self.assertEqual(selected, {name for name in creusot.creusot_report.EXPECTED
                                    if name.startswith('claim/')})
        helpers = set(creusot.scope_reports('claim-search-lemmas'))
        self.assertEqual(helpers, {name for name in selected if name.startswith('claim/search/')})
        self.assertEqual(len(helpers), 8)
        self.assertFalse(any(name.startswith('provider/') for name in selected))

    def test_individual_controls_remain_available_without_other_runs(self):
        for name in (*creusot.ERASURE_CONTROLS, 'semantic', *creusot.MODEL_CONTROLS):
            with self.subTest(name=name):
                self.assertEqual(self.dispatch(['run', '--control', name]), [call(False, name)])

    def test_chain_scope_checks_same_call_metadata_and_real_owning_consumer(self):
        selected = set(creusot.scope_reports('claim-chain'))
        self.assertIn('claim/completeness/impl_Pool_B/claim_committed_proof/proof.json', selected)
        self.assertIn('claim/claim_committed_without_growth/proof.json', selected)
        self.assertIn('claim/marked_valid/proof.json', selected)
        self.assertIn('claim/chain_alignment_one/proof.json', selected)
        self.assertIn('claim/chain_singleton_run/proof.json', selected)
        self.assertIn('provider/resource_admission/committed_claim_borrowed_image/proof.json', selected)
        self.assertIn('provider/resource_admission/actual_committed_owner_witness/proof.json', selected)
        self.assertIn('release/impl_Pool_B/release_proof/proof.json', selected)
        self.assertNotIn('claim/impl_Pool_B/claim_proof/proof.json', selected)

    def test_translation_only_does_not_schedule_proof_search(self):
        self.assertEqual(self.dispatch(['run', '--translate-only']), [call(True, scope='all')])


if __name__ == '__main__':
    unittest.main()
