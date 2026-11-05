"""Regression controls for native resource source linkage and complete reports."""
import json
from pathlib import Path
import tempfile
import unittest

import provider_resource as proof


def diagnostics(control):
    return (1, "Goal Coma.vc_one_page_witness: failed\nError: 1 unproved file\nError: 'why3find prove' failed\n") if control else (0, '')


class ProviderReports(unittest.TestCase):
    def fixture(self, directory):
        inventory = {relative: {main, 'vc_required_import'}
                     for relative, main in proof.EXPECTED.items()}
        for relative, goals in inventory.items():
            path = Path(directory) / relative
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(json.dumps({'profile': [], 'proofs': {'Coma': {
                name: {'prover': 'z3', 'time': 0.01} for name in goals
            }}}))
        return inventory

    def change(self, directory, relative, operation):
        path = Path(directory) / relative
        value = json.loads(path.read_text())
        operation(value['proofs']['Coma'])
        path.write_text(json.dumps(value))

    def test_complete_inventory_and_imported_goal_omission(self):
        with tempfile.TemporaryDirectory() as directory:
            inventory = self.fixture(directory)
            self.assertEqual(proof.validate_reports(Path(directory), inventory, None, *diagnostics(None))['goal_count'], len(proof.EXPECTED) * 2)
            self.change(directory, 'admit/proof.json', lambda goals: goals.pop('vc_required_import'))
            with self.assertRaisesRegex(RuntimeError, 'Missing or unexpected verification goals'):
                proof.validate_reports(Path(directory), inventory, None, *diagnostics(None))

    def test_missing_file_and_unexpected_goal(self):
        with tempfile.TemporaryDirectory() as directory:
            inventory = self.fixture(directory)
            self.change(directory, 'admit/proof.json', lambda goals: goals.update(vc_unexpected={'prover': 'z3', 'time': 0.01}))
            with self.assertRaises(RuntimeError):
                proof.validate_reports(Path(directory), inventory, None, *diagnostics(None))
            inventory = self.fixture(directory)
            (Path(directory) / 'empty_witness/proof.json').unlink()
            with self.assertRaisesRegex(RuntimeError, 'Missing or unexpected proof files'):
                proof.validate_reports(Path(directory), inventory, None, *diagnostics(None))

    def test_semantic_control_only_its_designated_single_open_leaf(self):
        with tempfile.TemporaryDirectory() as directory:
            inventory = self.fixture(directory)
            relative = 'one_page_witness/proof.json'
            def opened(goals):
                goals['vc_one_page_witness'] = {'tactic': 'split_vc', 'children': [
                    {'prover': 'z3', 'time': 0.01}, None]}
            self.change(directory, relative, opened)
            self.assertEqual(proof.validate_reports(Path(directory), inventory, 'semantic', *diagnostics('semantic'))['open_goals'], 1)
            with self.assertRaises(RuntimeError):
                proof.validate_reports(Path(directory), inventory, None, *diagnostics(None))
            self.change(directory, 'admit/proof.json', lambda goals: goals.update(vc_admit=None))
            with self.assertRaises(RuntimeError):
                proof.validate_reports(Path(directory), inventory, 'semantic', *diagnostics('semantic'))

    def test_inventory_mutation_is_checked_before_each_report_mode(self):
        with tempfile.TemporaryDirectory() as directory:
            goals = self.fixture(directory)
            changed = proof.creusot_report.GoalInventory(goals, (), (), {'changed': 'hash'})
            for control in (None, 'semantic'):
                with self.assertRaisesRegex(RuntimeError, 'Translation, imports or Why3 changed'):
                    proof.validate_reports(Path(directory), changed, control, *diagnostics(control))


class ProviderSource(unittest.TestCase):
    def test_native_stage_preserves_real_body(self):
        memory = proof.MEMORY.read_text()
        staged = proof.native_source(memory)
        self.assertIn('self.0.len() / page_pool::PAGE_BYTES', staged)
        with self.assertRaises(RuntimeError):
            proof.native_source(memory + "\nstruct VecBacking<'a>(&'a mut Vec<u8>);\n")
        with self.assertRaises(RuntimeError):
            proof.native_source(memory.replace("unsafe impl page_pool::Backing for VecBacking<'_>", 'unsafe impl Other'))

    def test_truncated_item_and_trusted_proof_rejected(self):
        with self.assertRaises(RuntimeError):
            proof.complete_item('fn selected() {', 'fn selected()')
        with self.assertRaises(RuntimeError):
            proof.audit_proof('#[trusted]\nfn invented() {}')
        with self.assertRaises(RuntimeError):
            proof.audit_proof('#[creusot_std::prelude::trusted]\nfn invented() {}')
        header = "#[erasure(<VecBacking<'_> as page_pool::Backing>::pages)]\n"
        with self.assertRaisesRegex(RuntimeError, 'Original trusted target'):
            proof.audit_proof(header + 'fn invented() { backing.pages(); }')
        with self.assertRaisesRegex(RuntimeError, 'Original trusted target'):
            proof.audit_proof(header + 'fn invented() { let callee = Backing::pages; }')

    def test_unrelated_compiler_failure_does_not_satisfy_erasure_control(self):
        with self.assertRaises(RuntimeError):
            proof.validate_compile_control('error: erasure marker mentioned\nerror: could not compile `x` due to 1 previous error', 1, 'erasure')
        with self.assertRaises(RuntimeError):
            proof.validate_compile_control('error[E0499]: another borrow\nerror: could not compile `x` due to 1 previous error', 1, 'alias')


if __name__ == '__main__':
    unittest.main()
