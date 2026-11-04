"""Regression checks for refusing incomplete deductive proof results."""
from pathlib import Path
import json
import tempfile
import unittest

import creusot_report as checker


def leaf():
    return {'prover': 'cvc5', 'time': 0.1}


def report(main='vc_example'):
    return {'profile': [], 'proofs': {'Coma': {main: {
        'tactic': 'split_vc', 'children': [leaf(), leaf()],
    }, 'vc_callee_precondition': leaf()}}}


class Reports(unittest.TestCase):
    def reject(self, value):
        with self.assertRaises(RuntimeError):
            checker.validate_report(value, 'vc_example')

    def test_complete_report(self):
        self.assertEqual(checker.validate_report(report(), 'vc_example'),
                         {'goal_count': 2, 'prover_leaves': 3})

    def test_main_goal_missing(self):
        self.reject(report('vc_wrong_function'))

    def test_null_main_goal(self):
        value = report()
        value['proofs']['Coma']['vc_example'] = None
        self.reject(value)

    def test_null_imported_goal(self):
        value = report()
        value['proofs']['Coma']['vc_callee_precondition'] = None
        self.reject(value)

    def test_nested_open_goal(self):
        value = report()
        value['proofs']['Coma']['vc_example']['children'][1] = None
        self.reject(value)

    def test_empty_decomposition(self):
        value = report()
        value['proofs']['Coma']['vc_example']['children'] = []
        self.reject(value)

    def test_unknown_tactic(self):
        value = report()
        value['proofs']['Coma']['vc_example']['tactic'] = 'admit'
        self.reject(value)

    def test_unexpected_outcome(self):
        value = report()
        value['proofs']['Coma']['vc_example'] = {'status': 'valid'}
        self.reject(value)

    def test_unknown_prover(self):
        value = report()
        value['proofs']['Coma']['vc_callee_precondition']['prover'] = 'unknown'
        self.reject(value)

    def test_bad_times(self):
        for elapsed in (-1, True, '0.1', float('inf'), float('nan')):
            with self.subTest(elapsed=elapsed):
                value = report()
                value['proofs']['Coma']['vc_callee_precondition']['time'] = elapsed
                self.reject(value)

    def test_malformed_schema(self):
        for change in ('top', 'module', 'profile', 'node'):
            with self.subTest(change=change):
                value = report()
                if change == 'top':
                    value['success'] = True
                elif change == 'module':
                    value['proofs']['Other'] = {}
                elif change == 'profile':
                    value['profile'] = {'trusted': True}
                else:
                    value['proofs']['Coma']['vc_callee_precondition']['trusted'] = True
                self.reject(value)

    def test_duplicate_keys(self):
        with self.assertRaises(RuntimeError):
            checker.parse_report('{"profile":[],"profile":[]}')

    def test_nonfinite_and_truncated_json(self):
        for raw in ('{"x":NaN}', '{"x":Infinity}', '{"x":', '{}{}'):
            with self.subTest(raw=raw), self.assertRaises(RuntimeError):
                checker.parse_report(raw)

    def test_depth_limit(self):
        value = leaf()
        for _ in range(66):
            value = {'tactic': 'split_vc', 'children': [value]}
        with self.assertRaises(RuntimeError):
            checker.proved_leaves(value)

    def negative(self):
        value = report()
        del value['proofs']['Coma']['vc_callee_precondition']
        value['proofs']['Coma']['vc_example']['children'].append(None)
        return value

    def test_expected_negative(self):
        self.assertEqual(checker.validate_expected_rejection(self.negative(), 'vc_example'),
                         {'prover_leaves': 2, 'open_goals': 1})

    def test_negative_rejects_bad_schema_and_prover(self):
        for change in ('schema', 'prover'):
            with self.subTest(change=change), self.assertRaises(RuntimeError):
                value = self.negative()
                if change == 'schema':
                    value['profile'] = {}
                else:
                    value['proofs']['Coma']['vc_example']['children'][0]['prover'] = 'unknown'
                checker.validate_expected_rejection(value, 'vc_example')

    def test_negative_rejects_wrong_goals(self):
        with self.assertRaises(RuntimeError):
            checker.validate_expected_rejection(self.negative(), 'vc_unrelated')
        value = self.negative()
        value['proofs']['Coma']['vc_unrelated'] = None
        with self.assertRaises(RuntimeError):
            checker.validate_expected_rejection(value, 'vc_example')

    def test_negative_rejects_wrong_open_count(self):
        for open_count in (0, 2):
            with self.subTest(open_count=open_count), self.assertRaises(RuntimeError):
                value = self.negative()
                value['proofs']['Coma']['vc_example']['children'] = [leaf()] + [None] * open_count
                checker.validate_expected_rejection(value, 'vc_example')

    def test_negative_rejects_no_proved_goals(self):
        value = self.negative()
        value['proofs']['Coma']['vc_example'] = None
        with self.assertRaises(RuntimeError):
            checker.validate_expected_rejection(value, 'vc_example')

    def create_directory(self, path):
        for filename, main in checker.EXPECTED.items():
            target = path / filename
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(json.dumps(report(main)))

    def test_exact_complete_scope(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            self.create_directory(root)
            self.assertEqual(checker.validate_directory(root),
                             {'files': len(checker.EXPECTED), 'goal_count': 2 * len(checker.EXPECTED),
                              'prover_leaves': 3 * len(checker.EXPECTED)})

    def test_missing_and_unexpected_files(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            self.create_directory(root)
            first = root / next(iter(checker.EXPECTED))
            saved = first.read_text()
            first.unlink()
            with self.assertRaises(RuntimeError):
                checker.validate_directory(root)
            first.write_text(saved)
            extra = root / 'unreviewed/proof.json'
            extra.parent.mkdir()
            extra.write_text(saved)
            with self.assertRaises(RuntimeError):
                checker.validate_directory(root)

    def test_missing_directory(self):
        with tempfile.TemporaryDirectory() as directory:
            with self.assertRaises(RuntimeError):
                checker.validate_directory(Path(directory) / 'absent')

    def test_symlink_report(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            self.create_directory(root)
            first = root / next(iter(checker.EXPECTED))
            target = root / 'saved.json'
            first.rename(target)
            first.symlink_to(target)
            with self.assertRaises(RuntimeError):
                checker.validate_directory(root)


if __name__ == '__main__':
    unittest.main()
