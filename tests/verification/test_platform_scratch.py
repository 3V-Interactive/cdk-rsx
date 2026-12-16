"""Scratch staging and report admission tests. No solver is invoked."""
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import kani
import platform_scratch as scratch


class PlatformScratchTests(unittest.TestCase):
    def setUp(self):
        self.enterContext(patch.dict(kani.EXPECTED_HARNESSES))
        self.enterContext(patch.dict(kani.NEGATIVE_CONTROLS))
        self.manifest = scratch.audit_source()

    def test_exact_source_and_only_declared_carrier_specialization(self):
        original = (scratch.SDK / 'scratch.rs').read_bytes()
        for suite in scratch.SUITES:
            with self.subTest(suite=suite):
                staged = scratch.staged(suite)
                body, proof = staged['scratch.rs'].split(b'\n#[cfg(kani)] mod proofs')
                self.assertIn(str(scratch.PROOF).encode(), proof)
                if suite == 'ranges':
                    self.assertIn(b'pub const WASM_PAGE: usize = 8;', staged['main.rs'])
                    self.assertEqual(body.count(b'align(8)'), 1)
                    body = body.replace(b'align(8)', b'align(65536)')
                else:
                    self.assertIn(b'pub const WASM_PAGE: usize = 65536;', staged['main.rs'])
                self.assertEqual(body, original)

    def test_reject_modified_prefix_or_clear_even_when_staged_file_is_readable(self):
        for old, new in [(b'range.start <= storage.initialized', b'true'),
                         (b'restore_bytes(self.0);', b'')]:
            with self.subTest(old=old), tempfile.TemporaryDirectory() as folder:
                output = Path(folder)
                for name, value in scratch.staged('bridge').items():
                    (output / name).write_bytes(value)
                scratch.verify_stage(output, 'bridge')
                path = output / 'scratch.rs'
                path.write_bytes(path.read_bytes().replace(old, new))
                with self.assertRaisesRegex(RuntimeError, 'Noncanonical scratch stage'):
                    scratch.verify_stage(output, 'bridge')

    def test_reject_source_edit_before_staging(self):
        with tempfile.TemporaryDirectory() as folder:
            sdk = Path(folder)
            for name in ('lib.rs', 'scratch.rs', 'profile.rs'):
                (sdk / name).write_bytes((scratch.SDK / name).read_bytes())
            source = sdk / 'scratch.rs'
            source.write_bytes(source.read_bytes().replace(b'base.add(start)', b'base'))
            with patch.object(scratch, 'SDK', sdk):
                with self.assertRaisesRegex(RuntimeError, 'Review changed Platform source'):
                    scratch.audit_source()

    def report(self, suite):
        key = scratch.PREFIX + suite
        inventory = kani.kani_obligations.required(
            key, kani.EXPECTED_HARNESSES[key], manifest=self.manifest)
        (name, obligations), = inventory.items()
        checks = [item.check() for item in obligations]
        negative = suite == 'negative'
        if negative:
            marker = next(check for check in checks if check['description'].strip('"') == scratch.MARKER)
            marker['status'] = 'Failure'
        report = {
            'tools': {'kani': kani.PIN['version'], 'rustc': kani.PIN['rustc_version'],
                      'cbmc': kani.PIN['cbmc_version'] + ' (synthetic)'},
            'metadata': {'target': kani.PIN['target']},
            'verification_results': {
                'summary': {'status': 'completed', 'executed': 1, 'total_harnesses': 1,
                            'successful': int(not negative), 'failed': int(negative)},
                'results': [{'harness_id': name, 'status': 'Failure' if negative else 'Success',
                             'checks': checks}],
            },
        }

        def validate():
            kani.validate_report(report, key, int(negative), manifest=self.manifest)

        validate()
        return checks, validate

    def test_each_witness_and_assertion_must_be_reached(self):
        for suite in scratch.SUITES:
            checks, validate = self.report(suite)
            for check in checks:
                with self.subTest(suite=suite, location=check['location']):
                    with patch.dict(check, status='Unreachable'), self.assertRaises(RuntimeError):
                        validate()

    def test_unrelated_failure_cannot_qualify_the_control(self):
        checks, validate = self.report('negative')
        marker = next(check for check in checks if check['status'] == 'Failure')
        other = next(check for check in checks if check['status'] == 'Success')
        marker['status'], other['status'] = 'Success', 'Failure'
        with self.assertRaises(RuntimeError):
            validate()
