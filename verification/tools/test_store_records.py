from pathlib import Path
from unittest.mock import patch
import copy
import contextlib
import hashlib
import io
import json
import tempfile
import tomllib
import unittest
import store_records as subject


class StoreRecordsAdmission(unittest.TestCase):
    def setUp(self):
        self.enterContext(patch.dict(subject.kani.EXPECTED_HARNESSES))
        self.enterContext(patch.dict(subject.kani.NEGATIVE_CONTROLS))
        subject.register()

    def report(self, suite):
        manifest = tomllib.loads(subject.MANIFEST.read_text())
        key = 'store-records-' + suite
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

    def test_actual_cache_and_record_bodies_remain_complete(self):
        source, _ = subject.context()
        original = (subject.STORE/'hylix.rs').read_text()
        for anchor in ('impl FrameRecords {', 'impl<T: HylixValue> BufferedValue for Buffered<T>',
                       'impl<T: HylixValue> Record<T>', 'impl<T: HylixValue> Drop for Record<T>'):
            self.assertIn(subject.complete_item(original,anchor),source)
        self.assertIn('downcast_ref::<Buffered<T>>()',source)
        self.assertIn('.downcast::<Buffered<T>>()',source)
        self.assertNotIn('struct Core {',source)

    def test_selected_handoffs_have_exact_production_tails(self):
        source, _ = subject.context()
        original = (subject.STORE / 'hylix.rs').read_text()
        get = subject.complete_item(subject.complete_item(original, 'impl FrameRecords {'), 'fn get<T: HylixValue>')
        decoded = '        let value = with_storage_read(|storage| load(storage, block)).map_err(failure)?;\n'
        publication = subject.complete_item(source, 'fn selected_publish_decoded<')
        self.assertEqual(publication[publication.index('{') + 1:publication.rfind('}')].lstrip('\n'),
            get[get.index(decoded) + len(decoded):get.rfind('}')])
        cached = subject.complete_item(source, 'fn selected_cached<')
        prefix = get[get.index('{') + 1:get.index(decoded)]
        prefix = prefix.replace('return Ok(unsafe { &*pointer });', 'return Ok(Some(unsafe { &*pointer }));')
        self.assertEqual(cached[cached.index('{') + 1:cached.rfind('}')].lstrip('\n'), prefix + '        Ok(None)\n')
        flush = subject.complete_item(subject.complete_item(original, 'impl<T: HylixValue> BufferedValue for Buffered<T>'), 'fn flush(')
        projected = subject.complete_item(source, 'fn selected_flush_in(')
        self.assertEqual(projected.replace('fn selected_flush_in(&self, block: Block, storage: &mut dyn Storage)', 'fn flush(&self, block: Block)')
            .replace('storage.write(block, 0, bytes)', 'with_storage(|storage| storage.write(block, 0, bytes))'), flush)
        for anchor, origin, signature, projected_name in (
            ('impl<T: HylixValue> Record<T>', 'pub fn into_value(', 'pub fn into_value(self)', 'fn selected_into_value_in(self, storage: &mut dyn Storage)'),
            ('impl<T: HylixValue> Drop for Record<T>', 'fn drop(', 'fn drop(&mut self)', 'fn selected_retire_in(&mut self, storage: &mut dyn Storage)')):
            body = subject.complete_item(subject.complete_item(original, anchor), origin)
            projected = subject.complete_item(source, projected_name)
            restored = projected.replace(projected_name, signature).replace('(|storage: &mut dyn Storage| {', 'with_storage(|storage| {').replace('})(storage)', '})')
            self.assertEqual(restored, body)

    def test_source_snapshot_captures_helpers_and_codec(self):
        paths=set(subject.sources())
        self.assertIn(Path(subject.lower.__file__),paths)
        self.assertIn(subject.lower.PROOFS/'kani/carrier.rs',paths)
        self.assertIn(subject.SDK/'cdk-rsx-engine-hylix/src/codec.rs',paths)
        manifest=tomllib.loads(subject.MANIFEST.read_text())
        self.assertEqual(set(manifest['files']),{str(p.relative_to(subject.ROOT/'verification/proofs'))
            for p in (subject.PROOFS/'kani').glob('*.rs')})
        for path in (subject.PROOFS/'kani').glob('*.rs'):
            self.assertIn(path,paths)

    def test_resealed_cache_mutation_rejects(self):
        with tempfile.TemporaryDirectory() as name:
            output=Path(name)
            files,_=subject.stage(output,'pilot')
            path=output/'main.rs';data=path.read_text()
            path.write_text(subject.replace_once(data,'            entries.swap_remove(index)',
                '            entries.remove(index)'))
            files['main.rs']=subject.kani.sha(path)
            subject.run_receipt.verify_staged(output,files)
            with self.assertRaisesRegex(RuntimeError,'exact selected source changed'):
                subject.verify_stage(output,'pilot')

    def test_identical_staged_symlink_rejects(self):
        with tempfile.TemporaryDirectory() as name:
            output = Path(name)
            subject.stage(output, 'pilot')
            path = output / 'main.rs'
            original = output / 'original.rs'
            path.rename(original)
            path.symlink_to(original)
            with self.assertRaises(RuntimeError): subject.verify_stage(output, 'pilot')

    def test_every_authored_obligation_is_required_and_reachable(self):
        for suite in subject.SUITES:
            report, manifest = self.report(suite)
            code = 1 if suite in subject.NEGATIVES else 0
            subject.validate_report(report, suite, code, manifest)
            checks = report['verification_results']['results'][0]['checks']
            for index in range(len(checks)):
                omitted = copy.deepcopy(report)
                del omitted['verification_results']['results'][0]['checks'][index]
                with self.assertRaises(RuntimeError): subject.validate_report(omitted, suite, code, manifest)
                unreachable = copy.deepcopy(report)
                unreachable['verification_results']['results'][0]['checks'][index]['status'] = 'Unreachable'
                with self.assertRaises(RuntimeError): subject.validate_report(unreachable, suite, code, manifest)

    def test_negative_must_fail_at_exact_property(self):
        suite = 'move-negative'
        report, manifest = self.report(suite)
        check = next(row for row in report['verification_results']['results'][0]['checks'] if row['status'] == 'Failure')
        check['location']['line'] = str(int(check['location']['line']) + 1)
        with self.assertRaises(RuntimeError): subject.validate_report(report, suite, 1, manifest)

    def test_clean_checkout_identity_is_held_through_tool_authentication(self):
        first = {'factory': 'a', 'sdk': 's', 'factory_status': '', 'sdk_status': ''}
        changed = {**first, 'factory': 'b'}
        with patch.object(subject.run_receipt, 'checkout', side_effect=[first, changed]), \
             patch.object(subject.kani.kani_install, 'capture', return_value={}), \
             patch.object(subject, 'directory') as directory:
            with self.assertRaisesRegex(RuntimeError, 'checkout changed during authentication'):
                subject.run('pilot')
            directory.assert_not_called()

    def test_body_control_reconstructs_only_designated_flush_mutation(self):
        original = subject.staged('pilot')[0]['main.rs'].decode()
        changed = subject.body_files()['main.rs'].decode()
        self.assertEqual(changed, subject.replace_once(original,
            '                entry.value.flush(entry.block)?;', '                // mutation: cache flush omitted'))

    def test_auditor_rejects_resealed_profile_scope_and_summary_drift(self):
        suite = 'pilot'
        report, manifest = self.report(suite)
        checkout = {'factory': 'a', 'sdk': 's', 'factory_status': '', 'sdk_status': ''}
        with tempfile.TemporaryDirectory() as name:
            output = Path(name)
            staged, fragments = subject.stage(output, suite)
            inputs = {**checkout, 'sources': subject.snapshot(subject.sources()), 'staged': staged,
                'suite': suite, 'scope': subject.scope_for(suite), 'toolIdentity': {},
                'sourceFragments': [hashlib.sha256(item.encode()).hexdigest() for item in fragments],
                'manifest_sha256': subject.kani.sha(subject.MANIFEST),
                'command': subject.expected_command(output, suite), 'environment': subject.recorded_environment()}
            (output / 'run.log').write_text('')
            (output / 'result.json').write_text(json.dumps(report))
            (output / 'process.json').write_text(json.dumps({'command': inputs['command'], 'child_exit_code': 0}))
            metadata = {'kind': 'kani', 'child_exit_code': 0, 'status': 'PASS',
                'summary': report['verification_results']['summary']}

            def reseal(data, record):
                (output / 'inputs.json').write_text(json.dumps(data))
                (output / 'completed.json').unlink(missing_ok=True)
                return subject.seal(output, record)

            with patch.object(subject.run_receipt, 'checkout', return_value=checkout), \
                 patch.object(subject.kani.kani_install, 'verify'):
                subject.reconsume(output, reseal(inputs, metadata))
                for field, value in (('scope', 'broader scope'), ('sourceFragments', []),
                        ('manifest_sha256', '0' * 64), ('command', []), ('environment', {})):
                    with self.subTest(field=field):
                        bad = {**inputs, field: value}
                        with self.assertRaises(RuntimeError): subject.reconsume(output, reseal(bad, metadata))
                bad_summary = {**metadata, 'summary': {**metadata['summary'], 'failed': 1}}
                with self.assertRaisesRegex(RuntimeError, 'summary differs'):
                    subject.reconsume(output, reseal(inputs, bad_summary))

    def test_default_cohort_contains_every_declared_mode(self):
        with tempfile.TemporaryDirectory() as name, patch.object(subject.kani, 'TEMP', Path(name)), \
             patch.object(subject.sys, 'argv', ['store_records.py', 'all']), \
             patch.object(subject, 'body_control', return_value=(Path(name), 'seal')) as body, \
             patch.object(subject, 'run', return_value=(Path(name), 'seal')) as run, \
             contextlib.redirect_stdout(io.StringIO()):
            subject.main()
            self.assertEqual([call.args[0] for call in run.call_args_list],
                [suite for suite in subject.SUITES if not suite.endswith('-research')])
            body.assert_called_once()


if __name__ == '__main__': unittest.main()
