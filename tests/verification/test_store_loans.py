from pathlib import Path
from unittest.mock import patch
import copy
import tempfile
import tomllib
import unittest
import store_loans as subject


class StoreLoanAdmission(unittest.TestCase):
    def setUp(self):
        self.enterContext(patch.dict(subject.kani.EXPECTED_HARNESSES))
        self.enterContext(patch.dict(subject.kani.NEGATIVE_CONTROLS))
        subject.register()

    def report(self, suite):
        manifest = tomllib.loads(subject.MANIFEST.read_text())
        rows = subject.kani.kani_obligations.required('store-loans-' + suite,
            subject.kani.EXPECTED_HARNESSES['store-loans-' + suite], manifest=manifest)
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
                files, _ = subject.stage(output, 'guards')
                path = output / 'main.rs'
                source = path.read_text()
                item = subject.complete_item(source, anchor)
                path.write_text(source.replace(item, item.replace(old, new)))
                files['main.rs'] = subject.kani.sha(path)
                subject.run_receipt.verify_staged(output, files)
                with self.assertRaisesRegex(RuntimeError, 'exact selected source changed'):
                    subject.verify_stage(output, 'guards')

    def test_equal_byte_staged_symlink_is_refused(self):
        with tempfile.TemporaryDirectory() as name:
            output = Path(name)
            subject.stage(output, 'guards')
            path = output / 'main.rs'
            actual = output / 'actual.rs'
            path.rename(actual)
            path.symlink_to(actual)
            with self.assertRaises(RuntimeError):
                subject.verify_stage(output, 'guards')

    def test_every_authored_assertion_cover_and_carrier_premise_is_mandatory(self):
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
        for suite in ('bind', 'guards', 'epoch'):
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

    def test_bind_has_only_the_two_declared_dependency_seams(self):
        source, _ = subject.context()
        original = subject.complete_item(subject.metadata.BACKEND.read_text(), 'pub(crate) fn bind<M: ModuleMemory>')
        selected = subject.complete_item(source, 'fn selected_bind<M: ModuleMemory>')
        body = selected[selected.index('{') + 1:selected.rfind('}')]
        restored = body.replace('let slot = admitted_slot?;', 'let slot = self.slot(id)?;').replace('!contains(', '!cdk_rsx_engine_nyxus::contains(')
        self.assertEqual(restored, original[original.index('{') + 1:original.rfind('}')])
        self.assertNotIn('with_exposed_provenance', selected)

    def test_supplied_resource_is_typed_and_read_only_scope_cannot_be_forged(self):
        support = (subject.PROOFS / 'kani/support.rs').read_text()
        carrier = (subject.PROOFS / 'kani/carrier.rs').read_text()
        self.assertIn('Box::new(PhysicalModule::<M>', support)
        self.assertIn('Box::from_raw(self.pointer)', support)
        self.assertNotIn('Box::new([', support)
        self.assertIn('assert!(!self.read_only', carrier)
        self.assertIn('assert!(self.read_only', carrier)
        for suite in ('guards', 'epoch', *subject.NEGATIVES):
            report, _ = self.report(suite)
            for row in report['verification_results']['results']:
                self.assertTrue(any('fixture' in check['description'] for check in row['checks']))

    def test_actual_product_feature_declaration_is_pinned(self):
        source = (subject.PROOFS / 'kani/full_sdk_gate.rs').read_text()
        self.assertEqual(source.splitlines()[0], subject.FEATURE)
        self.assertEqual(subject.metadata.LIB.read_text().splitlines().count(subject.FEATURE), 1)

    def test_all_includes_feature_native_both_body_and_every_logical_case(self):
        calls = []
        with tempfile.TemporaryDirectory() as name, patch.object(subject.kani, 'TEMP', Path(name)), \
             patch.object(subject.sys, 'argv', ['store_loans.py', 'all']), \
             patch.object(subject, 'feature_gate', side_effect=lambda: calls.append('feature-gate')), \
             patch.object(subject, 'native', side_effect=lambda: calls.append('native')), \
             patch.object(subject, 'body_control', side_effect=lambda kind: calls.append(kind)), \
             patch.object(subject, 'run', side_effect=lambda suite: calls.append(suite)):
            subject.main()
        self.assertEqual(calls, ['feature-gate', 'native', 'drop', 'resolve', *subject.SUITES])

    def test_dirty_checkout_rejects_before_any_tool_or_native_action(self):
        for action in (lambda: subject.run('guards'), subject.feature_gate, subject.native):
            with patch.object(subject.run_receipt, 'checkout', side_effect=RuntimeError('dirty checkout')), \
                 patch.object(subject.kani.kani_install, 'capture') as tools, patch.object(subject.native_witness, 'compiler_identity') as compiler:
                with self.assertRaisesRegex(RuntimeError, 'dirty checkout'):
                    action()
                tools.assert_not_called()
                compiler.assert_not_called()


if __name__ == '__main__':
    unittest.main()
