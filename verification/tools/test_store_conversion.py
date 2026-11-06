from pathlib import Path
from unittest.mock import patch
import copy
import tempfile
import tomllib
import unittest
import store_conversion as subject


class StoreConversionAdmission(unittest.TestCase):
    def setUp(self):
        self.enterContext(patch.dict(subject.kani.EXPECTED_HARNESSES))
        self.enterContext(patch.dict(subject.kani.NEGATIVE_CONTROLS))
        subject.register()

    def report(self, suite):
        manifest = tomllib.loads(subject.MANIFEST.read_text())
        key = 'store-conversion-' + suite
        rows = subject.kani.kani_obligations.required(key, subject.kani.EXPECTED_HARNESSES[key], manifest=manifest)
        negative = suite in subject.NEGATIVES
        results = []
        for name, items in rows.items():
            checks = [item.check() for item in items]
            if negative:
                next(row for row in checks if subject.NEGATIVES[suite] in row['description'])['status'] = 'Failure'
            results.append({'harness_id': name, 'status': 'Failure' if negative else 'Success', 'checks': checks})
        return {'tools': {'kani': subject.kani.PIN['version'], 'rustc': subject.kani.PIN['rustc_version'],
            'cbmc': subject.kani.PIN['cbmc_version'] + ' pinned'}, 'metadata': {'target': subject.kani.PIN['target']},
            'verification_results': {'summary': {'status': 'completed', 'executed': 1, 'total_harnesses': 1,
            'successful': 0 if negative else 1, 'failed': 1 if negative else 0}, 'results': results}}, manifest

    def test_actual_conversion_completion_and_cell_bodies_are_preserved(self):
        source, _ = subject.context()
        scope = (subject.STORE / 'scope.rs').read_text()
        for anchor in ('    fn convert<M: ModuleMemory, N: ModuleMemory>', 'fn finish(&self)',
                       'pub(crate) fn execute_write<R>', 'fn release<M: ModuleMemory>',
                       "impl<'s> Upgrade<'s>", "impl Drop for Active"):
            self.assertIn(subject.complete_item(scope, anchor), source)
        for anchor in ('#[repr(C)]\npub struct PhysicalCell<D: NyxusData, C: ModuleChildren>',
                       'impl<M: ModuleMemory> ModuleRef<M>'):
            self.assertIn(subject.complete_item((subject.STORE / 'lib.rs').read_text(), anchor), source)
        self.assertIn('unsafe { f(&mut *self.directory.as_ptr()) }', source)
        self.assertNotIn('struct Core {', source)

    def test_actual_empty_hylix_representation_and_finalizer_are_preserved(self):
        source, _ = subject.context()
        hylix = (subject.STORE / 'hylix.rs').read_text()
        for anchor in ('#[derive(Default)]\npub(crate) struct FrameRecords', 'struct FrameEntry {', 'trait BufferedValue {'):
            self.assertIn(subject.complete_item(hylix, anchor), source)
        self.assertIn(subject.complete_item(subject.complete_item(hylix, 'impl FrameRecords {'), 'pub(crate) fn finish(&self)'), source)
        self.assertIn('physical containment outside supplied conversion seam', source)
        self.assertNotIn('fn contains(_: std::ops::Range<usize>) -> bool { true }', source)

    def test_borrowed_completion_has_exact_statement_correspondence(self):
        source, _ = subject.context()
        actual = subject.complete_item((subject.STORE / 'scope.rs').read_text(), 'pub(crate) fn execute_write<R>')
        selected = subject.complete_item(source, 'pub(crate) fn selected_execute_write<R>')
        restored = selected.replace('pub(crate) fn selected_execute_write<R>', 'pub(crate) fn execute_write<R>')
        restored = restored.replace("    cx: &Context<'_>,", '    store: &Store,')
        restored = restored.replace('    cx.selected_retire_pending();', '    cx.finish();')
        restored = restored.replace('    let active = Active::enter(&cx)?;',
            '    let cx = Context::new(store, false);\n    let active = Active::enter(&cx)?;')
        self.assertEqual(restored, actual)
        support = (subject.PROOFS / 'kani/support.rs').read_text()
        self.assertIn('ManuallyDrop::new(scope::Context::fixture_new(store))', support)
        self.assertIn('scope::selected_execute_write(&cx, f)', support)
        selected_finish = subject.complete_item(source, '    fn selected_retire_pending(&self)')
        restored_finish = selected_finish.replace('    fn selected_retire_pending(&self)', '    fn finish(&self)')
        restored_finish = restored_finish[:-5] + '        self.records.finish().unwrap_or_else(|e| fatal(e));\n    }'
        actual_finish = subject.complete_item((subject.STORE / 'scope.rs').read_text(), '    fn finish(&self)')
        self.assertEqual(restored_finish, actual_finish)

    def test_resealed_actual_body_changes_are_rejected(self):
        for old, new in (('s.binding_epoch = binding_epoch;', 's.binding_epoch = 1;'),
                         ('p.destroy = release::<N>;', 'p.destroy = release::<M>;'),
                         ('    cx.selected_retire_pending();', '    // omitted pending retirement')):
            with self.subTest(old=old), tempfile.TemporaryDirectory() as name:
                output = Path(name)
                files, _ = subject.stage(output, 'detached')
                path = output / 'main.rs'
                original = path.read_text()
                selected = subject.complete_item(original, 'pub(crate) fn selected_execute_write<R>') if 'cx.selected' in old else original
                path.write_text(original.replace(selected, subject.replace_once(selected, old, new)))
                files['main.rs'] = subject.kani.sha(path)
                subject.run_receipt.verify_staged(output, files)
                with self.assertRaisesRegex(RuntimeError, 'exact selected source changed'):
                    subject.verify_stage(output, 'detached')

    def test_equal_content_staged_symlink_is_rejected(self):
        with tempfile.TemporaryDirectory() as name:
            output = Path(name)
            subject.stage(output, 'root')
            path = output / 'main.rs'
            original = output / 'original.rs'
            path.rename(original)
            path.symlink_to(original)
            with self.assertRaises(RuntimeError):
                subject.verify_stage(output, 'root')

    def test_complete_independent_obligation_inventory(self):
        for suite in subject.SUITES:
            report, manifest = self.report(suite)
            subject.validate_report(report, suite, int(suite in subject.NEGATIVES), manifest)
            for index, check in enumerate(report['verification_results']['results'][0]['checks']):
                for mutation in ('missing', 'unreachable', 'line'):
                    changed = copy.deepcopy(report)
                    checks = changed['verification_results']['results'][0]['checks']
                    if mutation == 'missing': checks.pop(index)
                    elif mutation == 'line': checks[index]['location']['line'] = '1'
                    elif check['status'] == 'Failure': continue
                    else: checks[index]['status'] = 'Unsatisfiable' if check['category'] == 'cover' else 'Unreachable'
                    with self.subTest(suite=suite, index=index, mutation=mutation), self.assertRaises(RuntimeError):
                        subject.validate_report(changed, suite, int(suite in subject.NEGATIVES), manifest)

    def test_semantic_negative_refuses_unrelated_safety_failure(self):
        for suite in subject.NEGATIVES:
            report, manifest = self.report(suite)
            report['verification_results']['results'][0]['checks'].append(
                {'category': 'pointer', 'status': 'Failure', 'description': 'invalid pointer'})
            with self.assertRaises(RuntimeError):
                subject.validate_report(report, suite, 1, manifest)

    def test_wrong_exit_and_incomplete_report_are_rejected(self):
        for suite in subject.SUITES:
            report, manifest = self.report(suite)
            with self.assertRaises(RuntimeError):
                subject.validate_report(report, suite, 0 if suite in subject.NEGATIVES else 1, manifest)
            report['verification_results']['summary']['status'] = 'incomplete'
            with self.assertRaises(RuntimeError):
                subject.validate_report(report, suite, int(suite in subject.NEGATIVES), manifest)

    def test_changed_proof_file_hash_is_rejected(self):
        report, manifest = self.report('root')
        manifest['files']['store-conversion/kani/positive.rs'] = '0' * 64
        with self.assertRaises(RuntimeError):
            subject.validate_report(report, 'root', 0, manifest)

    def test_reconsumption_checks_original_completion_and_artifact_seals(self):
        with tempfile.TemporaryDirectory() as name:
            output = Path(name)
            (output / 'report.json').write_text('original')
            subject.seal(output, {'kind': 'body'})
            seal = subject.kani.sha(output / 'completed.json')
            (output / 'report.json').write_text('changed')
            with self.assertRaisesRegex(RuntimeError, 'sealed output changed'):
                subject.reconsume(output, seal)
            with self.assertRaisesRegex(RuntimeError, 'completion seal changed'):
                subject.reconsume(output, '0' * 64)

    def test_all_runs_native_each_body_and_each_logical_case(self):
        calls = []
        with tempfile.TemporaryDirectory() as name, patch.object(subject.kani, 'TEMP', Path(name)), \
             patch.object(subject.sys, 'argv', ['store_conversion.py', 'all']), \
             patch.object(subject, 'native', side_effect=lambda: calls.append('native')), \
             patch.object(subject, 'embedding', side_effect=lambda: calls.append('embedding')), \
             patch.object(subject, 'body_control', side_effect=lambda kind: calls.append(kind)), \
             patch.object(subject, 'run', side_effect=lambda suite: calls.append(suite)):
            subject.main()
        self.assertEqual(calls, ['native', 'embedding', 'epoch', 'destructor', 'finish', *subject.SUITES])

    def test_native_embedding_restores_complete_frame_and_keeps_authored_assertions(self):
        source, _ = subject.embedding_source()
        authored = (subject.PROOFS / 'kani/positive.rs').read_text()
        self.assertEqual(source.count('let value: u8 = std::env::args().nth(2).unwrap().parse().unwrap();'), 2)
        self.assertEqual(source.count('scope::execute_write('), authored.count('fixture_write('))
        self.assertNotIn('kani::', source)
        for line in authored.splitlines():
            if 'assert!(' in line:
                self.assertIn(line, source)

    def test_native_negative_requires_designated_source_panic(self):
        line = next(index for index, row in enumerate((subject.PROOFS / 'native/main.rs').read_text().splitlines(), 1)
            if 'assert!(count(10) == 0,' in row)
        marker = subject.NATIVE_MODES['destructor-negative']
        with tempfile.TemporaryDirectory() as name:
            output = Path(name)
            (output / 'destructor-negative.stdout').write_text('')
            stderr = output / 'destructor-negative.stderr'
            stderr.write_text('thread main panicked at main.rs:' + str(line) + ':9:\n' + marker)
            subject.validate_native_observable(output, 'destructor-negative', marker)
            for changed in ('thread main panicked at main.rs:1:9:\n' + marker,
                            'thread main panicked at main.rs:' + str(line) + ':9:\nwrong cause'):
                stderr.write_text(changed)
                with self.assertRaises(RuntimeError):
                    subject.validate_native_observable(output, 'destructor-negative', marker)

    def test_dirty_checkout_precedes_tool_and_compiler_calls(self):
        for action in (subject.native, subject.embedding, lambda: subject.run('root'), lambda: subject.body_control('epoch')):
            with patch.object(subject.run_receipt, 'checkout', side_effect=RuntimeError('dirty checkout')), \
                 patch.object(subject.kani.kani_install, 'capture') as tool, \
                 patch.object(subject.native_witness, 'compiler_identity') as compiler:
                with self.assertRaisesRegex(RuntimeError, 'dirty checkout'):
                    action()
                tool.assert_not_called()
                compiler.assert_not_called()


if __name__ == '__main__':
    unittest.main()
