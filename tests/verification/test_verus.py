#!/usr/bin/env python3
"""Fail-closed JSON and designated-counterexample checks without solver installation."""
import json
from pathlib import Path
import re
import unittest
import tempfile
from unittest.mock import patch

import verus


def report(suite='words', negative=False):
    _, crate, count, functions = verus.SUITES[suite]
    return {
        'verus': {
            'profile': 'release', 'version': verus.PIN['version'],
            'commit': verus.PIN['revision'], 'platform': {'os': 'linux', 'arch': 'x86_64'},
            'toolchain': verus.PIN['rust_toolchain']
                + ' (overridden by environment variable RUSTUP_TOOLCHAIN)',
        },
        'verification-results': {
            'encountered-error': negative, 'encountered-vir-error': False,
            'success': not negative, 'verified': count - (1 if negative else 0),
            'errors': 1 if negative else 0, 'is-verifying-entire-crate': True,
        },
        'func-details': {crate + '::' + name: {'failed_proof_notes': []} for name in functions},
    }


class ReportValidationTests(unittest.TestCase):
    def test_missing_or_shared_rustup_home_rejected_before_launch(self):
        with tempfile.TemporaryDirectory() as directory, patch.object(verus, 'TEMP', Path(directory)):
            with self.assertRaises(RuntimeError):
                verus.environment()
            home = Path(directory) / 'rustup'
            shared = Path(directory) / 'shared'
            shared.mkdir()
            home.symlink_to(shared, target_is_directory=True)
            with self.assertRaises(RuntimeError):
                verus.environment()
            home.unlink()
            home.mkdir()
            with self.assertRaises(RuntimeError):
                verus.environment()

    def test_private_home_requires_present_pin_and_overrides_inherited_home(self):
        with tempfile.TemporaryDirectory() as directory, patch.object(verus, 'TEMP', Path(directory)):
            home = Path(directory) / 'rustup'
            compiler = home / 'toolchains' / verus.PIN['rust_toolchain'] / 'bin/rustc'
            compiler.parent.mkdir(parents=True)
            compiler.touch()
            with patch.dict('os.environ', {'RUSTUP_HOME': '/other/shared/home'}):
                env = verus.environment()
            self.assertEqual(env['RUSTUP_HOME'], str(home))
            self.assertEqual(env['RUSTUP_TOOLCHAIN'], verus.PIN['rust_toolchain'])

    def test_explicit_setup_environment_creates_only_a_private_home(self):
        with tempfile.TemporaryDirectory() as directory, patch.object(verus, 'TEMP', Path(directory)):
            env = verus.environment(provision=True)
            self.assertEqual(env['RUSTUP_HOME'], str(Path(directory) / 'rustup'))
            with self.assertRaises(RuntimeError):
                verus.environment()

    def reject(self, value, suite='words', exit_code=0, negative=False):
        with self.assertRaises(RuntimeError):
            verus.validate_report(value, suite, exit_code, negative)

    def test_positive_and_designated_negative_counts(self):
        for suite in verus.SUITES:
            for negative in (False, True):
                with self.subTest(suite=suite, negative=negative):
                    value = report(suite, negative)
                    self.assertEqual(verus.validate_report(value, suite, 1 if negative else 0,
                                                          negative), value['verification-results'])

    def test_empty_missing_and_nonobject_reports(self):
        for value in (None, [], {}, {'verus': {}}, {'verus': report()['verus']}):
            with self.subTest(value=value):
                self.reject(value)

    def test_exact_tool_and_platform_pins(self):
        for key, wrong in (('profile', 'debug'), ('version', 'future'), ('commit', 'other'),
                           ('platform', {'os': 'linux', 'arch': 'aarch64'}),
                           ('toolchain', '1.99.1')):
            with self.subTest(key=key):
                value = report()
                value['verus'][key] = wrong
                self.reject(value)

    def test_partial_verification_never_passes(self):
        for wrong in (False, 1, 'true', None):
            with self.subTest(wrong=wrong):
                value = report()
                value['verification-results']['is-verifying-entire-crate'] = wrong
                self.reject(value)

    def test_zero_missing_or_unexpected_obligations(self):
        for wrong in (0, 31, 33, -1, None, '32', 32.0, True):
            with self.subTest(wrong=wrong):
                value = report()
                value['verification-results']['verified'] = wrong
                self.reject(value)

    def test_error_counts_require_exact_integer_zero(self):
        for wrong in (1, -1, False, None, '0', 0.0):
            with self.subTest(wrong=wrong):
                value = report()
                value['verification-results']['errors'] = wrong
                self.reject(value)

    def test_boolean_outcome_flags_are_strict(self):
        for key, wrong in (('success', False), ('success', 1), ('encountered-error', True),
                           ('encountered-error', 0), ('encountered-vir-error', True),
                           ('encountered-vir-error', 0)):
            with self.subTest(key=key, wrong=wrong):
                value = report()
                value['verification-results'][key] = wrong
                self.reject(value)

    def test_success_cannot_hide_process_failure(self):
        for exit_code in (1, -9, True):
            with self.subTest(exit_code=exit_code):
                self.reject(report(), exit_code=exit_code)

    def test_negative_cannot_be_a_signal_frontend_error_or_unexpected_failure(self):
        self.reject(report(negative=True), exit_code=-9, negative=True)
        for key, wrong in (('success', True), ('encountered-error', False),
                           ('encountered-vir-error', True), ('errors', 2), ('verified', 0)):
            with self.subTest(key=key):
                value = report(negative=True)
                value['verification-results'][key] = wrong
                self.reject(value, exit_code=1, negative=True)

    def test_required_function_details_cannot_be_missing(self):
        value = report()
        del value['func-details']['word_lemmas::masked_owner_update']
        self.reject(value)
        value = report()
        value['func-details'] = {}
        self.reject(value)

    def test_each_local_proof_and_recursive_spec_identity_is_required(self):
        for suite, (_, crate, _, functions) in verus.SUITES.items():
            for name in functions:
                with self.subTest(suite=suite, name=name):
                    value = report(suite)
                    del value['func-details'][crate + '::' + name]
                    self.reject(value, suite=suite)

    def test_reviewed_identity_list_covers_actual_local_obligated_declarations(self):
        # Independent source check for these flat, reviewed fixture modules.
        # This is not a verifier/VC parser or an inventory of vstd imports.
        for filename, _, _, functions in verus.SUITES.values():
            source = (verus.PROOFS / filename).read_text()
            declarations = re.finditer(
                r'(?m)^(?:pub )?(?:open |closed )?(spec|proof) fn (\w+)\(', source)
            required = set()
            for declaration in declarations:
                header = source[declaration.start():source.index('{', declaration.end())]
                if declaration[1] == 'proof' or re.search(r'\bdecreases\b', header):
                    required.add(declaration[2])
            self.assertTrue(required)
            self.assertEqual(set(functions), required)

    def test_failed_proof_notes_cannot_hide_behind_success_summary(self):
        value = report()
        value['func-details']['word_lemmas::masked_owner_update']['failed_proof_notes'] = ['failed']
        self.reject(value)

    def test_malformed_per_function_details(self):
        for wrong in (None, [], {}, {'failed_proof_notes': None}):
            with self.subTest(wrong=wrong):
                value = report()
                value['func-details']['word_lemmas::masked_owner_update'] = wrong
                self.reject(value)


