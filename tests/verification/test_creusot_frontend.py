"""Frontend report admission uses the independent source inventory too."""
from pathlib import Path
import json
import tempfile
import unittest
from contextlib import ExitStack, redirect_stdout
from types import SimpleNamespace
from unittest.mock import patch
import io

import creusot_frontend as frontend
import creusot_report as reports


FUNCTIONS = ('checked_byte', 'checked_wide')


class FrontendInventories(unittest.TestCase):
    def fixture(self, directory, negative=False, clone_tag=False):
        root = directory / 'verif/page_pool_creusot_rlib'
        root.mkdir(parents=True)
        (root / 'proof').mkdir()
        goals = {}
        for name in FUNCTIONS:
            # Authored synthetic source/task inventory, never inferred from a
            # successful report. The common inventory tests exercise Why3 IO.
            expected = {'vc_' + name}
            if not (negative and name == 'checked_byte'):
                expected.add('vc_imported_contract')
            (root / 'proof' / (name + '.coma')).write_text('synthetic source fixture: ' + name)
            key = 'proof/' + name + '/proof.json'
            goals[key] = frozenset(expected)
            path = root / key
            path.parent.mkdir()
            path.write_text(json.dumps({'profile': [], 'proofs': {'Coma': {
                goal: None if negative and name == 'checked_byte' else {'prover': 'cvc5', 'time': 0.1}
                for goal in expected
            }}}))
        if clone_tag:
            key = 'impl_Clone_for_Tag/clone/proof.json'
            goals[key] = frozenset(('vc_clone_Tag',))
            path = root / key
            path.parent.mkdir(parents=True)
            path.write_text(json.dumps({'profile': [], 'proofs': {'Coma': {
                'vc_clone_Tag': {'prover': 'cvc5', 'time': 0.1}}}}))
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
                    path = root / 'proof/checked_wide/proof.json'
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
            extra.write_bytes((root / 'proof/checked_byte/proof.json').read_bytes())
            with self.assertRaisesRegex(RuntimeError, 'proof files'):
                frontend.check_reports(directory, inventory, functions=FUNCTIONS)

    def test_missing_inventory_and_changed_translation_are_rejected(self):
        for missing_inventory in (False, True):
            with self.subTest(missing_inventory=missing_inventory), tempfile.TemporaryDirectory() as temporary:
                directory = Path(temporary)
                root, inventory = self.fixture(directory)
                if missing_inventory: inventory.goals.pop('proof/checked_byte/proof.json')
                else: (root / 'proof/checked_byte.coma').write_text('changed source')
                with self.assertRaises(RuntimeError):
                    frontend.check_reports(directory, inventory, functions=FUNCTIONS)

    def test_wrong_tag_requires_exactly_one_designated_open_goal(self):
        for open_count in (0, 2):
            with self.subTest(open_count=open_count), tempfile.TemporaryDirectory() as temporary:
                directory = Path(temporary)
                root, inventory = self.fixture(directory, negative=True)
                path = root / 'proof/checked_byte/proof.json'
                report = json.loads(path.read_text())
                report['proofs']['Coma']['vc_checked_byte'] = {
                    'tactic': 'split_vc',
                    'children': [{'prover': 'cvc5', 'time': 0.1}] + [None] * open_count,
                }
                path.write_text(json.dumps(report))
                with self.assertRaisesRegex(RuntimeError, 'exactly one open goal'):
                    frontend.check_reports(directory, inventory, True, FUNCTIONS)

    def test_enum_clone_producer_is_required_and_closed_in_both_modes(self):
        for negative in (False, True):
            with self.subTest(negative=negative), tempfile.TemporaryDirectory() as temporary:
                directory = Path(temporary)
                root, inventory = self.fixture(directory, negative, clone_tag=True)
                self.assertEqual(frontend.check_reports(directory, inventory, negative, FUNCTIONS, clone_tag=True),
                                 {'files': 3, 'prover_leaves': 3 if negative else 5})
                clone = root / 'impl_Clone_for_Tag/clone/proof.json'
                original = clone.read_text()
                value = json.loads(original)
                value['proofs']['Coma']['vc_clone_Tag'] = None
                clone.write_text(json.dumps(value))
                with self.assertRaises(RuntimeError):
                    frontend.check_reports(directory, inventory, negative, FUNCTIONS, clone_tag=True)
                clone.unlink()
                with self.assertRaisesRegex(RuntimeError, 'proof files'):
                    frontend.check_reports(directory, inventory, negative, FUNCTIONS, clone_tag=True)

    def test_enum_dispatch_enumerates_and_proves_the_whole_crate_including_clone(self):
        class ProveArgumentsChecked(Exception):
            pass
        with tempfile.TemporaryDirectory(dir=frontend.creusot.TEMP) as directory, ExitStack() as mocks:
            temp = Path(directory)
            cache = temp / 'cache'
            (cache / 'cargo-home').mkdir(parents=True)
            mocks.enter_context(patch.object(frontend, 'CACHE', cache))
            mocks.enter_context(patch.object(frontend.creusot, 'TEMP', temp))
            mocks.enter_context(patch.object(frontend.creusot, 'validate_source'))
            mocks.enter_context(patch.object(frontend.creusot, 'validate_binaries',
                                           return_value={'fixture': 'synthetic immutable verifier identity'}))
            mocks.enter_context(patch.object(frontend.creusot, 'git', return_value='fixture-source'))
            def enumerate_goals(root, expected, *args, **kwargs):
                self.assertEqual(root, kwargs['translation_root'])
                self.assertEqual(root.name, 'page_pool_creusot_rlib')
                self.assertEqual(expected['impl_Clone_for_Tag/clone/proof.json'], 'vc_clone_Tag')
                self.assertEqual(len(expected), len(frontend.FUNCTIONS) + 1)
                self.assertTrue(all(name.startswith(('proof/', 'impl_Clone_for_Tag/')) for name in expected))
                return SimpleNamespace()
            inventory = mocks.enter_context(patch.object(reports, 'goal_inventory', side_effect=enumerate_goals))
            def invoke(argv, **kwargs):
                if '--only=prove' in argv:
                    self.assertEqual(argv[2:argv.index('--')], ['--only=prove', '-j', '4'])
                    raise ProveArgumentsChecked
                return SimpleNamespace(returncode=0)
            mocks.enter_context(patch.object(frontend.subprocess, 'run', side_effect=invoke))
            with redirect_stdout(io.StringIO()), self.assertRaises(ProveArgumentsChecked): frontend.run()
            inventory.assert_called_once()


if __name__ == '__main__':
    unittest.main()
