from unit_fixtures import synthetic_kani_environment
from pathlib import Path
from unittest.mock import patch
import copy
import contextlib
import hashlib
import io
import json
import os
import tempfile
import tomllib
import unittest
import store_completion as subject


class StoreCompletionAdmission(unittest.TestCase):
    def setUp(self):
        self.enterContext(patch.object(subject.kani, "environment", return_value=synthetic_kani_environment(subject.kani)))
        self.enterContext(patch.dict(subject.kani.EXPECTED_HARNESSES))
        self.enterContext(patch.dict(subject.kani.NEGATIVE_CONTROLS))
        subject.register()

    def test_complete_child_environments_exclude_ambient_cargo_and_loader_settings(self):
        expected = subject.recorded_environment()
        injected = {'PATH': '/unrecorded', 'CARGO_PROFILE_DEV_OPT_LEVEL': '3',
            'CARGO_BUILD_RUSTC_WRAPPER': '/unrecorded', 'LD_PRELOAD': '/unrecorded',
            'CREUSOT_FORCE': 'unrecorded', 'CARGO_REGISTRY_TOKEN': 'do-not-record'}
        with patch.dict(os.environ, injected):
            self.assertEqual(subject.recorded_environment(), expected)
        native = subject.native_fixed({'RUSTC': '/pinned/bin/rustc', **injected})
        self.assertEqual(native, subject.native_fixed({'RUSTC': '/pinned/bin/rustc',
            **injected, 'RUSTUP_TOOLCHAIN': 'unrecorded-unused-toolchain'}))
        self.assertEqual(native['PATH'], '/pinned/bin:/run/current-system/sw/bin:/usr/bin:/bin')
        for env in (expected, native):
            for key in injected.keys() - {'PATH'}:
                self.assertNotIn(key, env)
            self.assertEqual(env['RUSTUP_AUTO_INSTALL'], '0')
            self.assertEqual(env['LC_ALL'], 'C')

    def report(self, suite):
        manifest = tomllib.loads(subject.MANIFEST.read_text())
        key = 'store-completion-' + suite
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

    def test_exact_context_and_retained_provider_erasure(self):
        source,_=subject.context()
        original=(subject.STORE/'scope.rs').read_text()
        for anchor in ('pub(crate) fn execute_read<R>', 'impl Drop for Active {'):
            self.assertIn(subject.complete_item(original,anchor),source)
        backend=(subject.STORE/'backend.rs').read_text()
        for anchor in ('pub fn with_hylix<S:', 'fn hylix_read<R>', 'pub fn read<R>'):
            self.assertIn(subject.complete_item(backend,anchor),source)
        actual=subject.complete_item(source,'fn hylix(&self)')
        original=subject.complete_item(backend,'fn hylix(&self)')
        self.assertEqual(actual,original.replace('        #[cfg(not(target_family = "wasm"))]\n        {\n            &self.core.hylix\n        }\n','').replace('        #[cfg(target_family = "wasm")]\n',''))
        for file in ('drop.rs','dual.rs','read_context.rs','single.rs','borrowed.rs'):
            proof=(subject.PROOFS/'kani'/file).read_text()
            self.assertNotIn('ManuallyDrop',proof)
            self.assertNotIn('forget(',proof)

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
            files,_=subject.stage(output,'read-context')
            path=output/'main.rs';data=path.read_text()
            path.write_text(subject.replace_once(data,'            entries.swap_remove(index)',
                '            entries.remove(index)'))
            files['main.rs']=subject.kani.sha(path)
            subject.run_receipt.verify_staged(output,files)
            with self.assertRaisesRegex(RuntimeError,'exact selected source changed'):
                subject.verify_stage(output,'read-context')

    def test_identical_staged_symlink_rejects(self):
        with tempfile.TemporaryDirectory() as name:
            output = Path(name)
            subject.stage(output, 'read-context')
            path = output / 'main.rs'
            original = output / 'original.rs'
            path.rename(original)
            path.symlink_to(original)
            with self.assertRaises(RuntimeError): subject.verify_stage(output, 'read-context')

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
        suite = 'active-negative'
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
                subject.run('read-context')
            directory.assert_not_called()

    def test_body_and_erasure_controls_reconstruct_exact_mutations(self):
        for kind,(suite,old,new) in subject.CONTROLS.items():
            original=subject.staged(suite)[0]['main.rs'].decode()
            changed=subject.body_files(kind)['main.rs'].decode()
            self.assertEqual(changed,subject.replace_once(original,old,new))

    def test_auditor_rejects_resealed_profile_scope_and_summary_drift(self):
        suite = 'read-context'
        report, manifest = self.report(suite)
        checkout = {'factory': 'a', 'sdk': 's', 'factory_status': '', 'sdk_status': ''}
        with tempfile.TemporaryDirectory() as name:
            output = Path(name)
            staged, fragments = subject.stage(output, suite)
            inputs = {**checkout, 'sources': subject.snapshot(subject.sources()), 'staged': staged,
                'suite': suite, 'scope': subject.scope_for(suite), 'toolIdentity': {},
                'sourceFragments': [hashlib.sha256(item.encode()).hexdigest() for item in fragments],
                'manifest_sha256': subject.kani.sha(subject.MANIFEST), 'cwd':str(subject.ROOT),
                'command': subject.expected_command(output, suite), 'environment': subject.recorded_environment()}
            (output / 'run.log').write_text('')
            (output / 'result.json').write_text(json.dumps(report))
            (output / 'process.json').write_text(json.dumps({'command': inputs['command'], 'cwd':str(subject.ROOT), 'child_exit_code': 0}))
            metadata = {'kind': 'kani', 'child_exit_code': 0, 'status': 'PASS',
                'summary': report['verification_results']['summary']}

            def reseal(data, record):
                (output / 'inputs.json').write_text(json.dumps(data))
                (output / 'completed.json').unlink(missing_ok=True)
                return subject.seal(output, record)

            with patch.object(subject.run_receipt, 'checkout', return_value=checkout), \
                 patch.object(subject.kani.kani_install, 'verify'):
                subject.reconsume(output, reseal(inputs, metadata))
                for field, value in (('cwd','/wrong'), ('scope', 'broader scope'), ('sourceFragments', []),
                        ('manifest_sha256', '0' * 64), ('command', []), ('environment', {})):
                    with self.subTest(field=field):
                        bad = {**inputs, field: value}
                        with self.assertRaises(RuntimeError): subject.reconsume(output, reseal(bad, metadata))
                bad_summary = {**metadata, 'summary': {**metadata['summary'], 'failed': 1}}
                with self.assertRaisesRegex(RuntimeError, 'summary differs'):
                    subject.reconsume(output, reseal(inputs, bad_summary))

    def test_default_cohort_contains_every_declared_mode(self):
        with tempfile.TemporaryDirectory() as name, patch.object(subject.kani, 'TEMP', Path(name)), \
             patch.object(subject.sys, 'argv', ['store_completion.py', 'all']), \
             patch.object(subject, 'body_control', return_value=(Path(name), 'seal')) as body, \
             patch.object(subject,'native',return_value=(Path(name),'seal')) as native, \
             patch.object(subject, 'run', return_value=(Path(name), 'seal')) as run, \
             contextlib.redirect_stdout(io.StringIO()):
            subject.main()
            self.assertEqual([call.args[0] for call in run.call_args_list],
                [suite for suite in subject.SUITES if not suite.endswith('-research')])
            self.assertEqual([call.args[0] for call in body.call_args_list],list(subject.CONTROLS))
            native.assert_called_once()


    def test_native_erasure_and_exact_case_inventory(self):
        source,_=subject.native_source()
        self.assertNotIn('kani::',source)
        self.assertIn(subject.complete_item((subject.STORE/'scope.rs').read_text(),'pub(crate) fn execute_read<R>'),source)
        self.assertIn('query_completion(scalar, ordinary_error)',source)
        cases=subject.native_cases(Path('/original'))
        self.assertEqual(len(cases),12)
        self.assertEqual(len({row['name'] for row in cases}),12)
        self.assertTrue(all(row['child_exit_code']==0 and row['cwd']==str(subject.ROOT) for row in cases))

    def test_ordinary_profiles_retain_default_safety_and_caps(self):
        for suite in subject.SUITES:
            command=subject.expected_command(Path('/original'),suite)
            self.assertEqual(command[command.index('--harness-timeout')+1],'90s')
            self.assertNotIn('--no-undefined-function-checks',command)
            self.assertNotIn('--no-pointer-checks',command)
            self.assertEqual('--no-restrict-vtable' in command,suite=='vtable-research')
            self.assertEqual('restrict-vtable' in command,suite=='vtable-research')

if __name__ == '__main__': unittest.main()
