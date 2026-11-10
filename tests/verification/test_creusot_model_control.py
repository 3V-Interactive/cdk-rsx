"""Count's open-only anchor needs a real closed producer in the same proof run."""
from pathlib import Path
from contextlib import ExitStack, redirect_stdout
from types import SimpleNamespace
import json
import io
import tempfile
import unittest
from unittest.mock import patch

import creusot
import creusot_report as reports


class ModelControlSupport(unittest.TestCase):
    anchor = 'counting/bit_population_anchor/proof.json'
    support = 'counting/ceil32_model_checked/proof.json'

    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.output = Path(temp.name)
        self.root = self.output / 'verif/page_pool_creusot_rlib/page_pool/proof'
        self.expected = {name: reports.EXPECTED[name] for name in (self.anchor, self.support)}
        self.goals = {self.anchor: frozenset((self.expected[self.anchor],)),
                      self.support: frozenset((self.expected[self.support], 'vc_support_import'))}
        # The real directory validator also sees unrelated source inventories,
        # but must admit exactly the two selected reports, never extra reports.
        self.full_inventory = {**self.goals, 'unselected/proof.json': frozenset(('vc_unselected',))}
        self.write(self.anchor, {self.expected[self.anchor]: None})
        self.write(self.support, {name: self.leaf() for name in self.goals[self.support]})
        (self.output / 'run.log').write_text('Goal Coma.vc_bit_population_anchor: unproved\n'
            "Error: 1 unproved file\nError: 'why3find prove' failed\n")

    def leaf(self):
        return {'prover': 'z3', 'time': 0.01}

    def write(self, name, goals):
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps({'profile': [], 'proofs': {'Coma': goals}}))

    def validate(self, code=1):
        # A full source inventory remains required; only proof.json is selected.
        return creusot.validate_model_control(self.output, 'count-model', self.full_inventory, code)

    def test_only_confirmed_controls_select_the_existing_ceil_producer_with_their_anchor(self):
        self.assertEqual(creusot.MODEL_CONTROL_SUPPORT, {
            'claim-chain-run-model': ('claim/search/committed_request',),
            'claim-chain-free-model': ('claim/search/committed_request',),
            'claim-chain-success-model': ('claim/search/committed_request',),
            'claim-root-frame-model': ('claim/search/committed_request',),
            'claim-skip-model': ('claim/search/committed_cursor_bound',),
            'claim-exhaustion-model': ('claim/search/committed_request',),
            'count-model': ('counting/ceil32_model_checked',),
            'equality-model': ('counting/ceil32_model_checked',),
        })
        self.assertEqual(creusot.model_control_paths('count-model'), (
            'page_pool/proof/counting/bit_population_anchor', 'page_pool/proof/counting/ceil32_model_checked'))
        for control, values in creusot.MODEL_CONTROLS.items():
            if control in creusot.MODEL_CONTROL_SUPPORT:
                self.assertEqual(creusot.model_control_paths(control),
                                 ('page_pool/proof/' + values[3], *(
                                     'page_pool/proof/' + value for value in creusot.MODEL_CONTROL_SUPPORT[control])))
            else:
                self.assertEqual(creusot.model_control_paths(control), ('page_pool/proof/' + values[3],))

    def test_registered_model_controls_target_one_current_source_anchor(self):
        for name, (file, old, new, target) in creusot.MODEL_CONTROLS.items():
            with self.subTest(control=name):
                self.assertEqual((creusot.PROOF_DIR / file).read_text().count(old), 1)
                self.assertNotEqual(old, new)
                self.assertIn(target + '/proof.json', reports.EXPECTED)

    def test_internal_claim_control_follows_the_constructed_chain_and_loan_rejoin(self):
        file, old, new, target = creusot.MODEL_CONTROLS['claim-chain-internal-model']
        self.assertEqual(file, 'resource_admission.rs')
        self.assertEqual(target, 'provider/resource_admission/committed_claim_borrowed_image')
        self.assertEqual(creusot.model_control_paths('claim-chain-internal-model'),
                         ('page_pool/proof/' + target,))
        source = (creusot.PROOF_DIR / file).read_text()
        body = creusot.function_body(source, 'committed_claim_borrowed_image')
        self.assertEqual(body.count(old), 1)
        changed = body.replace(old, new)
        control = changed.index('proof_assert!(first.start == second.start);')
        for step in ('let second = ', 'let released = ', 'drop(pool);',
                     'drop(metadata_permission);', 'drop(payload_permission);', 'drop(whole);'):
            self.assertLess(changed.index(step), control)
        # Keep every original success/effect/release fact and every owning step.
        self.assertEqual(changed.replace('    proof_assert!(first.start == second.start);\n', ''), body)
        self.assertIn('proof_assert!(first.start != second.start);', changed)
        self.assertIn('let remaining = 3usize - first.start;', body)

    def test_each_first_start_case_follows_the_complete_original_chain_and_rejoin(self):
        for name, start in (('claim-chain-first-one-model', 1), ('claim-chain-first-two-model', 2)):
            with self.subTest(control=name):
                file, old, new, target = creusot.MODEL_CONTROLS[name]
                self.assertEqual(file, 'resource_admission.rs')
                self.assertEqual(target, 'provider/resource_admission/committed_claim_borrowed_image')
                self.assertEqual(creusot.model_control_paths(name), ('page_pool/proof/' + target,))
                body = creusot.function_body((creusot.PROOF_DIR / file).read_text(),
                                            'committed_claim_borrowed_image')
                self.assertEqual(body.count(old), 1)
                changed = body.replace(old, new)
                assertion = '    proof_assert!(first.start != ' + str(start) + 'usize || first.start == second.start);\n'
                self.assertEqual(changed.count(assertion), 1)
                self.assertEqual(changed.replace(assertion, ''), body)
                at = changed.index(assertion.strip())
                for step in ('let second = ', 'let released = ',
                             'proof_assert!(root@ == *root_before);', 'drop(pool);',
                             'drop(metadata_permission);', 'drop(payload_permission);',
                             'proof_assert!(whole.inner.val_unsized()@[0] == root_before[0]);',
                             'drop(whole);'):
                    self.assertLess(changed.index(step), at)
                self.assertIn('proof_assert!(first.start != second.start);', changed)

    def test_open_only_anchor_and_closed_support_imports_are_admitted(self):
        self.assertEqual(self.validate(), {'files': 2, 'goal_count': 3, 'prover_leaves': 2, 'open_goals': 1})
        with self.assertRaisesRegex(RuntimeError, 'designated subgoal unproved'):
            reports.validate_expected_rejection({'profile': [], 'proofs': {'Coma': {
                self.expected[self.anchor]: None}}}, self.expected[self.anchor], self.goals[self.anchor])

    def test_missing_support_or_extra_report_cannot_qualify(self):
        (self.root / self.support).unlink()
        with self.assertRaisesRegex(RuntimeError, 'proof files'): self.validate()
        self.write(self.support, {name: self.leaf() for name in self.goals[self.support]})
        self.write('unselected/proof.json', {'vc_unselected': self.leaf()})
        with self.assertRaisesRegex(RuntimeError, 'proof files'): self.validate()

    def test_support_main_and_every_import_must_close_and_match_inventory(self):
        for goal in self.goals[self.support]:
            self.write(self.support, {name: None if name == goal else self.leaf() for name in self.goals[self.support]})
            with self.subTest(goal=goal), self.assertRaises(RuntimeError): self.validate()
        for changed in ({self.expected[self.support]: self.leaf()},
                        {self.expected[self.support]: self.leaf(), 'vc_unrelated': self.leaf()}):
            self.write(self.support, changed)
            with self.subTest(goals=changed), self.assertRaisesRegex(RuntimeError, 'verification goals'): self.validate()

    def test_green_negative_wrong_diagnostic_or_wrong_report_root_cannot_qualify(self):
        with self.assertRaisesRegex(RuntimeError, 'did not produce a failed proof'): self.validate(code=0)
        for log in ('Goal Coma.vc_unrelated: unproved\nError: 1 unproved file\n',
                    'Goal Coma.vc_bit_population_anchor: unproved\nError: 2 unproved files\n'):
            (self.output / 'run.log').write_text(log)
            with self.subTest(log=log), self.assertRaisesRegex(RuntimeError, 'Unexpected logical control diagnostics'):
                self.validate()
        moved = self.output / 'wrong-root.json'
        (self.root / self.anchor).rename(moved)
        with self.assertRaisesRegex(RuntimeError, 'did not produce a failed proof'): self.validate()

    def test_exactly_the_anchor_main_must_remain_open(self):
        self.write(self.anchor, {self.expected[self.anchor]: self.leaf()})
        with self.assertRaisesRegex(RuntimeError, 'exactly one open leaf'): self.validate()
        self.write(self.anchor, {self.expected[self.anchor]: {'tactic': 'split_vc', 'children': [None, None]}})
        with self.assertRaisesRegex(RuntimeError, 'exactly one open leaf'): self.validate()

    def test_equality_anchor_uses_the_same_complete_support_validation(self):
        anchor = 'equality/run_model_matches_oracle/proof.json'
        (self.root / self.anchor).unlink()
        self.write(anchor, {reports.EXPECTED[anchor]: None})
        inventory = {anchor: frozenset((reports.EXPECTED[anchor],)), self.support: self.goals[self.support]}
        (self.output / 'run.log').write_text('Goal Coma.vc_run_model_matches_oracle: unproved\n'
            "Error: 1 unproved file\nError: 'why3find prove' failed\n")
        result = creusot.validate_model_control(self.output, 'equality-model', inventory, 1)
        self.assertEqual(result, {'files': 2, 'goal_count': 3, 'prover_leaves': 2, 'open_goals': 1})

    def test_other_model_controls_keep_the_single_file_closed_leaf_requirement(self):
        relative = 'counting/ceil32_model_checked/proof.json'
        main = reports.EXPECTED[relative]
        self.write(relative, {main: {'tactic': 'split_vc', 'children': [self.leaf(), None]},
                              'vc_support_import': self.leaf()})
        (self.output / 'run.log').write_text('Goal Coma.' + main + ': unproved\nError: 1 unproved file\nError: \'why3find prove\' failed\n')
        result = creusot.validate_model_control(self.output, 'ceil-model', SimpleNamespace(goals=self.goals), 1)
        self.assertEqual(result, {'prover_leaves': 2, 'open_goals': 1})
        self.write(relative, {main: None})
        with self.assertRaisesRegex(RuntimeError, 'designated subgoal unproved'):
            creusot.validate_model_control(self.output, 'ceil-model', SimpleNamespace(goals={relative: {main}}), 1)

    def test_paired_controls_require_exact_exit_and_only_expected_root_diagnostics(self):
        for code in (2, -9, True):
            with self.subTest(code=code), self.assertRaisesRegex(RuntimeError, 'exit code 1'):
                self.validate(code)
        original = (self.output / 'run.log').read_text()
        for log in (original + 'Error: unrelated failure\n',
                    original + 'error[E0308]: mismatched types\n',
                    original + 'Goal Coma.vc_unrelated: unproved\n',
                    original + 'Error: 1 unproved file\n',
                    original.replace("Error: 'why3find prove' failed\n", ''),
                    original.replace('Goal Coma.vc_bit_population_anchor:',
                                     'Goal Coma.vc_bit_population_anchor: unproved\nGoal Coma.vc_bit_population_anchor:')):
            (self.output / 'run.log').write_text(log)
            with self.subTest(log=log), self.assertRaisesRegex(RuntimeError, 'Unexpected logical control diagnostics'):
                self.validate()

    def test_same_prove_invocation_selects_and_consumes_both_existing_files(self):
        with tempfile.TemporaryDirectory(dir=creusot.TEMP) as directory, ExitStack() as mocks:
            temp = Path(directory)
            inventory = reports.GoalInventory(self.full_inventory, (), (), {})
            expected_paths = list(creusot.model_control_paths('count-model'))
            calls = []
            actual_run = creusot.subprocess.run
            def invoke(argv, *, cwd=None, stdout=None, **kwargs):
                if str(argv[0]) == 'git':
                    return actual_run(argv, cwd=cwd, stdout=stdout, **kwargs)
                argv = [str(value) for value in argv]
                calls.append(argv)
                start = argv.index('-j') + 2
                end = argv.index('--only=coma') if '--only=coma' in argv else argv.index('--')
                self.assertEqual(argv[start:end], expected_paths)
                if '--only=prove' in argv:
                    root = Path(cwd) / 'verif/page_pool_creusot_rlib/page_pool/proof'
                    for relative in (self.anchor, self.support):
                        goals = {name: None if relative == self.anchor else self.leaf()
                                 for name in self.full_inventory[relative]}
                        path = root / relative
                        path.parent.mkdir(parents=True, exist_ok=True)
                        path.write_text(json.dumps({'profile': [], 'proofs': {'Coma': goals}}))
                    stdout.write('Goal Coma.vc_bit_population_anchor: unproved\n'
                                 "Error: 1 unproved file\nError: 'why3find prove' failed\n")
                    return SimpleNamespace(returncode=1)
                staged = (Path(cwd) / 'src/counting.rs').read_text()
                self.assertIn('if bits <= 0 || 64 < bits { 1 }', staged)
                self.assertIn('((value as u128 + 31) / 32) as usize', staged)
                return SimpleNamespace(returncode=0)
            tool = temp / 'synthetic-tool'
            (tool / 'bin').mkdir(parents=True)
            (tool / 'bin/cargo-creusot').write_text('synthetic launcher; subprocess below is mocked\n')
            mocks.enter_context(patch.object(creusot, 'TOOL', tool))
            mocks.enter_context(patch.object(creusot, 'TEMP', temp))
            mocks.enter_context(patch.object(creusot, 'validate_source'))
            mocks.enter_context(patch.object(creusot, 'validate_binaries', return_value={'fixture': 'pinned'}))
            mocks.enter_context(patch.object(creusot.equality_bridge, 'qualify', return_value=({}, [])))
            mocks.enter_context(patch.object(creusot.equality_bridge, 'verify'))
            mocks.enter_context(patch.object(reports, 'goal_inventory', return_value=inventory))
            mocks.enter_context(patch.object(creusot.subprocess, 'run', side_effect=invoke))
            with redirect_stdout(io.StringIO()): creusot.run(False, 'count-model')
            self.assertEqual(len(calls), 2)
            self.assertIn('--only=coma', calls[0])
            self.assertIn('--only=prove', calls[1])


if __name__ == '__main__':
    unittest.main()
