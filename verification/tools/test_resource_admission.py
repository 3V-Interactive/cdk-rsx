"""Negative resource proof gates must reject omitted imports and unrelated failures."""
import json
from pathlib import Path
import tempfile
import unittest

import creusot_report as reports


class ResourceNegativeReports(unittest.TestCase):
    expected = {'producer/proof.json': 'vc_producer', 'witness/proof.json': 'vc_witness'}

    def fixture(self, root):
        inventory = {name: {goal, 'vc_import'} for name, goal in self.expected.items()}
        for name, goal in self.expected.items():
            path = Path(root) / name
            path.parent.mkdir(parents=True, exist_ok=True)
            node = {'prover': 'z3', 'time': 0.01}
            main = {'tactic': 'split_vc', 'children': [node, None]} if name.startswith('witness') else node
            path.write_text(json.dumps({'profile': [], 'proofs': {'Coma': {goal: main, 'vc_import': node}}}))
        return inventory

    def change(self, root, name, update):
        path = Path(root) / name
        value = json.loads(path.read_text())
        update(value['proofs']['Coma'])
        path.write_text(json.dumps(value))

    def validate(self, root, inventory):
        return reports.validate_negative_directory(root, inventory, self.expected, 'witness/proof.json')

    def test_complete_scope_and_designated_open_only(self):
        with tempfile.TemporaryDirectory() as root:
            inventory = self.fixture(root)
            self.assertEqual(self.validate(root, inventory)['open_goals'], 1)
            self.change(root, 'witness/proof.json', lambda goals: goals.pop('vc_import'))
            with self.assertRaisesRegex(RuntimeError, 'Missing or unexpected negative verification goals'):
                self.validate(root, inventory)

    def test_imported_or_other_report_failure_is_not_the_control(self):
        for file, goal in [('witness/proof.json', 'vc_import'), ('producer/proof.json', 'vc_producer')]:
            with self.subTest(file=file), tempfile.TemporaryDirectory() as root:
                inventory = self.fixture(root)
                self.change(root, file, lambda goals: goals.update({goal: None}))
                with self.assertRaises(RuntimeError):
                    self.validate(root, inventory)

    def test_missing_file_and_extra_goal_fail_closed(self):
        with tempfile.TemporaryDirectory() as root:
            inventory = self.fixture(root)
            self.change(root, 'producer/proof.json', lambda goals: goals.update(vc_extra={'prover': 'z3', 'time': 0.01}))
            with self.assertRaises(RuntimeError):
                self.validate(root, inventory)
            self.fixture(root)
            (Path(root) / 'producer/proof.json').unlink()
            with self.assertRaisesRegex(RuntimeError, 'Missing or unexpected negative proof files'):
                self.validate(root, inventory)

    def test_changed_inventory_is_rechecked_before_report_consumption(self):
        with tempfile.TemporaryDirectory() as root:
            inventory = self.fixture(root)
            changed = reports.GoalInventory(inventory, (), (), {'missing': 'hash'})
            with self.assertRaisesRegex(RuntimeError, 'Translation, imports or Why3 changed'):
                self.validate(root, changed)


if __name__ == '__main__':
    unittest.main()
