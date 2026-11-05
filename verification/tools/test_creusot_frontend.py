"""Frontend report admission uses the independent source inventory too."""
from pathlib import Path
import json
import tempfile
import unittest

import creusot_frontend as frontend
import creusot_report as reports


FUNCTIONS = ('checked_byte', 'checked_wide')


class FrontendInventories(unittest.TestCase):
    def fixture(self, directory, negative=False):
        root = directory / 'verif/page_pool_creusot_rlib/proof'
        root.mkdir(parents=True)
        goals = {}
        for name in FUNCTIONS:
            # Authored synthetic source/task inventory, never inferred from a
            # successful report. The common inventory tests exercise Why3 IO.
            expected = {'vc_' + name}
            if not (negative and name == 'checked_byte'):
                expected.add('vc_imported_contract')
            (root / (name + '.coma')).write_text('synthetic source fixture: ' + name)
            key = name + '/proof.json'
            goals[key] = frozenset(expected)
            path = root / key
            path.parent.mkdir()
            path.write_text(json.dumps({'profile': [], 'proofs': {'Coma': {
                goal: None if negative and name == 'checked_byte' else {'prover': 'cvc5', 'time': 0.1}
                for goal in expected
            }}}))
        inventory = reports.GoalInventory(goals, (root,), (), reports.input_hashes((root,), ()))
        return root, inventory

    def test_complete_frontend_report_and_wrong_tag_control(self):
        for negative in (False, True):
            with self.subTest(negative=negative), tempfile.TemporaryDirectory() as temporary:
                directory = Path(temporary)
                _, inventory = self.fixture(directory, negative)
                self.assertEqual(frontend.check_reports(directory, inventory, negative, FUNCTIONS),
                                 {'files': 2, 'prover_leaves': 2 if negative else 4})

    def test_deleted_or_replaced_imported_goal_rejected_in_both_modes(self):
        for negative in (False, True):
            for replace in (False, True):
                with self.subTest(negative=negative, replace=replace), tempfile.TemporaryDirectory() as temporary:
                    directory = Path(temporary)
                    root, inventory = self.fixture(directory, negative)
                    path = root / 'checked_wide/proof.json'
                    report = json.loads(path.read_text())
                    node = report['proofs']['Coma'].pop('vc_imported_contract')
                    if replace: report['proofs']['Coma']['vc_unrelated_success'] = node
                    path.write_text(json.dumps(report))
                    with self.assertRaisesRegex(RuntimeError, 'verification goals'):
                        frontend.check_reports(directory, inventory, negative, FUNCTIONS)

    def test_duplicate_basename_in_another_directory_cannot_hide_extra_report(self):
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary)
            root, inventory = self.fixture(directory)
            extra = root / 'unexpected/checked_byte/proof.json'
            extra.parent.mkdir(parents=True)
            extra.write_bytes((root / 'checked_byte/proof.json').read_bytes())
            with self.assertRaisesRegex(RuntimeError, 'proof files'):
                frontend.check_reports(directory, inventory, functions=FUNCTIONS)

    def test_missing_inventory_and_changed_translation_are_rejected(self):
        for missing_inventory in (False, True):
            with self.subTest(missing_inventory=missing_inventory), tempfile.TemporaryDirectory() as temporary:
                directory = Path(temporary)
                root, inventory = self.fixture(directory)
                if missing_inventory: inventory.goals.pop('checked_byte/proof.json')
                else: (root / 'checked_byte.coma').write_text('changed source')
                with self.assertRaises(RuntimeError):
                    frontend.check_reports(directory, inventory, functions=FUNCTIONS)

    def test_wrong_tag_requires_exactly_one_designated_open_goal(self):
        for open_count in (0, 2):
            with self.subTest(open_count=open_count), tempfile.TemporaryDirectory() as temporary:
                directory = Path(temporary)
                root, inventory = self.fixture(directory, negative=True)
                path = root / 'checked_byte/proof.json'
                report = json.loads(path.read_text())
                report['proofs']['Coma']['vc_checked_byte'] = {
                    'tactic': 'split_vc',
                    'children': [{'prover': 'cvc5', 'time': 0.1}] + [None] * open_count,
                }
                path.write_text(json.dumps(report))
                with self.assertRaisesRegex(RuntimeError, 'exactly one open goal'):
                    frontend.check_reports(directory, inventory, True, FUNCTIONS)


if __name__ == '__main__':
    unittest.main()
