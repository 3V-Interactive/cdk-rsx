"""Pure admission tests for the one-page actual-source ownership seed."""
import copy
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import buddy_owned as subject
import kani
import run_receipt
from test_kani import report


class OwnedBuddy(unittest.TestCase):
    def test_complete_product_prefix_and_original_fixture_selection(self):
        original = (kani.PLATFORM / 'transient.rs').read_bytes()
        for mode in ('positive', 'negative', 'retirement'):
            with self.subTest(mode=mode), tempfile.TemporaryDirectory() as temporary:
                output = Path(temporary)
                staged = subject.stage(output, mode)
                source = (output / 'transient.rs').read_bytes()
                self.assertEqual(source[:len(original)], original)
                self.assertEqual(source[len(original):].count(b'pub mod proofs'), 1)
                selected = 'buddy_owned_negative.rs' if mode == 'negative' else 'buddy_owned.rs'
                self.assertIn(str(subject.PROOFS / selected).encode(), source[len(original):])
                self.assertEqual(staged, {name: kani.sha(output / name) for name in staged})

    def test_all_semantic_assertions_and_covers_are_mandatory(self):
        with patch.dict(kani.EXPECTED_HARNESSES, subject.EXPECTED), \
             patch.dict(kani.NEGATIVE_CONTROLS, {'buddy-owned-negative': subject.NEGATIVE}):
            for suite in subject.EXPECTED:
                value = report(suite)
                code = int(suite.endswith('negative'))
                kani.validate_report(value, suite, code)
                for check in value['verification_results']['results'][0]['checks']:
                    changed = copy.deepcopy(value)
                    checks = changed['verification_results']['results'][0]['checks']
                    checks.remove(check)
                    with self.subTest(suite=suite, check=check), self.assertRaises(RuntimeError):
                        kani.validate_report(changed, suite, code)

    def test_independent_negative_has_no_successful_postcondition_prerequisite(self):
        required = kani.kani_obligations.required('buddy-owned-negative', subject.EXPECTED['buddy-owned-negative'])
        checks = next(iter(required.values()))
        self.assertEqual([check.category for check in checks], ['assertion', 'assertion', 'cover', 'assertion'])
        self.assertTrue(all(check.file.endswith('buddy_owned_negative.rs') for check in checks[-2:]))
        self.assertTrue(all(check.file.endswith('buddy_owned_support.rs') for check in checks[:2]))
        self.assertEqual(checks[-1].description, ('"' + subject.NEGATIVE + '"',))

    def test_receipt_source_and_tool_checks_are_all_required(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            source = root / 'source.rs'
            source.write_text('original')
            output = root / 'run'
            output.mkdir()
            staged = output / 'main.rs'
            staged.write_text('original')
            state = {'factory': 'f', 'sdk': 's', 'factory_status': '', 'sdk_status': ''}
            with patch.object(run_receipt, 'checkout', return_value=state), \
                 patch.object(subject, 'ROOT', root), patch.object(kani.kani_install, 'verify') as tool:
                receipt = run_receipt.write(root, output, {'sources': {'source.rs': kani.sha(source)},
                    'staged': {'main.rs': kani.sha(staged)}})
                before = {'source.rs': kani.sha(source)}
                subject.verify([source], before, {}, receipt)
                tool.assert_called_once()
                source.write_text('changed')
                with self.assertRaisesRegex(RuntimeError, 'Owned buddy source changed'):
                    subject.verify([source], before, {}, receipt)
                source.write_text('original')
                saved = output / 'original.rs'
                staged.rename(saved)
                staged.symlink_to(saved)
                with self.assertRaisesRegex(RuntimeError, 'symlinked staged'):
                    subject.verify([source], before, {}, receipt)

    def test_borrow_control_rejects_unrelated_errors_and_abnormal_exits(self):
        expected = ('error[E0505]: cannot move out of `owned` because it is borrowed\n'
                    'error: aborting due to 1 previous error\n')
        subject.validate_compile(expected, 1, True)
        for code in (0, 2, -9, True):
            with self.subTest(code=code), self.assertRaises(RuntimeError):
                subject.validate_compile(expected, code, True)
        for extra in ('error[E9999]: unrelated\n', 'LLVM ERROR: crash\n', 'thread panicked at compiler.rs:1\n'):
            with self.subTest(extra=extra), self.assertRaises(RuntimeError):
                subject.validate_compile(expected + extra, 1, True)

    def test_native_true_false_results_have_exact_outcomes(self):
        subject.validate_native('OWNED_BUDDY_NATIVE_PASS\n', 0, False)
        subject.validate_native('thread main panicked at source.rs:1\n' + subject.NEGATIVE + '\n', 101, True)
        for log, code, negative in (('OWNED_BUDDY_NATIVE_PASS\n', 101, False),
            ('wrong panic', 101, True), (subject.NEGATIVE, 0, True),
            ('OWNED_BUDDY_NATIVE_PASS\nextra', 0, False)):
            with self.subTest(log=log, code=code), self.assertRaises(RuntimeError):
                subject.validate_native(log, code, negative)
        expected = 'thread main panicked at source.rs:1\n' + subject.NEGATIVE + '\n'
        for fatal in ('LLVM ERROR: crash\n', 'fatal: unrelated\n', 'Segmentation fault\n'):
            with self.subTest(fatal=fatal), self.assertRaises(RuntimeError):
                subject.validate_native(expected + fatal, 101, True)

    def test_native_controls_are_mandatory_and_default_does_not_run_formal_probes(self):
        native = [(mode, 90, compiler) for compiler in ('production', 'kani-rust')
                  for mode in ('positive', 'negative', 'retirement')]
        for action, modes in ((None, ()), ('native', ()), ('positive', ('positive', 'negative')),
                              ('all', ('positive', 'negative')), ('negative', ('negative',))):
            with self.subTest(action=action), tempfile.TemporaryDirectory() as temporary, \
                 patch.object(kani, 'TEMP', Path(temporary)), \
                 patch.object(subject.sys, 'argv', ['buddy_owned.py'] + ([action] if action else [])), \
                 patch.object(subject, 'run') as run:
                subject.main()
                self.assertEqual([call.args for call in run.call_args_list],
                                 native + [(mode, 90) for mode in modes])


if __name__ == '__main__':
    unittest.main()
