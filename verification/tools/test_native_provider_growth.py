"""Exact native growth scope and complete fail-closed report admission."""
from pathlib import Path
import json
import tempfile
import unittest

import creusot_report
import native_provider_growth as growth


def diagnostics(control):
    return (1, "Goal Coma.vc_sufficient_capacity_witness: failed\nError: 1 unproved file\nError: 'why3find prove' failed\n") if control else (0, '')


class NativeProviderGrowth(unittest.TestCase):
    def test_actual_body_and_reviewed_source(self):
        growth.audit_source(growth.PROOF.read_text())

    def test_modified_algorithm_rejected(self):
        source = growth.PROOF.read_text()
        altered = source.replace('pages.checked_mul(page_pool::PAGE_BYTES)',
                                 'pages.checked_mul(page_pool::PAGE_BYTES - 1)')
        with self.assertRaises(RuntimeError):
            growth.audit_source(altered)

    def test_added_assumptions_rejected(self):
        source = growth.PROOF.read_text()
        for extra in ('\n#[trusted]\nfn skipped() {}\n',
                      '\nfn forged() { assume(false); }\n',
                      '\nextern_spec! { fn f(); }\n'):
            with self.subTest(extra=extra), self.assertRaises(RuntimeError):
                growth.audit_source(source + extra)

    def test_original_target_cannot_be_used_as_algorithm(self):
        source = growth.PROOF.read_text()
        for call in ('b.grow_to(1)', 'b.pages()', 'b.control_ptr()', 'b.zero(0..1)'):
            with self.subTest(call=call), self.assertRaises(RuntimeError):
                growth.audit_source(source + '\nfn f(b: &mut VecBacking) { ' + call + '; }')

    def fixture(self, root, negative=False):
        goals = {}
        for relative, main in growth.EXPECTED.items():
            goals[relative] = frozenset((main, 'vc_imported'))
            node = {'prover': 'cvc5', 'time': 0.1}
            if negative and relative == 'sufficient_capacity_witness/proof.json':
                node = {'tactic': 'split_vc', 'children': [node, None]}
            report = {'profile': [], 'proofs': {'Coma': {main: node,
                       'vc_imported': {'prover': 'z3', 'time': 0.2}}}}
            path = root / relative
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(json.dumps(report))
        return creusot_report.GoalInventory(goals, (), (), {})

    def test_complete_positive_and_exact_negative(self):
        for control in (None, 'semantic'):
            with self.subTest(control=control), tempfile.TemporaryDirectory() as directory:
                root = Path(directory)
                inventory = self.fixture(root, bool(control))
                result = growth.validate_reports(root, inventory, control, *diagnostics(control))
                self.assertEqual(result['files'], len(growth.EXPECTED))
                self.assertEqual(result['goal_count'], len(growth.EXPECTED) * 2)
                if control:
                    self.assertEqual(result['open_goals'], 1)

    def test_missing_imported_goal_rejected(self):
        for control in (None, 'semantic'):
            with self.subTest(control=control), tempfile.TemporaryDirectory() as directory:
                root = Path(directory)
                inventory = self.fixture(root, bool(control))
                path = root / 'impl_VecBacking/grow_to_proof/proof.json'
                report = json.loads(path.read_text())
                del report['proofs']['Coma']['vc_imported']
                path.write_text(json.dumps(report))
                with self.assertRaises(RuntimeError):
                    growth.validate_reports(root, inventory, control, *diagnostics(control))

    def test_changed_inventory_refused(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            inventory = self.fixture(root)
            altered = creusot_report.GoalInventory(inventory.goals, (), (), {'changed': 'input'})
            with self.assertRaises(RuntimeError):
                growth.validate_reports(root, altered, None, *diagnostics(None))

    def test_unrelated_open_negative_refused(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            inventory = self.fixture(root, True)
            path = root / 'empty_no_growth_witness/proof.json'
            report = json.loads(path.read_text())
            report['proofs']['Coma']['vc_empty_no_growth_witness'] = None
            path.write_text(json.dumps(report))
            with self.assertRaises(RuntimeError):
                growth.validate_reports(root, inventory, 'semantic', *diagnostics('semantic'))

    def test_open_imported_negative_refused(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            inventory = self.fixture(root, True)
            path = root / 'sufficient_capacity_witness/proof.json'
            report = json.loads(path.read_text())
            report['proofs']['Coma']['vc_imported'] = None
            path.write_text(json.dumps(report))
            with self.assertRaises(RuntimeError):
                growth.validate_reports(root, inventory, 'semantic', *diagnostics('semantic'))

    def test_extra_goal_inventory_file_refused(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            inventory = self.fixture(root, True)
            inventory.goals['extra/proof.json'] = frozenset(('vc_extra',))
            with self.assertRaises(RuntimeError):
                growth.validate_reports(root, inventory, 'semantic', *diagnostics('semantic'))

    def test_extra_report_or_missing_report_refused(self):
        for missing in (True, False):
            with self.subTest(missing=missing), tempfile.TemporaryDirectory() as directory:
                root = Path(directory)
                inventory = self.fixture(root, True)
                path = root / 'empty_no_growth_witness/proof.json'
                if missing:
                    path.unlink()
                else:
                    extra = root / 'extra/proof.json'
                    extra.parent.mkdir()
                    extra.write_text(path.read_text())
                with self.assertRaises(RuntimeError):
                    growth.validate_reports(root, inventory, 'semantic', *diagnostics('semantic'))

    def test_report_symlink_refused(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            inventory = self.fixture(root, True)
            path = root / 'empty_no_growth_witness/proof.json'
            target = root / 'saved.json'
            path.rename(target)
            path.symlink_to(target)
            with self.assertRaises(RuntimeError):
                growth.validate_reports(root, inventory, 'semantic', *diagnostics('semantic'))


if __name__ == '__main__':
    unittest.main()
