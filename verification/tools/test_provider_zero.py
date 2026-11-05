"""Native zero proof scope, TCB and fail-closed report controls."""
from pathlib import Path
import json
import tempfile
import unittest
from unittest.mock import patch

import creusot_report
import provider_zero


def diagnostics(control):
    return (1, "Goal Coma.vc_dirty_reuse_zero_witness: failed\nError: 1 unproved file\nError: 'why3find prove' failed\n") if control else (0, '')


class NativeZero(unittest.TestCase):
    def test_reviewed_source(self):
        provider_zero.audit_source(provider_zero.PROOF.read_text())

    def test_added_assumption_or_modified_fill_contract(self):
        source = provider_zero.PROOF.read_text()
        for altered in (source + '\n#[trusted]\nfn skipped() {}\n',
                        source.replace('self.0[bytes].fill(0);', 'self.0[bytes].fill(1);'),
                        source + '\nfn forged() { assume(false); }\n'):
            with self.subTest(altered=altered[-100:]), self.assertRaises(RuntimeError):
                provider_zero.audit_source(altered)

    def test_modified_shared_fill_contract_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            fill = Path(directory) / 'copy_fill.rs'
            fill.write_text(provider_zero.FILL.read_text().replace('== value)', '!= value)'))
            with patch.object(provider_zero, 'FILL', fill), self.assertRaises(RuntimeError):
                provider_zero.audit_source(provider_zero.PROOF.read_text())

    def test_extra_shared_fill_assumptions_or_code_rejected(self):
        source = provider_zero.FILL.read_text()
        for extra in ('\n#[trusted]\nfn skipped() {}\n',
                      '\nfn forged() { assume(false); }\n',
                      '\nextern_spec! { fn skipped(); }\n'):
            with self.subTest(extra=extra), tempfile.TemporaryDirectory() as directory:
                fill = Path(directory) / 'copy_fill.rs'
                fill.write_text(source + extra)
                with patch.object(provider_zero, 'FILL', fill), self.assertRaises(RuntimeError):
                    provider_zero.audit_source(provider_zero.PROOF.read_text())

    def test_unchecked_zero_target_call(self):
        with self.assertRaises(RuntimeError):
            provider_zero.audit_source(provider_zero.PROOF.read_text() + '\nfn f(b: &mut VecBacking) { b.zero(0..1); }')

    def fixture(self, root, negative=False):
        goals = {}
        for name, main in provider_zero.EXPECTED.items():
            goals[name] = frozenset((main, 'vc_imported'))
            node = {'prover': 'cvc5', 'time': 0.1}
            if negative and name == 'dirty_reuse_zero_witness/proof.json':
                node = {'tactic': 'split_vc', 'children': [node, None]}
            report = {'profile': [], 'proofs': {'Coma': {main: node,
                       'vc_imported': {'prover': 'z3', 'time': 0.2}}}}
            path = root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(json.dumps(report))
        return creusot_report.GoalInventory(goals, (), (), {})

    def test_complete_positive_and_exact_negative(self):
        for control in (None, 'semantic'):
            with self.subTest(control=control), tempfile.TemporaryDirectory() as directory:
                root = Path(directory)
                inventory = self.fixture(root, bool(control))
                result = provider_zero.validate_reports(root, inventory, control, *diagnostics(control))
                self.assertEqual(result['files'], 3)
                self.assertEqual(result['goal_count'], 6)
                if control:
                    self.assertEqual(result['open_goals'], 1)

    def test_missing_imported_goal_rejected_in_both_modes(self):
        for control in (None, 'semantic'):
            with self.subTest(control=control), tempfile.TemporaryDirectory() as directory:
                root = Path(directory)
                inventory = self.fixture(root, bool(control))
                path = root / 'impl_VecBacking/zero_proof/proof.json'
                report = json.loads(path.read_text())
                del report['proofs']['Coma']['vc_imported']
                path.write_text(json.dumps(report))
                with self.assertRaises(RuntimeError):
                    provider_zero.validate_reports(root, inventory, control, *diagnostics(control))

    def test_changed_inventory_refused(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            inventory = self.fixture(root)
            altered = creusot_report.GoalInventory(inventory.goals, (), (), {'changed': 'input'})
            with self.assertRaises(RuntimeError):
                provider_zero.validate_reports(root, altered, None, *diagnostics(None))

    def test_unrelated_open_negative_refused(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            inventory = self.fixture(root, True)
            path = root / 'empty_zero_witness/proof.json'
            report = json.loads(path.read_text())
            report['proofs']['Coma']['vc_empty_zero_witness'] = None
            path.write_text(json.dumps(report))
            with self.assertRaises(RuntimeError):
                provider_zero.validate_reports(root, inventory, 'semantic', *diagnostics('semantic'))


if __name__ == '__main__':
    unittest.main()
