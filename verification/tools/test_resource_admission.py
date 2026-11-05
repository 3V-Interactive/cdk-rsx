"""Negative resource proof gates must reject omitted imports and unrelated failures."""
import json
from pathlib import Path
import tempfile
import unittest

import creusot_report as reports
import resource_admission as resource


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


class ResourceCompileControls(unittest.TestCase):
    def test_unrelated_borrow_or_erasure_failure_rejected(self):
        with tempfile.TemporaryDirectory() as root:
            source = Path(root) / 'src/resource_admission.rs'
            source.parent.mkdir()
            source.write_text(resource.EXTRA['overlap'][1])
            with self.assertRaises(RuntimeError):
                resource.compilation_rejection('overlap',
                    'error[E0502]: cannot borrow `other` as mutable\n'
                    'error: could not compile `x` due to 1 previous error', 1, source)
            with self.assertRaises(RuntimeError):
                resource.compilation_rejection('erasure',
                    'error: wrong erasure target\nerror: could not compile `x` due to 1 previous error', 1, source)

    def test_warning_locations_do_not_mask_designated_rejection(self):
        with tempfile.TemporaryDirectory() as root:
            source = Path(root) / 'src/resource_admission.rs'
            source.parent.mkdir()
            source.write_text(resource.EXTRA['overlap'][1])
            anchor = '    let unique = unsafe { Perm::as_mut(pointer, ghost!(&mut *permission.inner)) };'
            line = source.read_text().splitlines().index(anchor) + 1
            log = ('warning: unrelated source warning\n --> src/other.rs:1:1\n'
                   'error[E0502]: cannot borrow `permission` as mutable because it is also borrowed as immutable\n'
                   f' --> src/resource_admission.rs:{line}:62\n{anchor}\n'
                   'error: could not compile `x` due to 1 previous error; 1 warning emitted')
            resource.compilation_rejection('overlap', log, 1, source)

    def test_borrow_kind_with_wrong_source_location_rejected(self):
        with tempfile.TemporaryDirectory() as root:
            source = Path(root) / 'src/resource_admission.rs'
            source.parent.mkdir()
            source.write_text(resource.EXTRA['duplicate'][1])
            log = ('error[E0499]: cannot borrow `permission` as mutable more than once at a time\n'
                   ' --> src/other.rs:4:1\n'
                   'let second = ghost!(&mut *permission.inner);\n'
                   'error: could not compile `x` due to 1 previous error')
            with self.assertRaisesRegex(RuntimeError, 'outside its intended loan'):
                resource.compilation_rejection('duplicate', log, 1, source)


if __name__ == '__main__':
    unittest.main()
