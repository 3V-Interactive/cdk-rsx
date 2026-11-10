from unit_fixtures import synthetic_kani_environment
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
import ashroot_stable_rows as subject


class StableRowsAdmission(unittest.TestCase):
    def setUp(self):
        self.enterContext(patch.object(subject.kani, "environment", return_value=synthetic_kani_environment(subject.kani)))
        self.enterContext(patch.dict(subject.kani.EXPECTED_HARNESSES))
        self.enterContext(patch.dict(subject.kani.NEGATIVE_CONTROLS))
        subject.register()

    def report(self, suite):
        manifest = tomllib.loads(subject.MANIFEST.read_text())
        key = 'ashroot-stable-rows-' + suite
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

    def test_source_bodies_and_inverse_specializations(self):
        source,_=subject.context()
        impl=subject.complete_item(subject.STABLE.read_text(),'impl<R: HylixValue> RowStorage<Hylix> for R {')
        defaults=subject.complete_item(subject.BACKEND.read_text(),'pub trait RowStorage<E: Engine>')
        for name in ('get','put','remove','edit_with','remove_with'):
            original=subject.complete_item(impl if name in ('get','put','remove') else defaults,'    fn '+name)
            projected=subject.specialize(original,name)
            self.assertIn(projected,source);subject.verify_projection(projected,original,name)
            self.assertEqual(projected[projected.index('{'):].replace('AppError','crate::Error'),original[original.index('{'):])
        ownership=(subject.SDK/'cdk-rsx-collections/src/hylix/ownership.rs').read_text()
        for anchor in ('impl Drop for Owners {',"impl<T: HylixValue> Drop for Owned<'_, T> {"):
            self.assertIn(subject.complete_item(ownership,anchor),source)
        engine_context=(subject.SDK/'cdk-rsx-engine-hylix/src/context.rs').read_text()
        self.assertIn(engine_context,source)
        self.assertIn('must(with_storage(|storage| self.insert_in(storage, key, value)))',source)
        self.assertIn('Row::decode(&bytes).unwrap()', (subject.PROOFS/'kani/map_law.rs').read_text())

    def test_manifest_and_transitive_inputs_are_complete(self):
        data=subject.manifest();paths=set(subject.sources())
        for name in data['files']:self.assertIn(subject.ROOT/'verification/proofs'/name,paths)
        self.assertIn(subject.STABLE,paths);self.assertIn(subject.BACKEND,paths)
        self.assertIn(Path(subject.lower.__file__),paths)
        for suite in subject.SUITES:
            self.assertNotIn('kani::assume',subject.staged(suite)[0]['main.rs'].decode())

    def test_resealed_retirement_and_signature_mutations_reject_independently(self):
        for kind in ('body','erasure'):
            with self.subTest(kind=kind), tempfile.TemporaryDirectory() as name:
                output=Path(name);files=subject.body_files(kind)
                for path,value in files.items():(output/path).write_bytes(value)
                subject.run_receipt.verify_staged(output,{name:subject.kani.sha(output/name) for name in files})
                with self.assertRaises(RuntimeError):subject.check_control(output,kind)
                with self.assertRaises(RuntimeError):subject.verify_stage(output,'replace')

    def test_identical_staged_symlink_rejects(self):
        with tempfile.TemporaryDirectory() as name:
            output = Path(name)
            subject.stage(output, 'replace')
            path = output / 'main.rs'
            original = output / 'original.rs'
            path.rename(original)
            path.symlink_to(original)
            with self.assertRaises(RuntimeError): subject.verify_stage(output, 'replace')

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
        suite = 'snapshot-negative'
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
                subject.run('replace')
            directory.assert_not_called()

    def test_source_control_changes_only_designated_retirement(self):
        original=subject.staged('replace')[0]['main.rs'].decode()
        self.assertEqual(subject.body_files()['main.rs'].decode(),subject.replace_once(original,'cdk_rsx_collections::hylix::retire(old);','drop(old);'))
        self.assertIn('key: u16',subject.body_files('erasure')['main.rs'].decode())

    def test_auditor_rejects_resealed_profile_scope_and_summary_drift(self):
        suite = 'replace'
        report, manifest = self.report(suite)
        checkout = {'factory': 'a', 'sdk': 's', 'factory_status': '', 'sdk_status': ''}
        with tempfile.TemporaryDirectory() as name:
            output = Path(name)
            staged, fragments = subject.stage(output, suite)
            inputs = {**checkout, 'sources': subject.snapshot(subject.sources()), 'staged': staged,
                'suite': suite, 'scope': subject.scope_for(suite), 'toolIdentity': {},
                'sourceFragments': [hashlib.sha256(item.encode()).hexdigest() for item in fragments],
                'manifest_sha256': subject.kani.sha(subject.MANIFEST),
                'command': subject.expected_command(output, suite), 'environment': subject.recorded_environment(output)}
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
             patch.object(subject.sys, 'argv', ['ashroot_stable_rows.py', 'all']), \
             patch.object(subject, 'body_control', return_value=(Path(name), 'seal')) as body, \
             patch.object(subject, 'native', return_value=(Path(name), 'seal')) as native, \
             patch.object(subject, 'run', return_value=(Path(name), 'seal')) as run, \
             contextlib.redirect_stdout(io.StringIO()):
            subject.main()
            self.assertEqual([call.args[0] for call in run.call_args_list],
                [suite for suite in subject.SUITES if not suite.endswith('-research')])
            self.assertEqual([call.args[0] for call in body.call_args_list],['body','erasure'])
            native.assert_called_once()


if __name__ == '__main__': unittest.main()
