from pathlib import Path
from unittest.mock import patch
import copy
import tempfile
import tomllib
import unittest
import store_frame as subject


class StoreFrameAdmission(unittest.TestCase):
    def setUp(self):
        self.enterContext(patch.dict(subject.kani.EXPECTED_HARNESSES))
        self.enterContext(patch.dict(subject.kani.NEGATIVE_CONTROLS))
        subject.register()

    def report(self, suite):
        manifest = tomllib.loads(subject.MANIFEST.read_text())
        rows = subject.kani.kani_obligations.required('store-frame-' + suite,
            subject.kani.EXPECTED_HARNESSES['store-frame-' + suite], manifest=manifest)
        negative = suite in subject.NEGATIVES
        results = []
        for name, items in rows.items():
            checks = [item.check() for item in items]
            if negative:
                next(row for row in checks if subject.NEGATIVES[suite][1] in row['description'])['status'] = 'Failure'
            results.append({'harness_id': name, 'status': 'Failure' if negative else 'Success', 'checks': checks})
        count = len(results)
        return {'tools': {'kani': subject.kani.PIN['version'], 'rustc': subject.kani.PIN['rustc_version'], 'cbmc': subject.kani.PIN['cbmc_version'] + ' pinned'},
            'metadata': {'target': subject.kani.PIN['target']}, 'verification_results': {'summary': {'status': 'completed', 'executed': count,
            'total_harnesses': count, 'successful': 0 if negative else count, 'failed': count if negative else 0}, 'results': results}}, manifest

    def test_staging_preserves_actual_typed_cell_and_guard_bodies(self):
        lib = subject.metadata.LIB.read_text()
        for suite in subject.SUITES:
            with tempfile.TemporaryDirectory() as name:
                output = Path(name)
                subject.stage(output, suite)
                subject.verify_stage(output, suite)
                text = (output / 'main.rs').read_text()
                for anchor in ('impl<M: ModuleMemory> ModuleRef<M>', "impl<T> Drop for DataMut<'_, T>",
                               '#[repr(C)]\npub struct PhysicalCell<D: NyxusData, C: ModuleChildren>'):
                    self.assertIn(subject.complete_item(lib, anchor), text)
                self.assertIn('with_exposed_provenance::<PhysicalModule<M>>', text)

    def test_resealed_actual_guard_or_epoch_body_is_refused(self):
        for anchor, old, new in (("impl<T> Drop for DataMut<'_, T>", 'self.cx.unloan();', 'self.cx.loan();'),
                                 ('pub(crate) fn resolve_bound(', 'slot.binding_epoch != binding_epoch', 'slot.binding_epoch == binding_epoch')):
            with self.subTest(anchor=anchor), tempfile.TemporaryDirectory() as name:
                output = Path(name)
                files, _ = subject.stage(output, 'controls')
                path = output / 'main.rs'
                source = path.read_text()
                item = subject.complete_item(source, anchor)
                path.write_text(source.replace(item, item.replace(old, new)))
                files['main.rs'] = subject.kani.sha(path)
                subject.run_receipt.verify_staged(output, files)
                with self.assertRaisesRegex(RuntimeError, 'exact selected source changed'):
                    subject.verify_stage(output, 'controls')

    def test_equal_byte_staged_symlink_is_refused(self):
        with tempfile.TemporaryDirectory() as name:
            output = Path(name)
            subject.stage(output, 'controls')
            path = output / 'main.rs'
            actual = output / 'actual.rs'
            path.rename(actual)
            path.symlink_to(actual)
            with self.assertRaises(RuntimeError):
                subject.verify_stage(output, 'controls')

    def test_every_authored_assertion_and_cover_is_mandatory(self):
        for suite in subject.SUITES:
            report, manifest = self.report(suite)
            subject.validate_report(report, suite, int(suite in subject.NEGATIVES), manifest)
            for i, row in enumerate(report['verification_results']['results']):
                for j in range(len(row['checks'])):
                    changed = copy.deepcopy(report)
                    changed['verification_results']['results'][i]['checks'].pop(j)
                    with self.subTest(suite=suite, harness=i, check=j), self.assertRaises(RuntimeError):
                        subject.validate_report(changed, suite, int(suite in subject.NEGATIVES), manifest)

    def test_unreachable_required_obligations_are_refused(self):
        for suite in ('controls', 'epoch'):
            report, manifest = self.report(suite)
            for i, row in enumerate(report['verification_results']['results']):
                for j, check in enumerate(row['checks']):
                    changed = copy.deepcopy(report)
                    changed['verification_results']['results'][i]['checks'][j]['status'] = 'Unsatisfiable' if check['category'] == 'cover' else 'Unreachable'
                    with self.subTest(suite=suite, harness=i, check=j), self.assertRaises(RuntimeError):
                        subject.validate_report(changed, suite, 0, manifest)

    def test_negative_requires_the_exact_authored_failure_and_no_safety_failure(self):
        for suite in subject.NEGATIVES:
            report, manifest = self.report(suite)
            changed = copy.deepcopy(report)
            next(check for check in changed['verification_results']['results'][0]['checks'] if check['status'] == 'Failure')['location']['line'] = '1'
            with self.assertRaises(RuntimeError):
                subject.validate_report(changed, suite, 1, manifest)
            changed = copy.deepcopy(report)
            changed['verification_results']['results'][0]['checks'].append({'category': 'pointer', 'status': 'Failure', 'description': 'invalid typed pointer'})
            with self.assertRaises(RuntimeError):
                subject.validate_report(changed, suite, 1, manifest)

    def test_real_core_frame_and_resource_types_are_canonical(self):
        text, _ = subject.context()
        backend = subject.metadata.BACKEND.read_text()
        scope = subject.metadata.SCOPE.read_text()
        hylix = subject.metadata.LIB.with_name('hylix.rs').read_text()
        for anchor in ('struct Core {', 'impl Drop for Core {', 'impl Default for Store {'):
            self.assertIn(subject.complete_item(backend, anchor), text)
        for anchor in ('impl Active {', 'impl Drop for Active {', 'pub(crate) fn execute_read<R>', 'pub(crate) fn execute_write<R>'):
            self.assertIn(subject.complete_item(scope, anchor), text)
        self.assertIn(subject.complete_item(hylix, '#[derive(Default)]\n' + 'pub(crate) struct FrameRecords'), text)
        self.assertNotIn('fixture_read_scope', text)
        self.assertNotIn('fn healthy(&self) -> Result<()> { Ok(()) }', text)
        self.assertNotIn('fn contains', text)

    def test_all_includes_native_two_body_and_every_logical_case(self):
        calls = []
        with tempfile.TemporaryDirectory() as name, patch.object(subject.kani, 'TEMP', Path(name)), \
             patch.object(subject.sys, 'argv', ['store_frame.py', 'all']), \
             patch.object(subject, 'native', side_effect=lambda: calls.append('native')), \
             patch.object(subject, 'body_control', side_effect=lambda kind: calls.append(kind)), \
             patch.object(subject, 'run', side_effect=lambda suite: calls.append(suite)):
            subject.main()
        self.assertEqual(calls, ['native', 'active', 'finish', *subject.SUITES])

    def test_dirty_checkout_rejects_before_any_tool_or_native_action(self):
        for action in (lambda: subject.run('controls'), subject.native):
            with patch.object(subject.run_receipt, 'checkout', side_effect=RuntimeError('dirty checkout')), \
                 patch.object(subject.kani.kani_install, 'capture') as tools, patch.object(subject.native_witness, 'compiler_identity') as compiler:
                with self.assertRaisesRegex(RuntimeError, 'dirty checkout'):
                    action()
                tools.assert_not_called()
                compiler.assert_not_called()


if __name__ == '__main__':
    unittest.main()
