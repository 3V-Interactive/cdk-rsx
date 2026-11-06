from pathlib import Path
from unittest.mock import patch
import copy
import tempfile
import tomllib
import unittest
import executor_registry as subject


class ExecutorRegistryAdmission(unittest.TestCase):
    def setUp(self):
        self.enterContext(patch.dict(subject.kani.EXPECTED_HARNESSES))
        self.enterContext(patch.dict(subject.kani.NEGATIVE_CONTROLS))
        subject.register()

    def report(self, suite):
        manifest = tomllib.loads(subject.MANIFEST.read_text())
        rows = subject.kani.kani_obligations.required('executor-registry-' + suite, subject.SUITES[suite][1], manifest=manifest)
        negative = suite in subject.NEGATIVES
        results = []
        for name, items in rows.items():
            checks = [item.check() for item in items]
            if negative:
                next(check for check in checks if subject.NEGATIVES[suite][1] in check['description'])['status'] = 'Failure'
            results.append({'harness_id': name, 'status': 'Failure' if negative else 'Success', 'checks': checks})
        count = len(results)
        return {'tools': {'kani': subject.kani.PIN['version'], 'rustc': subject.kani.PIN['rustc_version'],
                          'cbmc': subject.kani.PIN['cbmc_version'] + ' pinned'},
                'metadata': {'target': subject.kani.PIN['target']},
                'verification_results': {'summary': {'status': 'completed', 'executed': count, 'total_harnesses': count,
                    'successful': 0 if negative else count, 'failed': count if negative else 0}, 'results': results}}, manifest

    def test_complete_registry_and_exact_real_context_items_are_staged(self):
        for suite in (*subject.SUITES, 'native'):
            with self.subTest(suite=suite), tempfile.TemporaryDirectory() as directory:
                output = Path(directory)
                files, fragments = subject.stage(output, suite)
                subject.verify_stage(output, suite)
                self.assertTrue((output / 'method_registry.rs').read_bytes().startswith(subject.REGISTRY.read_bytes()))
                for anchor, fragment in fragments.items():
                    self.assertIn(fragment, subject.MACHINERY.read_text())
                    self.assertIn(fragment, (output / 'machinery.rs').read_text())
                self.assertEqual(set(fragments), set(subject.CONTEXT_ITEMS))
                self.assertEqual(files, {name: subject.kani.sha(output / name) for name in files})

    def test_every_resealed_algorithm_mutation_is_refused(self):
        for label, (anchor, mutation) in subject.BODY_CONTROLS.items():
            with self.subTest(label=label), tempfile.TemporaryDirectory() as directory:
                output = Path(directory)
                files, _ = subject.stage(output, 'overflow')
                path = output / 'method_registry.rs'
                self.assertEqual(path.read_text().count(anchor), 1)
                path.write_text(path.read_text().replace(anchor, mutation))
                files['method_registry.rs'] = subject.kani.sha(path)
                subject.run_receipt.verify_staged(output, files)
                with self.assertRaisesRegex(RuntimeError, 'exact source changed'):
                    subject.verify_stage(output, 'overflow')

    def test_resealed_representation_mutation_is_refused(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            files, _ = subject.stage(output, 'inline')
            path = output / 'machinery.rs'
            path.write_text(path.read_text().replace('SmallVec<[TaskId; 4]>', 'Vec<TaskId>'))
            files['machinery.rs'] = subject.kani.sha(path)
            subject.run_receipt.verify_staged(output, files)
            with self.assertRaisesRegex(RuntimeError, 'exact source changed'):
                subject.verify_stage(output, 'inline')

    def test_same_byte_staged_symlink_is_refused(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            subject.stage(output, 'inline')
            path = output / 'method_registry.rs'
            actual = output / 'original.rs'
            path.rename(actual)
            path.symlink_to(actual)
            with self.assertRaises(RuntimeError): subject.verify_stage(output, 'inline')

    def test_every_source_assertion_and_cover_is_mandatory(self):
        for suite in subject.SUITES:
            report, manifest = self.report(suite)
            subject.validate_report(report, suite, int(suite in subject.NEGATIVES), manifest)
            for row_index, row in enumerate(report['verification_results']['results']):
                for check_index in range(len(row['checks'])):
                    changed = copy.deepcopy(report)
                    changed['verification_results']['results'][row_index]['checks'].pop(check_index)
                    with self.subTest(suite=suite, row=row_index, check=check_index), self.assertRaises(RuntimeError):
                        subject.validate_report(changed, suite, int(suite in subject.NEGATIVES), manifest)

    def test_unreachable_positive_obligations_are_refused(self):
        for suite in ('inline', 'overflow', 'generation'):
            report, manifest = self.report(suite)
            for row_index, row in enumerate(report['verification_results']['results']):
                for check_index, check in enumerate(row['checks']):
                    changed = copy.deepcopy(report)
                    changed['verification_results']['results'][row_index]['checks'][check_index]['status'] = (
                        'Unsatisfiable' if check['category'] == 'cover' else 'Unreachable')
                    with self.subTest(suite=suite, row=row_index, check=check_index), self.assertRaises(RuntimeError):
                        subject.validate_report(changed, suite, 0, manifest)

    def test_negative_requires_exact_location_and_no_unrelated_safety_failure(self):
        for suite in subject.NEGATIVES:
            report, manifest = self.report(suite)
            changed = copy.deepcopy(report)
            failed = next(check for check in changed['verification_results']['results'][0]['checks'] if check['status'] == 'Failure')
            failed['location']['line'] = '1'
            with self.assertRaises(RuntimeError): subject.validate_report(changed, suite, 1, manifest)
            changed = copy.deepcopy(report)
            changed['verification_results']['results'][0]['checks'].append({'category': 'pointer', 'status': 'Failure', 'description': 'invalid pointer'})
            with self.assertRaises(RuntimeError): subject.validate_report(changed, suite, 1, manifest)

    def test_supplied_generation_seed_is_distinct_and_full_width(self):
        ordinary = '\n'.join((subject.PROOFS / 'kani' / name).read_text() for name in ('inline.rs', 'overflow.rs'))
        self.assertIn('MethodRegistry::default()', ordinary)
        self.assertNotIn('high_generation_seed', ordinary)
        self.assertNotIn('kani::assume', ordinary)
        generation = (subject.PROOFS / 'kani/generation.rs').read_text()
        self.assertEqual(generation.count('let raw: u32 = kani::any();'), 2)
        self.assertEqual(generation.count('kani::assume(raw != 0);'), 2)
        self.assertNotIn('assume(raw <', generation)
        self.assertEqual(generation.count('raw == u32::MAX'), 4)
        support = (subject.PROOFS / 'kani/support.rs').read_text()
        self.assertIn('not\n// claimed reachable from Default', support)

    def test_exact_locked_dependencies_and_real_type_sources_are_inputs(self):
        manifest = tomllib.loads((subject.PROOFS / 'cargo/Cargo.toml').read_text())
        self.assertEqual(manifest['dependencies'], {'slotmap': '=1.1.1', 'smallvec': '=1.15.1'})
        lock = tomllib.loads((subject.PROOFS / 'cargo/Cargo.lock').read_text())
        self.assertEqual({(row['name'], row['version']) for row in lock['package']}, {
            ('executor-registry-verification', '0.0.0'), ('slotmap', '1.1.1'), ('smallvec', '1.15.1'), ('version_check', '0.9.5')})
        for path in (subject.REGISTRY, subject.MACHINERY, subject.MANIFEST, Path(subject.__file__),
                     subject.PROOFS / 'cargo/Cargo.lock', subject.PROOFS / 'native/client.rs'):
            self.assertIn(path, subject.inputs())

    def test_kani_environment_is_isolated_and_never_sources_product_env(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            (output / 'product-cargo-home').mkdir()
            with patch.object(subject.kani, 'environment', return_value={'PROOF': 'yes'}), \
                 patch.object(subject.kani, 'TEMP', output), \
                 patch.object(subject.native_witness, 'environment') as native:
                env = subject.environment(output)
            native.assert_not_called()
            self.assertEqual(env['PROOF'], 'yes')
            self.assertEqual(env['CARGO_NET_OFFLINE'], 'true')
            self.assertEqual(env['CARGO_HOME'], str(output / 'product-cargo-home'))
            self.assertEqual(env['CARGO_TARGET_DIR'], str(output / 'target'))

    def test_default_all_runs_native_both_body_controls_and_complete_cohort(self):
        calls = []
        with tempfile.TemporaryDirectory() as directory, patch.object(subject.kani, 'TEMP', Path(directory)), \
             patch.object(subject.sys, 'argv', ['executor_registry.py', 'all']), \
             patch.object(subject, 'native', side_effect=lambda: calls.append('native')), \
             patch.object(subject, 'body_control', side_effect=lambda suite: calls.append(suite)), \
             patch.object(subject, 'run', side_effect=lambda suite: calls.append(suite)):
            subject.main()
        self.assertEqual(calls, ['native', *subject.BODY_CONTROLS, *subject.SUITES])

    def test_dirty_checkout_refused_before_tools_or_native_execution(self):
        with patch.object(subject.run_receipt, 'checkout', side_effect=RuntimeError('dirty checkout')), \
             patch.object(subject.kani.kani_install, 'capture') as capture:
            with self.assertRaisesRegex(RuntimeError, 'dirty checkout'): subject.run('inline')
            capture.assert_not_called()
        with patch.object(subject.run_receipt, 'checkout', side_effect=RuntimeError('dirty checkout')), \
             patch.object(subject.native_witness, 'compiler_identity') as compiler:
            with self.assertRaisesRegex(RuntimeError, 'dirty checkout'): subject.native()
            compiler.assert_not_called()


if __name__ == '__main__':
    unittest.main()
