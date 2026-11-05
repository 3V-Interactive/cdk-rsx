"""Array diagnostics require correct, independent true and false properties."""
import json
import unittest

import cbmc_array_probe as probe


def report(status='SUCCESS', name='NARROW_ROW_WRITE', extra=None):
    checks = [{'property': 'apply.assertion.1', 'description': name, 'status': status},
              {'property': 'apply.pointer_dereference.1', 'description': 'pointer safe', 'status': 'SUCCESS'}]
    if extra:
        checks.append(extra)
    failed = any(check['status'] == 'FAILURE' for check in checks)
    return json.dumps([{'result': checks}, {'cProverStatus': 'failure' if failed else 'success'}])


class ArrayDiagnosticAdmission(unittest.TestCase):
    def test_true_and_false_properties_remain_distinct(self):
        correct = probe.properties(report(), 0, 'NARROW_ROW_WRITE')
        false = probe.properties(report('FAILURE', 'NARROW_ROW_RETAINED_OLD'), 10,
                                 'NARROW_ROW_RETAINED_OLD')
        self.assertEqual(probe.classification(correct, false), 'correct')
        for pair in ((false, correct), (correct, correct), (false, false)):
            with self.subTest(pair=pair), self.assertRaisesRegex(RuntimeError, 'true/false properties'):
                probe.classification(*pair)

    def test_reject_unrelated_safety_failure(self):
        wrong = {'property': 'apply.bounds.1', 'description': 'bounds', 'status': 'FAILURE'}
        with self.assertRaisesRegex(RuntimeError, 'Unrelated'):
            probe.properties(report('FAILURE', extra=wrong), 10, 'NARROW_ROW_WRITE')

    def test_reject_missing_duplicate_unreachable_and_unfinished_property(self):
        for status in ('NOT_REACHABLE', 'UNKNOWN'):
            with self.subTest(status=status), self.assertRaises(RuntimeError):
                probe.properties(report(status), 0, 'NARROW_ROW_WRITE')
        with self.assertRaisesRegex(RuntimeError, 'designated'):
            probe.properties(report(name='unrelated'), 0, 'NARROW_ROW_WRITE')
        duplicate = {'property': 'apply.assertion.1', 'description': 'NARROW_ROW_WRITE', 'status': 'SUCCESS'}
        with self.assertRaisesRegex(RuntimeError, 'Duplicate'):
            probe.properties(report(extra=duplicate), 0, 'NARROW_ROW_WRITE')

    def test_reject_wrong_exit_and_backend_errors(self):
        with self.assertRaisesRegex(RuntimeError, 'Unrelated'):
            probe.properties(report(), 10, 'NARROW_ROW_WRITE')
        raw = json.loads(report())
        raw.insert(0, {'messageType': 'ERROR', 'messageText': 'compiler error'})
        with self.assertRaisesRegex(RuntimeError, 'compiler/backend'):
            probe.properties(json.dumps(raw), 0, 'NARROW_ROW_WRITE')

    def test_normal_safety_checks_enabled(self):
        self.assertIn('--bounds-check', probe.SAFETY)
        self.assertIn('--pointer-check', probe.SAFETY)
        self.assertIn('--unwinding-assertions', probe.SAFETY)
        self.assertFalse(any(arg.startswith('--no-') for arg in probe.SAFETY))


if __name__ == '__main__':
    unittest.main()
