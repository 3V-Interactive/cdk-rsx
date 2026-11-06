from pathlib import Path
from unittest.mock import patch
import copy
import json
import tempfile
import tomllib
import unittest

import packed_nodes as subject


class PackedNodeAdmission(unittest.TestCase):
    def setUp(self):
        self.enterContext(patch.dict(subject.kani.EXPECTED_HARNESSES))
        self.enterContext(patch.dict(subject.kani.NEGATIVE_CONTROLS))
        subject.register()

    def report(self, suite):
        manifest = tomllib.loads(subject.MANIFEST.read_text())
        harness = 'proofs::' + subject.SUITES[suite][1]
        required = subject.kani.kani_obligations.required('packed-nodes-' + suite, {harness}, manifest=manifest)
        checks = [item.check() for item in required[harness]]
        negative = suite in subject.NEGATIVES
        if negative:
            next(check for check in checks if subject.NEGATIVES[suite] in check['description'])['status'] = 'Failure'
        return {'tools': {'kani': subject.kani.PIN['version'], 'rustc': subject.kani.PIN['rustc_version'],
                         'cbmc': subject.kani.PIN['cbmc_version'] + ' pinned'},
                'metadata': {'target': subject.kani.PIN['target']},
                'verification_results': {
                    'summary': {'status': 'completed', 'executed': 1, 'total_harnesses': 1,
                                'successful': 0 if negative else 1, 'failed': 1 if negative else 0},
                    'results': [{'harness_id': harness, 'status': 'Failure' if negative else 'Success', 'checks': checks}]}}, manifest

    def test_selected_methods_and_geometry_are_exact_production(self):
        source, fragments = subject.selected_source()
        implementation = subject.MAP.read_text()
        for name in subject.METHODS:
            self.assertIn(subject.complete_item(implementation, 'fn ' + name + '('), source)
            self.assertIn('Map::' + name, fragments)
        self.assertIn('const CAPACITY: usize = {', source)
        self.assertIn('std::vec::Vec<u8>', source)
        self.assertIn(subject.complete_item(subject.CODEC.read_text(), 'impl Codec for u8 {'), source)
        self.assertIn(subject.complete_item(subject.ARENA.read_text(), 'impl Codec for Block {'), source)
        self.assertIn('scalars!(u64);', source)

    def test_all_staging_is_canonical_and_resealed_mutation_rejected(self):
        for suite in subject.SUITES:
            with self.subTest(suite=suite), tempfile.TemporaryDirectory() as name:
                output = Path(name)
                files, _ = subject.stage(output, suite)
                subject.verify_stage(output, suite)
                path = output / 'main.rs'
                path.write_bytes(path.read_bytes().replace(b'Self::key_offset(index + 1),', b'Self::key_offset(index),'))
                files['main.rs'] = subject.kani.sha(path)
                subject.run_receipt.verify_staged(output, files)
                with self.assertRaisesRegex(RuntimeError, 'exact source changed'):
                    subject.verify_stage(output, suite)

    def test_same_byte_staged_symlink_rejected(self):
        with tempfile.TemporaryDirectory() as name:
            output = Path(name)
            subject.stage(output, 'open')
            path = output / 'main.rs'
            path.rename(output / 'original.rs')
            path.symlink_to(output / 'original.rs')
            with self.assertRaisesRegex(RuntimeError, 'exact source changed'):
                subject.verify_stage(output, 'open')

    def test_every_authored_assertion_and_cover_is_mandatory(self):
        for suite in subject.SUITES:
            report, manifest = self.report(suite)
            code = int(suite in subject.NEGATIVES)
            subject.validate_report(report, suite, code, manifest)
            checks = report['verification_results']['results'][0]['checks']
            for index in range(len(checks)):
                changed = copy.deepcopy(report)
                changed['verification_results']['results'][0]['checks'].pop(index)
                with self.subTest(suite=suite, index=index), self.assertRaises(RuntimeError):
                    subject.validate_report(changed, suite, code, manifest)

    def test_unreachable_authored_obligation_is_rejected(self):
        for suite in subject.SUITES:
            report, manifest = self.report(suite)
            for index, check in enumerate(report['verification_results']['results'][0]['checks']):
                changed = copy.deepcopy(report)
                changed['verification_results']['results'][0]['checks'][index]['status'] = 'Unsatisfiable' if check['category'] == 'cover' else 'Unreachable'
                with self.subTest(suite=suite, index=index), self.assertRaises(RuntimeError):
                    subject.validate_report(changed, suite, int(suite in subject.NEGATIVES), manifest)

    def test_negative_location_and_unrelated_failure_rejected(self):
        for suite in subject.NEGATIVES:
            report, manifest = self.report(suite)
            failed = next(check for check in report['verification_results']['results'][0]['checks'] if check['status'] == 'Failure')
            failed['location']['line'] = '1'
            with self.assertRaises(RuntimeError):
                subject.validate_report(report, suite, 1, manifest)
            report, manifest = self.report(suite)
            report['verification_results']['results'][0]['checks'].append({'category': 'pointer', 'status': 'Failure', 'description': 'unrelated'})
            with self.assertRaises(RuntimeError):
                subject.validate_report(report, suite, 1, manifest)

    def test_source_inventory_captures_checked_storage_preconditions(self):
        report, _ = self.report('split')
        descriptions = [check['description'] for check in report['verification_results']['results'][0]['checks']]
        for marker in ('CAPTURE_ONE_RIGHT_ALLOCATION', 'CAPTURE_VALID_WRITE_IDENTITY', 'CAPTURE_WRITE_FITS_REAL_NODE',
                       'CAPTURE_LEFT_WRITE_ONCE', 'CAPTURE_RIGHT_WRITE_ONCE', 'REAL_PRODUCTION_GEOMETRY',
                       'SPLIT_PARTITION_CHILD_SEQUENCE', 'REJOIN_SURVIVING_CHILD_SEQUENCE'):
            self.assertTrue(any(marker in text for text in descriptions), marker)
        for path in (Path(subject.__file__), subject.MANIFEST, subject.MAP, subject.ARENA, subject.CODEC,
                     subject.PROOFS / 'support.rs', subject.PROOFS / 'kani/split.rs'):
            self.assertIn(path, subject.inputs())

    def test_dirty_checkout_rejected_before_tool_execution(self):
        with patch.object(subject.run_receipt, 'checkout', side_effect=RuntimeError('dirty checkout')), \
                patch.object(subject.kani.kani_install, 'capture') as capture:
            with self.assertRaisesRegex(RuntimeError, 'dirty checkout'):
                subject.run('open')
            capture.assert_not_called()

    def test_audit_rejects_artifact_or_seal_drift(self):
        for mutation in ('seal', 'missing', 'added', 'changed'):
            with self.subTest(mutation=mutation), tempfile.TemporaryDirectory() as name, \
                    patch.object(subject.run_receipt, 'checkout', return_value={
                        'factory': 'f' * 40, 'sdk': 'd' * 40, 'factory_status': '', 'sdk_status': ''}):
                output = Path(name)
                (output / 'process.json').write_text('{}')
                subject.run_receipt.write(subject.ROOT, output,
                    {'staged': {'process.json': subject.kani.sha(output / 'process.json')}, 'binaries': {}})
                subject.seal(output, {'suite': 'open'})
                digest = subject.kani.sha(output / subject.checkpoint_seal.NAME)
                if mutation == 'seal': (output / subject.checkpoint_seal.NAME).write_text('{}')
                if mutation == 'missing': (output / 'process.json').unlink()
                if mutation == 'added': (output / 'extra').write_text('unlisted')
                if mutation == 'changed': (output / 'process.json').write_text('{"returncode": 1}')
                with self.assertRaises(RuntimeError):
                    subject.audit(output, digest)

    def test_default_all_schedules_every_control(self):
        calls = []
        with tempfile.TemporaryDirectory() as name, \
                patch.object(subject.kani, 'TEMP', Path(name)), \
                patch.object(subject.sys, 'argv', ['packed_nodes.py', 'all']), \
                patch.object(subject, 'body_control', side_effect=lambda: calls.append('body-control')), \
                patch.object(subject, 'run', side_effect=lambda suite: calls.append(suite)), \
                patch.object(subject, 'directory', side_effect=RuntimeError('stop before cohort')):
            with self.assertRaisesRegex(RuntimeError, 'stop before cohort'):
                subject.main()
        self.assertEqual(calls, ['body-control', *subject.SUITES])

    def test_audit_rechecks_actual_child_exit_after_resealing(self):
        identities = {'factory': 'f' * 40, 'sdk': 'd' * 40, 'factory_status': '', 'sdk_status': ''}
        with tempfile.TemporaryDirectory() as name, \
                patch.object(subject.run_receipt, 'checkout', return_value=identities), \
                patch.object(subject, 'snapshot', return_value={'synthetic-admission-fixture': 'only'}), \
                patch.object(subject.kani.kani_install, 'verify'):
            output = Path(name)
            suite = 'copy-entry'
            report, manifest = self.report(suite)
            staged, fragments = subject.stage(output, suite)
            command = subject.command(output, suite)
            required = subject.kani.kani_obligations.required('packed-nodes-' + suite,
                {'proofs::' + subject.SUITES[suite][1]}, manifest=manifest)
            env = subject.environment(output)
            subject.run_receipt.write(subject.ROOT, output, {
                'sources': {'synthetic-admission-fixture': 'only'}, 'staged': staged, 'binaries': {},
                'sourceFragments': fragments, 'command': command, 'suite': suite, 'scope': subject.SCOPE,
                'inventory': {h: [o.check() for o in rows] for h, rows in required.items()},
                'environment': {key: env[key] for key in ('CARGO_HOME', 'RUSTFLAGS', 'RUSTUP_HOME', 'RUSTUP_TOOLCHAIN')}})
            (output / 'run.log').write_text('Synthetic validator fixture; never verification evidence.\n')
            (output / 'result.json').write_text(json.dumps(report))
            (output / 'process.json').write_text(json.dumps({'command': command, 'returncode': 0}))
            qualification = {'suite': suite, 'child_exit': 0,
                'summary': subject.validate_report(report, suite, 0, manifest), 'status': 'PASS'}
            digest = subject.seal(output, qualification)
            subject.audit(output, digest)
            (output / 'process.json').write_text(json.dumps({'command': command, 'returncode': 1}))
            (output / subject.checkpoint_seal.NAME).unlink()
            digest = subject.seal(output, qualification)
            with self.assertRaisesRegex(RuntimeError, 'actual child exit/command'):
                subject.audit(output, digest)


if __name__ == '__main__':
    unittest.main()
