from pathlib import Path
from unittest.mock import patch
import copy
import tempfile
import tomllib
import unittest
import hylix_flush as subject


class HylixFlushAdmission(unittest.TestCase):
    def setUp(self):
        self.enterContext(patch.dict(subject.kani.EXPECTED_HARNESSES))
        self.enterContext(patch.dict(subject.kani.NEGATIVE_CONTROLS))
        subject.register()

    def report(self, suite):
        manifest = tomllib.loads(subject.MANIFEST.read_text())
        rows = subject.kani.kani_obligations.required('hylix-flush-' + suite, subject.SUITES[suite][1], manifest=manifest)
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

    def test_complete_sdk_modules_are_consumed_without_rewriting_finish(self):
        for suite in subject.SUITES:
            with self.subTest(suite=suite), tempfile.TemporaryDirectory() as name:
                output = Path(name)
                files, _ = subject.stage(output, suite)
                subject.verify_stage(output, suite)
                self.assertTrue((output / 'working_set.rs').read_bytes().startswith(subject.publication.WORKING.read_bytes()))
                self.assertEqual((output / 'context.rs').read_bytes(), subject.publication.CONTEXT.read_bytes())
                self.assertEqual(files, {path: subject.kani.sha(output / path) for path in files})

    def test_resealed_original_and_selected_effect_mutations_are_refused(self):
        for selected in (False, True):
            with self.subTest(selected=selected), tempfile.TemporaryDirectory() as name:
                output = Path(name)
                files, _ = subject.stage(output, 'flush')
                path = output / 'working_set.rs'
                original = subject.publication.WORKING.read_text()
                source = path.read_text()
                head, tail = source[:len(original)], source[len(original):]
                anchor = '                segment.clear_dirty();'
                if selected: tail = tail.replace(anchor, '                // omitted')
                else: head = head.replace(anchor, '                // omitted')
                path.write_text(head + tail)
                files['working_set.rs'] = subject.kani.sha(path)
                subject.run_receipt.verify_staged(output, files)
                with self.assertRaisesRegex(RuntimeError, 'exact source changed'):
                    subject.verify_stage(output, 'flush')

    def test_same_byte_staged_symlink_is_refused(self):
        with tempfile.TemporaryDirectory() as name:
            output = Path(name)
            subject.stage(output, 'flush')
            path = output / 'working_set.rs'
            actual = output / 'original.rs'
            path.rename(actual)
            path.symlink_to(actual)
            with self.assertRaises(RuntimeError):
                subject.verify_stage(output, 'flush')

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
        for suite in ('flush',):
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

    def test_selected_body_has_only_the_declared_lookup_change(self):
        original, selected = subject.selected_finish()
        restored = selected.replace("fn selected_finish<'a>(&mut self, lookup: impl Fn(u64) -> &'a Rc<Segment>)",
            'pub fn finish(&mut self)').replace('lookup(offset)', 'state.segments.get(&offset).expect("dirty resident segment")')
        self.assertEqual(original, restored)
        self.assertIn('self.memory', original.replace('\n                    ', ''))
        self.assertIn('segment.clear_dirty()', original)
        self.assertIn('state.dirty.pop()', original)

    def test_byte_authority_and_bounds_are_explicit(self):
        support = (subject.PROOFS / 'kani/support.rs').read_text()
        proof = (subject.PROOFS / 'kani/flush.rs').read_text()
        self.assertIn('bytes: Box<[u8; 1024]>', support)
        self.assertIn('self.bytes.get_mut(start..end)', support)
        self.assertIn('copy_from_slice(input)', support)
        self.assertNotIn('kani::assume', support + proof)
        self.assertIn('q == 1023 && old != 0', proof)
        self.assertIn('map/cache construction', subject.SCOPE)

    def test_inputs_include_manifest_complete_sources_and_native_fixture(self):
        paths = subject.inputs()
        for path in (subject.MANIFEST, Path(subject.__file__), subject.PROOFS / 'native/main.rs', subject.publication.WORKING):
            self.assertIn(path, paths)
        for path in subject.PROOFS.rglob('*'):
            if path.is_file(): self.assertIn(path, paths)

    def test_native_relocation_changes_only_four_dependency_paths(self):
        files = subject.native_files()
        original = (subject.PROOFS / 'native/Cargo.toml').read_text()
        self.assertEqual(files['Cargo.toml'].decode().replace(str(subject.ROOT / 'cdk-rsx') + '/', '../../../../cdk-rsx/'), original)
        self.assertIn(b'cdk-rsx-store', files['Cargo.toml'])
        self.assertIn(b'cdk-rsx-collections', files['Cargo.toml'])
        self.assertIn('Cargo.lock', files)

    def test_default_all_runs_complete_native_both_body_controls_and_every_case(self):
        calls = []
        with tempfile.TemporaryDirectory() as name, patch.object(subject.kani, 'TEMP', Path(name)), \
             patch.object(subject.sys, 'argv', ['hylix_flush.py', 'all']), \
             patch.object(subject, 'native', side_effect=lambda: calls.append('native')), \
             patch.object(subject, 'body_control', side_effect=lambda selected=False: calls.append('selected-body-control' if selected else 'body-control')), \
             patch.object(subject, 'run', side_effect=lambda suite: calls.append(suite)):
            subject.main()
        self.assertEqual(calls, ['native', 'body-control', 'selected-body-control', 'flush',
                                 'effect-negative', 'neighbor-negative'])

    def test_dirty_checkout_refused_before_tool_or_native_execution(self):
        with patch.object(subject.run_receipt, 'checkout', side_effect=RuntimeError('dirty checkout')), patch.object(subject.kani.kani_install, 'capture') as capture:
            with self.assertRaisesRegex(RuntimeError, 'dirty checkout'):
                subject.run('flush')
            capture.assert_not_called()
        with patch.object(subject.run_receipt, 'checkout', side_effect=RuntimeError('dirty checkout')), patch.object(subject.native_witness, 'compiler_identity') as compiler:
            with self.assertRaisesRegex(RuntimeError, 'dirty checkout'):
                subject.native()
            compiler.assert_not_called()


if __name__ == '__main__':
    unittest.main()
