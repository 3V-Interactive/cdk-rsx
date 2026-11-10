from pathlib import Path
from unittest.mock import patch
import copy
import tempfile
import tomllib
import unittest
import hylix_pool as subject


class HylixPoolAdmission(unittest.TestCase):
    def setUp(self):
        self.enterContext(patch.dict(subject.kani.EXPECTED_HARNESSES))
        self.enterContext(patch.dict(subject.kani.NEGATIVE_CONTROLS))
        subject.register()

    def report(self, suite):
        manifest = tomllib.loads(subject.MANIFEST.read_text())
        rows = subject.kani.kani_obligations.required('hylix-pool-' + suite, subject.SUITES[suite][1], manifest=manifest)
        negative = suite in subject.NEGATIVES
        results = []
        for name, items in rows.items():
            checks = [item.check() for item in items]
            if negative:
                next(c for c in checks if subject.NEGATIVES[suite][1] in c['description'])['status'] = 'Failure'
            results.append({'harness_id': name, 'status': 'Failure' if negative else 'Success', 'checks': checks})
        count = len(results)
        return {'tools': {'kani': subject.kani.PIN['version'], 'rustc': subject.kani.PIN['rustc_version'], 'cbmc': subject.kani.PIN['cbmc_version'] + ' pinned'},
                'metadata': {'target': subject.kani.PIN['target']},
                'verification_results': {'summary': {'status': 'completed', 'executed': count, 'total_harnesses': count,
                                                    'successful': 0 if negative else count, 'failed': count if negative else 0},
                                         'results': results}}, manifest

    def test_complete_sdk_modules_are_consumed_without_rewriting_pool(self):
        for suite in (*subject.SUITES, 'native'):
            with self.subTest(suite=suite), tempfile.TemporaryDirectory() as name:
                output = Path(name)
                files, _ = subject.stage(output, suite)
                subject.verify_stage(output, suite)
                self.assertTrue((output / 'working_set.rs').read_bytes().startswith(subject.publication.WORKING.read_bytes()))
                self.assertEqual((output / 'context.rs').read_bytes(), subject.publication.CONTEXT.read_bytes())
                self.assertEqual(files, {path: subject.kani.sha(output / path) for path in files})

    def test_resealed_pool_reservation_mutation_is_refused(self):
        with tempfile.TemporaryDirectory() as name:
            output = Path(name)
            files, _ = subject.stage(output, 'reuse')
            path = output / 'working_set.rs'
            path.write_text(path.read_text().replace('self.free.set(free & !bit);', 'self.free.set(free);'))
            files['working_set.rs'] = subject.kani.sha(path)
            subject.run_receipt.verify_staged(output, files)
            with self.assertRaisesRegex(RuntimeError, 'exact source changed'):
                subject.verify_stage(output, 'reuse')

    def test_same_byte_staged_symlink_is_refused(self):
        with tempfile.TemporaryDirectory() as name:
            output = Path(name)
            subject.stage(output, 'new')
            path = output / 'working_set.rs'
            actual = output / 'original.rs'
            path.rename(actual)
            path.symlink_to(actual)
            with self.assertRaises(RuntimeError):
                subject.verify_stage(output, 'new')

    def test_every_authored_assertion_and_cover_is_mandatory(self):
        for suite in subject.SUITES:
            report, manifest = self.report(suite)
            subject.validate_report(report, suite, int(suite in subject.NEGATIVES), manifest)
            for index in range(len(report['verification_results']['results'][0]['checks'])):
                changed = copy.deepcopy(report)
                changed['verification_results']['results'][0]['checks'].pop(index)
                with self.subTest(suite=suite, index=index), self.assertRaises(RuntimeError):
                    subject.validate_report(changed, suite, int(suite in subject.NEGATIVES), manifest)

    def test_cover_and_assertion_unreachability_is_refused(self):
        for suite in ('new', 'reuse', 'lifetime', 'full-research'):
            report, manifest = self.report(suite)
            for index, check in enumerate(report['verification_results']['results'][0]['checks']):
                changed = copy.deepcopy(report)
                changed['verification_results']['results'][0]['checks'][index]['status'] = 'Unsatisfiable' if check['category'] == 'cover' else 'Unreachable'
                with self.subTest(suite=suite, index=index), self.assertRaises(RuntimeError):
                    subject.validate_report(changed, suite, 0, manifest)

    def test_negative_requires_exact_authored_failure_location(self):
        for suite in subject.NEGATIVES:
            report, manifest = self.report(suite)
            subject.validate_report(report, suite, 1, manifest)
            changed = copy.deepcopy(report)
            failed = next(c for c in changed['verification_results']['results'][0]['checks'] if c['status'] == 'Failure')
            failed['location']['line'] = '1'
            with self.assertRaises(RuntimeError):
                subject.validate_report(changed, suite, 1, manifest)
            changed = copy.deepcopy(report)
            changed['verification_results']['results'][0]['checks'].append({'category': 'pointer', 'status': 'Failure', 'description': 'invalid pointer'})
            with self.assertRaises(RuntimeError):
                subject.validate_report(changed, suite, 1, manifest)

    def test_source_obligations_do_not_hide_initialization_assertions(self):
        for suite in subject.SUITES:
            report, _ = self.report(suite)
            checks = report['verification_results']['results'][0]['checks']
            self.assertTrue(any(c['category'] == 'assertion' for c in checks))
            self.assertTrue(any(c['category'] == 'cover' for c in checks))
        source = (subject.PROOFS / 'kani/new.rs').read_text()
        self.assertIn('first.bytes()[index] == 0', source)
        self.assertNotIn('kani::assume', source)
        reuse = (subject.PROOFS / 'kani/reuse.rs').read_text()
        self.assertLess(reuse.index('let neighbor = second.bytes()'), reuse.index('drop(first)'))
        self.assertIn('neighbor[index] == 0', reuse[reuse.index('drop(first)'):])

    def test_actual_geometry_and_no_mask_only_full_seed(self):
        full = (subject.PROOFS / 'kani/full.rs').read_text()
        self.assertIn('Pool::new(512)', full)
        self.assertIn('for _ in 0..128', full)
        self.assertNotIn('free.set', full)
        self.assertNotIn('initialized.set', full)
        self.assertIn('512-byte slots', subject.SCOPE)

    def test_inputs_include_manifest_native_and_all_proof_files(self):
        paths = subject.inputs()
        for path in (subject.MANIFEST, Path(subject.__file__), subject.PROOFS / 'native/client.rs', subject.publication.WORKING):
            self.assertIn(path, paths)
        for path in (subject.PROOFS / 'kani').glob('*.rs'):
            self.assertIn(path, paths)

    def test_default_all_runs_native_body_and_every_qualified_cohort(self):
        calls = []
        with tempfile.TemporaryDirectory() as name, patch.object(subject.kani, 'TEMP', Path(name)), \
             patch.object(subject.sys, 'argv', ['hylix_pool.py', 'all']), \
             patch.object(subject, 'native', side_effect=lambda: calls.append('native')), \
             patch.object(subject, 'body_control', side_effect=lambda: calls.append('body-control')), \
             patch.object(subject, 'run', side_effect=lambda suite: calls.append(suite)):
            subject.main()
        self.assertEqual(calls, ['native', 'body-control', 'new', 'lifetime', 'reuse',
                                 'initialization-negative', 'reuse-negative', 'release-negative', 'neighbor-negative'])
        self.assertNotIn('full-research', calls)

    def test_dirty_checkout_refused_before_tool_or_native_execution(self):
        with patch.object(subject.run_receipt, 'checkout', side_effect=RuntimeError('dirty checkout')), patch.object(subject.kani.kani_install, 'capture') as capture:
            with self.assertRaisesRegex(RuntimeError, 'dirty checkout'):
                subject.run('new')
            capture.assert_not_called()
        with patch.object(subject.run_receipt, 'checkout', side_effect=RuntimeError('dirty checkout')), patch.object(subject.native_witness, 'compiler_identity') as compiler:
            with self.assertRaisesRegex(RuntimeError, 'dirty checkout'):
                subject.native()
            compiler.assert_not_called()


if __name__ == '__main__':
    unittest.main()