class JSONParsingTests(unittest.TestCase):
    def test_complete_formatted_report(self):
        value = report()
        self.assertEqual(verus.parse_report('\n' + json.dumps(value, indent=2) + '\n'), value)

    def test_truncated_empty_multiple_and_noisy_output(self):
        valid = json.dumps(report())
        for raw in ('', '{} trailing', valid[:-1], valid + valid, 'progress\n' + valid,
                    '[]', 'null', '{"a": NaN}'):
            with self.subTest(raw=raw[:40]):
                with self.assertRaises(RuntimeError):
                    verus.parse_report(raw)

    def test_duplicate_top_level_and_nested_keys(self):
        for raw in ('{"verus": {}, "verus": {}}', '{"a": {"success": false, "success": true}}'):
            with self.subTest(raw=raw):
                with self.assertRaises(RuntimeError):
                    verus.parse_report(raw)


class NegativeControlTests(unittest.TestCase):
    SOURCE = Path('/tmp/authority.rs')

    def diagnostic(self):
        return ('error: assertion failed\n   --> /tmp/authority.rs:48:3\n'
                '48 | { assert(false); }\n\nerror: aborting due to 1 previous error\n')

    def test_exact_negative_assertion(self):
        verus.validate_negative_diagnostic(self.diagnostic(), self.SOURCE, 'authority')

    def test_unrelated_compile_error_or_assertion_is_not_a_counterexample(self):
        for wrong in (self.diagnostic().replace('assertion failed', 'requires not satisfied'),
                      self.diagnostic().replace('/tmp/authority.rs', '/tmp/other.rs'),
                      self.diagnostic().replace('{ assert(false); }', 'assert(other_condition);'),
                      self.diagnostic() + 'error: unexpected frontend failure\n',
                      self.diagnostic() + 'error[E0308]: mismatched types\n', ''):
            with self.subTest(wrong=wrong):
                with self.assertRaises(RuntimeError):
                    verus.validate_negative_diagnostic(wrong, self.SOURCE, 'authority')

    def test_mutations_require_one_exact_source_anchor(self):
        for suite, (old, new, _) in verus.MUTATIONS.items():
            with self.subTest(suite=suite):
                self.assertEqual(verus.mutate('before\n' + old + '\nafter', suite),
                                 'before\n' + new + '\nafter')
                for bad in ('other source', old + old):
                    with self.assertRaises(RuntimeError):
                        verus.mutate(bad, suite)


if __name__ == '__main__':
    unittest.main()
