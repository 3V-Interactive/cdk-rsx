from unit_fixtures import synthetic_kani_environment
from pathlib import Path
from unittest.mock import patch
import copy
import contextlib
import io
import hashlib
import json
import tempfile
import tomllib
import unittest
import store_retirement as subject


class StoreRetirementAdmission(unittest.TestCase):
    def setUp(self):
        self.enterContext(patch.object(subject.kani, "environment", return_value=synthetic_kani_environment(subject.kani)))
        self.enterContext(patch.dict(subject.kani.EXPECTED_HARNESSES))
        self.enterContext(patch.dict(subject.kani.NEGATIVE_CONTROLS))
        subject.register()

    def report(self, suite):
        manifest = tomllib.loads(subject.MANIFEST.read_text())
        key = 'store-retirement-' + suite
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

    def test_actual_destructor_chain_and_pending_prefix_are_present(self):
        source, _ = subject.context()
        scope = (subject.STORE / 'scope.rs').read_text()
        for signature in ('fn release<M:', 'pub(crate) fn retiring<M:', 'pub(crate) fn detach<M:'):
            self.assertIn(subject.complete_item(scope, signature), source)
        finish = subject.complete_item(subject.complete_item(scope, "impl<'i> Context<'i>"), '    fn finish(&self)')
        finish = finish.replace('    fn finish(&self)', '    fn selected_retire_pending(&self)').replace(
            '        self.records.finish().unwrap_or_else(|e| fatal(e));\n', '')
        self.assertIn(finish, source)
        self.assertIn(subject.complete_item((subject.STORE / 'children.rs').read_text(),
            'impl<M: ModuleMemory> Drop for ChildSlot<M>'), source)
        self.assertNotIn('struct Core {', source)
        self.assertNotIn('kani::assume', source)

    def test_full_support_and_import_closure_is_bound(self):
        paths = set(subject.sources())
        for file in ('support.rs', 'allocator.rs', 'observations.rs', 'backend.rs'):
            self.assertIn(subject.lower.PROOFS / 'kani' / file, paths)
        for name in ('kani.py', 'kani_install.py', 'kani_obligations.py', 'store_children.py',
                     'store_conversion.py', 'provider_resource.py', 'run_receipt.py', 'store_retirement.py'):
            self.assertIn(subject.ROOT / 'verification/tools' / name, paths)
        self.assertEqual(set(tomllib.loads(subject.MANIFEST.read_text())['files']),
            {str(path.relative_to(subject.ROOT / 'verification/proofs')) for path in subject.PROOFS.rglob('*.rs')})

    def test_canonical_source_refuses_resealed_mutation_extra_file_and_symlink(self):
        with tempfile.TemporaryDirectory() as name:
            output = Path(name)
            subject.stage(output, 'step')
            original = (output / 'main.rs').read_bytes()
            (output / 'main.rs').write_bytes(subject.body_files()['main.rs'])
            with self.assertRaises(RuntimeError): subject.verify_stage(output, 'step')
            (output / 'main.rs').write_bytes(original)
            extra = output / 'extra.rs'; extra.write_text('// unreviewed source')
            with self.assertRaises(RuntimeError): subject.verify_stage(output, 'step')
            extra.unlink()
            actual = output / 'actual'; (output / 'main.rs').rename(actual)
            (output / 'main.rs').symlink_to(actual)
            with self.assertRaises(RuntimeError): subject.verify_stage(output, 'step')

    def test_every_authored_assertion_and_cover_is_required(self):
        for suite in subject.SUITES:
            report, manifest = self.report(suite)
            code = 1 if suite in subject.NEGATIVES else 0
            subject.validate_report(report, suite, code, manifest)
            checks = report['verification_results']['results'][0]['checks']
            for index in range(len(checks)):
                for mode in ('omit', 'unreachable'):
                    changed = copy.deepcopy(report)
                    rows = changed['verification_results']['results'][0]['checks']
                    if mode == 'omit': del rows[index]
                    else: rows[index]['status'] = 'Unreachable'
                    with self.assertRaises(RuntimeError): subject.validate_report(changed, suite, code, manifest)

    def test_semantic_negative_fails_only_at_exact_designated_assertion(self):
        report, manifest = self.report('step-negative')
        rows = report['verification_results']['results'][0]['checks']
        failed = next(row for row in rows if row['status'] == 'Failure')
        failed['location']['line'] = str(int(failed['location']['line']) + 1)
        with self.assertRaises(RuntimeError): subject.validate_report(report, 'step-negative', 1, manifest)

    def test_environment_has_fixed_complete_keys_and_strips_ambient_options(self):
        with patch.object(subject.kani, 'environment', return_value={'PATH': 'p', 'KANI_HOME': 'k', 'UNREVIEWED': 'x'}):
            environment = subject.selected_environment()
            self.assertNotIn('UNREVIEWED', environment)
            self.assertEqual(set(subject.recorded_environment()), set(subject.ENV_KEYS))
            self.assertIsNone(subject.recorded_environment()['RUSTC_WRAPPER'])
            self.assertEqual(environment['CARGO_NET_OFFLINE'], 'true')

    def test_find_bound_is_exactly_the_actual_single_pending_source_instance(self):
        for suite in ('converted-leaf-research',):
            name = subject.SUITES[suite][1]
            command = subject.expected_command(Path('/original'), suite)
            self.assertIn('proofs' + str(len(name)) + name + '00Es6_0EBX_.0:2', command[-1])
            self.assertIn('--harness-timeout', command)
            self.assertEqual(command[command.index('--harness-timeout') + 1], '90s')
            self.assertNotIn('--no-unwinding-assertions', command)

    def test_checkout_change_during_tool_authentication_refuses_before_stage(self):
        first = {'factory': 'a', 'sdk': 's', 'factory_status': '', 'sdk_status': ''}
        with patch.object(subject.run_receipt, 'checkout', side_effect=[first, {**first, 'factory': 'b'}]), \
             patch.object(subject.kani.kani_install, 'capture', return_value={}), \
             patch.object(subject, 'directory') as directory:
            with self.assertRaisesRegex(RuntimeError, 'checkout changed during authentication'):
                subject.run('step')
            directory.assert_not_called()

    def test_original_checkout_is_bound_across_staging_and_receipt_capture(self):
        original = {'factory': 'a', 'sdk': 's', 'factory_status': '', 'sdk_status': ''}
        for action in ('run', 'body'):
            with tempfile.TemporaryDirectory() as name, patch.object(subject.kani, 'TEMP', Path(name)), \
                 patch.object(subject.run_receipt, 'checkout', side_effect=[original, original, {**original, 'factory': 'b'}]), \
                 patch.object(subject.kani.kani_install, 'capture', return_value={}), \
                 patch.object(subject, 'selected_environment', return_value={}), \
                 patch.object(subject, 'recorded_environment', return_value={}), \
                 patch.object(subject.subprocess, 'run') as child:
                with self.assertRaisesRegex(RuntimeError, 'Recorded checkout identity/status differs'):
                    subject.run('step') if action == 'run' else subject.body_control()
                child.assert_not_called()

    def test_default_cohort_excludes_every_unqualified_conversion(self):
        with tempfile.TemporaryDirectory() as name, patch.object(subject.kani, 'TEMP', Path(name)), \
             patch.object(subject.sys, 'argv', ['store_retirement.py', 'all']), \
             patch.object(subject, 'body_control', return_value=(Path(name), 'seal')), \
             patch.object(subject, 'run', return_value=(Path(name), 'seal')) as run, \
             contextlib.redirect_stdout(io.StringIO()):
            subject.main()
            self.assertEqual([call.args[0] for call in run.call_args_list],
                ['step', 'drain', 'step-negative', 'drain-negative'])

    def test_audit_rejects_resealed_command_environment_scope_and_summary(self):
        suite = 'step'; report, manifest = self.report(suite)
        checkout = {'factory': 'a', 'sdk': 's', 'factory_status': '', 'sdk_status': ''}
        with tempfile.TemporaryDirectory() as name:
            output = Path(name); files, fragments = subject.stage(output, suite)
            inputs = {**checkout, 'sources': subject.snapshot(subject.sources()), 'staged': files,
                'suite': suite, 'scope': subject.SCOPE, 'toolIdentity': {}, 'cwd': str(subject.ROOT),
                'sourceFragments': [hashlib.sha256(item.encode()).hexdigest() for item in fragments],
                'manifest_sha256': subject.kani.sha(subject.MANIFEST), 'command': subject.expected_command(output, suite),
                'environment': subject.recorded_environment()}
            (output / 'run.log').write_text(''); (output / 'result.json').write_text(json.dumps(report))
            (output / 'process.json').write_text(json.dumps({'command': inputs['command'], 'child_exit_code': 0}))
            metadata = {'kind': 'kani', 'child_exit_code': 0, 'status': 'PASS',
                'summary': report['verification_results']['summary']}
            def reseal(data, record):
                (output / 'inputs.json').write_text(json.dumps(data)); (output / 'completed.json').unlink(missing_ok=True)
                return subject.seal(output, record)
            with patch.object(subject.run_receipt, 'checkout', return_value=checkout), \
                 patch.object(subject.kani.kani_install, 'verify'):
                subject.reconsume(output, reseal(inputs, metadata))
                for key, value in (('scope', 'broader'), ('command', []), ('environment', {}), ('cwd', '/other'),
                                   ('sourceFragments', []), ('manifest_sha256', 'x')):
                    with self.assertRaises(RuntimeError): subject.reconsume(output, reseal({**inputs, key: value}, metadata))
                with self.assertRaises(RuntimeError):
                    subject.reconsume(output, reseal(inputs, {**metadata, 'summary': {}}))


if __name__ == '__main__': unittest.main()
