#!/usr/bin/env python3
"""Fail-closed result validation; synthetic source-derived fixtures, no solver."""
import copy
from contextlib import ExitStack, redirect_stderr, redirect_stdout
import io
import json
import os
from pathlib import Path
import tempfile
import tomllib
import unittest
from unittest.mock import patch

import kani
import kani_obligations as inventory


def check(category='assertion', status='Success', description='unrelated check'):
    return {'category': category, 'status': status, 'description': description}


def report(suite='equality'):
    negative = suite in kani.NEGATIVE_CONTROLS
    names = kani.EXPECTED_HARNESSES[suite]
    required = inventory.required(suite, names)
    results = []
    for name in sorted(names):
        checks = [item.check() for item in required[name]]
        if negative:
            for item in checks:
                if item['description'].strip('"') == kani.NEGATIVE_CONTROLS[suite]:
                    item['status'] = 'Failure'
        results.append({'harness_id': name, 'status': 'Failure' if negative else 'Success',
                        'checks': checks})
    return {
        'tools': {'kani': kani.PIN['version'], 'rustc': kani.PIN['rustc_version'],
                  'cbmc': kani.PIN['cbmc_version'] + ' (synthetic test fixture)'},
        'metadata': {'target': kani.PIN['target']},
        'verification_results': {
            'summary': {'status': 'completed', 'executed': len(names),
                        'total_harnesses': len(names), 'successful': 0 if negative else len(names),
                        'failed': len(names) if negative else 0},
            'results': results,
        },
    }


class ReportValidationTests(unittest.TestCase):
    def reject(self, value, suite='equality', exit_code=0):
        with self.assertRaises(RuntimeError):
            kani.validate_report(value, suite, exit_code)

    def test_every_registered_common_suite_accepts_exact_source_obligations(self):
        manifest = tomllib.loads(inventory.MANIFEST.read_text())
        for suite in sorted(set(kani.EXPECTED_HARNESSES) & set(manifest['suites'])):
            with self.subTest(suite=suite):
                value = report(suite)
                self.assertEqual(kani.validate_report(value, suite, int(suite in kani.NEGATIVE_CONTROLS)),
                                 value['verification_results']['summary'])

    def test_unregistered_function_contracts_cannot_qualify(self):
        self.reject(report(), 'contracts')

    def test_unregistered_suite_is_refused_before_any_solver_launch(self):
        with self.assertRaisesRegex(RuntimeError, 'no qualified source inventory'):
            kani.run('contracts', 1)

    def test_every_missing_harness_rejected_even_if_summary_adjusted(self):
        for suite in ('equality', 'buddy', 'buddy-bins', 'buddy-split', 'slab-links',
                      'slab-slots', 'buddy-coalesce-research'):
            original = report(suite)
            for index in range(len(original['verification_results']['results'])):
                with self.subTest(suite=suite, index=index):
                    value = copy.deepcopy(original)
                    section = value['verification_results']
                    section['results'].pop(index)
                    count = len(section['results'])
                    section['summary'].update(executed=count, total_harnesses=count, successful=count)
                    self.reject(value, suite)

    def test_each_negative_requires_its_designated_source_assertion(self):
        # Component registrations carry their own manifest. This fixture and
        # validator call deliberately exercise the common source inventory.
        manifest = tomllib.loads(inventory.MANIFEST.read_text())
        for suite in sorted(set(kani.NEGATIVE_CONTROLS) & set(manifest['suites'])):
            with self.subTest(suite=suite):
                value = report(suite)
                for item in value['verification_results']['results'][0]['checks']:
                    if item['status'] == 'Failure': item['description'] = 'unrelated failed assertion'
                self.reject(value, suite, 1)

    def test_common_negative_checks_tolerate_component_local_registration(self):
        external = 'component-local-inventory-regression'
        manifest = tomllib.loads(inventory.MANIFEST.read_text())
        expected = set(kani.NEGATIVE_CONTROLS) & set(manifest['suites'])
        with patch.dict(kani.NEGATIVE_CONTROLS, {external: 'local assertion'}), \
                patch(__name__ + '.report', wraps=report) as reported:
            self.test_each_negative_requires_its_designated_source_assertion()
        self.assertEqual({call.args[0] for call in reported.call_args_list}, expected)

    def test_missing_all_results_despite_success_summary(self):
        value = report()
        value['verification_results']['results'] = []
        self.reject(value)

    def test_unexpected_and_duplicate_harness_with_same_count(self):
        for duplicate in (False, True):
            value = report()
            results = value['verification_results']['results']
            results[1]['harness_id'] = results[0]['harness_id'] if duplicate else 'unrelated::proof'
            self.reject(value)

    def test_harness_timeout_or_unknown_status_despite_success_summary(self):
        for status in ('Timeout', 'Undetermined', 'Unknown', 'Failure'):
            value = report()
            value['verification_results']['results'][0]['status'] = status
            self.reject(value)

    def test_noncompletion_despite_success_counts(self):
        value = report()
        value['verification_results']['summary']['status'] = 'timed_out'
        self.reject(value)

    def test_every_required_cover_must_be_satisfied(self):
        for status in ('Unreachable', 'Unsatisfiable', 'Unknown', 'Success'):
            value = report()
            next(c for c in value['verification_results']['results'][0]['checks']
                 if c['category'] == 'cover')['status'] = status
            self.reject(value)

    def test_unreachable_ordinary_library_check_is_allowed(self):
        value = report()
        value['verification_results']['results'][0]['checks'].append(
            check('pointer_dereference', 'Unreachable', 'unreachable library branch'))
        kani.validate_report(value, 'equality', 0)

    def test_harness_needs_a_reachable_successful_assertion(self):
        value = report()
        for item in value['verification_results']['results'][0]['checks']:
            if item['category'] == 'assertion': item['status'] = 'Unreachable'
        self.reject(value)

    def test_one_unreachable_semantic_assertion_is_rejected_despite_other_successes(self):
        value = report()
        value['verification_results']['results'][0]['checks'][0]['status'] = 'Unreachable'
        self.reject(value)

    def test_negative_control_cannot_hide_unreachable_semantic_checks(self):
        value = report('buddy-bins-negative')
        next(item for item in value['verification_results']['results'][0]['checks']
             if item['category'] == 'assertion' and item['status'] == 'Success')['status'] = 'Unreachable'
        self.reject(value, 'buddy-bins-negative', 1)

    def test_ordinary_check_cannot_use_cover_status(self):
        value = report()
        value['verification_results']['results'][0]['checks'][0]['status'] = 'Satisfied'
        self.reject(value)

    def test_unknown_or_failed_property_status(self):
        for category in ('pointer_dereference', 'unwind', 'assertion'):
            for status in ('Unknown', 'Undetermined', 'Error', 'Failure'):
                value = report()
                value['verification_results']['results'][0]['checks'].append(check(category, status))
                self.reject(value)

    def test_positive_suite_process_failure_and_inconsistent_summary(self):
        self.reject(report(), exit_code=1)
        value = report()
        value['verification_results']['summary']['failed'] = 1
        self.reject(value)

    def test_negative_timeout_without_designated_assertion(self):
        value = report('negative')
        value['verification_results']['results'][0]['checks'] = [check()]
        self.reject(value, 'negative', 1)

    def test_negative_wrong_failure_category(self):
        value = report('negative')
        value['verification_results']['results'][0]['checks'][0]['category'] = 'unwind'
        self.reject(value, 'negative', 1)

    def test_negative_marker_substring_is_not_the_designated_assertion(self):
        value = report('negative')
        value['verification_results']['results'][0]['checks'][0]['description'] += ' unrelated'
        self.reject(value, 'negative', 1)

    def test_negative_marker_cannot_fail_at_another_source_location(self):
        value = report('negative')
        checks = value['verification_results']['results'][0]['checks']
        designated = next(item for item in checks if item['status'] == 'Failure')
        misplaced = copy.deepcopy(designated)
        designated['status'] = 'Success'
        misplaced['location']['file'] = '/compiler/foreign-assertion.rs'
        checks.append(misplaced)
        self.reject(value, 'negative', 1)

    def test_negative_additional_failure_or_unknown_property(self):
        for status in ('Failure', 'Unknown'):
            value = report('negative')
            value['verification_results']['results'][0]['checks'].append(check('pointer_dereference', status))
            self.reject(value, 'negative', 1)

    def test_negative_signal_termination_is_not_expected_failure(self):
        self.reject(report('negative'), 'negative', -9)

    def test_negative_summary_must_report_its_failed_harness(self):
        value = report('negative')
        value['verification_results']['summary'].update(successful=1, failed=0)
        self.reject(value, 'negative', 1)

    def test_deleted_replaced_and_duplicate_source_obligations(self):
        for suite in ('equality', 'buddy', 'slab-links', 'slab-slots'):
            original = report(suite)
            for category in ('assertion', 'cover'):
                for mutation in ('delete', 'replace', 'duplicate', 'wrong-file', 'wrong-line', 'wrong-column'):
                    with self.subTest(suite=suite, category=category, mutation=mutation):
                        value = copy.deepcopy(original)
                        checks = value['verification_results']['results'][0]['checks']
                        index = next(i for i, item in enumerate(checks) if item['category'] == category)
                        if mutation == 'delete': checks.pop(index)
                        elif mutation == 'replace': checks[index]['description'] = 'unrelated passing property'
                        elif mutation == 'duplicate': checks.append(copy.deepcopy(checks[index]))
                        else: checks[index]['location'][mutation[6:]] += '1'
                        self.reject(value, suite)

    def test_empty_checks_and_complete_cover_deletion(self):
        for remove_all in (False, True):
            value = report()
            result = value['verification_results']['results'][0]
            result['checks'] = [] if remove_all else [c for c in result['checks'] if c['category'] != 'cover']
            self.reject(value)

    def test_removed_helper_semantics_are_rejected(self):
        value = report('buddy')
        result = next(r for r in value['verification_results']['results']
                      if r['harness_id'].endswith('buddy_set_exact'))
        result['checks'] = [c for c in result['checks'] if not c['location']['file'].endswith('buddy_support.rs')]
        result['checks'].append(check())
        self.reject(value, 'buddy')

    def test_tool_or_target_mismatch_is_rejected(self):
        for section, field in (('tools', 'kani'), ('tools', 'rustc'), ('tools', 'cbmc'), ('metadata', 'target')):
            value = report()
            value[section][field] = 'wrong'
            self.reject(value)


class SourceInventoryTests(unittest.TestCase):
    def test_free_chain_assertion_required_only_for_reuse_wrapper(self):
        expected = inventory.normalized('assertion failed: base.add(link_offset).cast::<u16>().read() == NO_SLOT')
        required = inventory.required('slab-slots', kani.EXPECTED_HARNESSES['slab-slots'])
        for name, obligations in required.items():
            self.assertEqual(any(item.description == expected for item in obligations),
                             name.endswith('slab_reuse_heap'))

    def test_source_deletion_replacement_and_missing_file_require_manifest_review(self):
        filename = 'page-pool/kani/ceil32.rs'
        suite = 'ceil32'
        manifest = tomllib.loads(inventory.MANIFEST.read_text())
        original = (inventory.PROOFS / filename).read_text()
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            target = root / filename
            target.parent.mkdir(parents=True)
            for altered in ('', original.replace('assert!', 'debug_assert!', 1), original.replace('==', '!=', 1)):
                target.write_text(altered)
                with self.assertRaisesRegex(RuntimeError, 'changed without manifest review'):
                    inventory.required(suite, kani.EXPECTED_HARNESSES[suite], manifest=manifest, proof_root=root)
            target.unlink()
            with self.assertRaisesRegex(RuntimeError, 'missing reviewed source'):
                inventory.required(suite, kani.EXPECTED_HARNESSES[suite], manifest=manifest, proof_root=root)

    def test_lexer_ignores_comments_and_literals_and_tracks_exact_macro_sites(self):
        source = '// assert!(false);\nfn sample() {\n /* { /* nested */ } */\n assert!(true, "{ // message }");\n kani::cover!(true, "literal // witness");\n}\n'
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'sample.rs'
            path.write_text(source)
            found = inventory.source_obligations(path, 'sample')
            self.assertEqual([(item.line, item.column, item.category) for item in found],
                             [(4, 2, 'assertion'), (5, 2, 'cover')])
            inventory.validate([item.check() for item in found], found, 'sample')

    def test_unexpanded_macro_and_nonliteral_cover_are_refused(self):
        for body in ('macro_rules! hidden { () => { assert!(true); } } hidden!();',
                     'kani::cover!(true, label);'):
            with tempfile.TemporaryDirectory() as directory:
                path = Path(directory) / 'sample.rs'
                path.write_text('fn sample() {' + body + '}')
                with self.assertRaises(RuntimeError): inventory.source_obligations(path, 'sample')


class RunConsumptionTests(unittest.TestCase):
    def stage(self, directory, suite='ceil32', log='warning: unused import: `Example`\n'):
        output = Path(directory)
        (output / 'result.json').write_text(json.dumps(report(suite)))
        (output / 'run.log').write_text(log)
        return output

    def test_complete_report_with_benign_warning_passes(self):
        with tempfile.TemporaryDirectory() as directory:
            output = self.stage(directory)
            kani.validate_run(output, 'ceil32', 0,
                              expected_report_sha256=kani.sha(output / 'result.json'),
                              expected_log_sha256=kani.sha(output / 'run.log'))

    def test_component_manifest_uses_identical_source_obligation_gate(self):
        manifest = tomllib.loads(inventory.MANIFEST.read_text())
        with tempfile.TemporaryDirectory() as directory:
            output = self.stage(directory)
            self.assertEqual(kani.validate_run(output, 'ceil32', 0, manifest=manifest),
                             report('ceil32')['verification_results']['summary'])
            altered = copy.deepcopy(manifest)
            selector = next(iter(altered['suites']['ceil32'].values()))[0]
            filename, _ = selector.rsplit('::', 1)
            altered['files'][filename] = '0' * 64
            with self.assertRaisesRegex(RuntimeError, 'source obligations changed'):
                kani.validate_run(output, 'ceil32', 0, manifest=altered)
            missing = copy.deepcopy(manifest)
            del missing['suites']['ceil32']
            with self.assertRaisesRegex(RuntimeError, 'no qualified source inventory'):
                kani.validate_run(output, 'ceil32', 0, manifest=missing)
            value = report('ceil32')
            value['verification_results']['results'][0]['checks'].pop()
            with self.assertRaises(RuntimeError):
                kani.validate_report(value, 'ceil32', 0, manifest=manifest)

    def test_green_report_cannot_hide_known_backend_diagnostic(self):
        for message in ('warning: not enough arguments, inserting non-deterministic value\n',
                        'warning: not enough arguments,\n  inserting non-deterministic value\n'):
            with self.subTest(message=message), tempfile.TemporaryDirectory() as directory:
                output = self.stage(directory, log=message)
                with self.assertRaisesRegex(RuntimeError, 'backend argument warning'):
                    kani.validate_run(output, 'ceil32', 0)

    def test_designated_counterexample_cannot_hide_backend_warning(self):
        with tempfile.TemporaryDirectory() as directory:
            output = self.stage(directory, 'ceil32-negative',
                                'not enough arguments, inserting non-deterministic value')
            with self.assertRaisesRegex(RuntimeError, 'backend argument warning'):
                kani.validate_run(output, 'ceil32-negative', 1)

    def test_complete_positive_and_negative_reports_cannot_hide_fatal_diagnostics(self):
        fatal = (
            'error[E999]: unrelated compiler error\n',
            'error: unrelated backend error\n',
            'ERROR: independent backend failure\n',
            'fatal error: broken backend\n',
            'LLVM ERROR: broken module\n',
            'rustc-LLVM ERROR: broken module\n',
            'fatal runtime error: stack overflow\n',
            "thread 'rustc' has overflowed its stack\n",
            "  process didn't exit successfully: `x` (signal: 9, SIGKILL: kill)\n",
            'cbmc: error: independent parser failure\n',
            "thread 'rustc' panicked at backend.rs:1\n",
            'thread panicked at backend.rs:1\n',
            'panicked at backend.rs:1\n',
            'internal compiler error: broken query\n',
            'Segmentation fault (core dumped)\n',
            'terminate called after throwing an instance of backend_error\n',
            'Killed\n',
            '[ERROR backend] independent fatal failure\n',
            '\x1b[31merror[E999]: colored compiler error\x1b[0m\n',
            json.dumps({'$message_type': 'diagnostic', 'level': 'error', 'message': 'JSON compiler error'}) + '\n',
            *[json.dumps({'reason': 'compiler-message', 'message': {'level': level,
                         'message': 'Cargo compiler error'}}) + '\n'
              for level in ('error', 'fatal', 'ice', 'error: internal compiler error')],
        )
        for suite in ('ceil32', 'ceil32-negative'):
            for message in fatal:
                with self.subTest(suite=suite, fatal=message), tempfile.TemporaryDirectory() as directory:
                    output = self.stage(directory, suite, message)
                    with self.assertRaisesRegex(RuntimeError, 'Fatal'):
                        kani.validate_run(output, suite, int(suite.endswith('-negative')))

    def test_normal_warnings_and_symbolic_panic_descriptions_are_not_fatal(self):
        text = ('warning: unused import; error handling and panic text are ordinary here\n'
                'Check 1: std::panicking::assert_failed.assertion.1\n'
                ' - Description: "thread panicked at model.rs:1; error: modeled failure"\n')
        text += json.dumps({'reason': 'compiler-message', 'message': {'level': 'warning',
                   'message': 'panic/error words', 'children': [{'level': 'error'}]}}) + '\n'
        text += json.dumps({'reason': 'symbolic-property', 'message': {'level': 'error'}}) + '\n'
        for suite in ('ceil32', 'ceil32-negative'):
            with self.subTest(suite=suite), tempfile.TemporaryDirectory() as directory:
                presentation = 'VERIFICATION:- FAILED\nManual Harness Summary:\n' if suite.endswith('-negative') else 'VERIFICATION:- SUCCESSFUL\n'
                output = self.stage(directory, suite, text + presentation)
                kani.validate_run(output, suite, int(suite.endswith('-negative')))

    def test_missing_or_symlinked_report_and_log_rejected(self):
        for name in ('result.json', 'run.log'):
            for symlink in (False, True):
                with self.subTest(name=name, symlink=symlink), tempfile.TemporaryDirectory() as directory:
                    output = self.stage(directory)
                    path = output / name
                    alternate = output / ('alternate-' + name)
                    path.rename(alternate)
                    if symlink: path.symlink_to(alternate)
                    with self.assertRaisesRegex(RuntimeError, 'report/diagnostic log'):
                        kani.validate_run(output, 'ceil32', 0)

    def test_changed_report_or_diagnostics_refused_at_consumption(self):
        for name in ('result.json', 'run.log'):
            with self.subTest(name=name), tempfile.TemporaryDirectory() as directory:
                output = self.stage(directory)
                report_hash = kani.sha(output / 'result.json')
                log_hash = kani.sha(output / 'run.log')
                with (output / name).open('a') as changed: changed.write('\n')
                with self.assertRaisesRegex(RuntimeError, 'Changed producer'):
                    kani.validate_run(output, 'ceil32', 0,
                                      expected_report_sha256=report_hash, expected_log_sha256=log_hash)

    def test_research_never_gets_a_qualified_pass_label(self):
        for suite in ('contracts', 'page-pool', 'buddy-coalesce-research',
                      'slab-hinted-slots-research', 'stable-contracts-experimental',
                      'stable-bad-producer', 'stable-bad-consumer'):
            self.assertEqual(kani.result_status(suite), 'EXPERIMENTAL_UNQUALIFIED')
        self.assertEqual(kani.result_status('ceil32'), 'PASS')
        self.assertEqual(kani.result_status('ceil32-negative'), 'EXPECTED_COUNTEREXAMPLE')


class RunStagingIntegrityTests(unittest.TestCase):
    """A private synthetic launcher writes real admitted reports; no native tool runs."""
    def run_fixture(self, suite, mutation=None):
        with ExitStack() as stack:
            temp = Path(stack.enter_context(tempfile.TemporaryDirectory(dir=kani.TEMP)))
            launcher, installation = temp / 'launcher', temp / 'installation'
            launcher.mkdir()
            compiler = installation / 'toolchain/bin/rustc'
            compiler.parent.mkdir(parents=True)
            compiler.write_text('fixture compiler is never executed\n')
            private_compiler = temp / 'rustup/toolchains' / kani.PIN['rust_toolchain'] / 'bin/rustc'
            private_compiler.parent.mkdir(parents=True)
            private_compiler.write_text('fixture private pin\n')
            script = launcher / 'kani'
            script.write_text('#!/usr/bin/env python3\nfrom pathlib import Path\nimport json,sys\n'
                'output=Path(sys.argv[1]).parent\n'
                + (('path=output/' + repr(mutation.removeprefix('symlink:')) + '\n'
                    + ('replacement=output/"replacement"\npath.rename(replacement)\npath.symlink_to(replacement)\n'
                       if mutation.startswith('symlink:') else
                       'path.write_bytes(path.read_bytes()+b"\\n// changed during run\\n")\n'))
                   if mutation is not None else '')
                + '(output/"result.json").write_text(json.dumps(' + repr(report(suite)) + '))\n'
                + 'sys.exit(' + str(int(suite in kani.NEGATIVE_CONTROLS)) + ')\n')
            script.chmod(0o755)
            for name, value in (('TEMP', temp), ('LAUNCHER', launcher), ('KANI', installation)):
                stack.enter_context(patch.object(kani, name, value))
            stack.enter_context(patch.object(kani.kani_install, 'capture', return_value={'fixture': 'tool'}))
            stack.enter_context(patch.object(kani.kani_install, 'verify'))
            with redirect_stdout(io.StringIO()):
                record = kani.run(suite, 1)
            output = Path(record['output'])
            self.assertEqual(record['inputs_sha256'], kani.sha(output / 'inputs.json'))
            staged_names = {'main.rs', 'page_pool.rs' if suite == 'ceil32' else 'transient.rs'}
            self.assertEqual(set(record['staged_sha256']), staged_names)
            self.assertEqual(record['staged_sha256'], {name: kani.sha(output / name) for name in staged_names})
            metadata = json.loads((output / 'inputs.json').read_text())
            self.assertEqual(metadata['staged'], record['staged_sha256'])
            self.assertEqual(set(metadata), {'factory', 'sdk', 'sdkStatus', 'sources', 'toolIdentity',
                                             'staged', 'exactProductionPrefixBytes'})

    def test_common_page_and_allocator_producers_seal_complete_compilation_inputs(self):
        for suite in ('ceil32', 'buddy-ceil64'):
            with self.subTest(suite=suite): self.run_fixture(suite)

    def test_main_metadata_and_staged_body_changes_during_run_are_rejected(self):
        for suite in ('ceil32', 'buddy-ceil64'):
            body = 'page_pool.rs' if suite == 'ceil32' else 'transient.rs'
            for name in ('main.rs', 'inputs.json', body):
                with self.subTest(suite=suite, name=name), self.assertRaisesRegex(
                        RuntimeError, 'metadata changed during|compilation files changed during'):
                    self.run_fixture(suite, name)

    def test_equal_content_symlink_replacements_during_run_are_rejected(self):
        for suite in ('ceil32', 'buddy-ceil64'):
            body = 'page_pool.rs' if suite == 'ceil32' else 'transient.rs'
            for name in ('main.rs', 'inputs.json', body):
                with self.subTest(suite=suite, name=name), self.assertRaisesRegex(RuntimeError, 'symlinked'):
                    self.run_fixture(suite, 'symlink:' + name)


class FixedToolEnvironmentTests(unittest.TestCase):
    def test_required_home_overrides_ambient_selection_and_disables_installation(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            compiler = root / 'rustup/toolchains' / kani.PIN['rust_toolchain'] / 'bin/rustc'
            compiler.parent.mkdir(parents=True)
            compiler.write_text('never executed\n')
            installed = root / kani.PIN['home_dir'] / ('kani-' + kani.PIN['version'])
            with patch.object(kani, 'TEMP', root), patch.object(kani, 'KANI', installed), \
                 patch.dict(os.environ, {'KANI_HOME': '/untrusted', 'RUSTUP_HOME': '/untrusted',
                     'RUSTUP_AUTO_INSTALL': '1', 'RUSTC_WRAPPER': '/untrusted'}):
                env = kani.environment()
            self.assertEqual(env['KANI_HOME'], str(root / 'kani-fixed-home'))
            self.assertEqual(env['RUSTC'], str(installed / 'toolchain/bin/rustc'))
            self.assertEqual(env['CARGO'], str(installed / 'toolchain/bin/cargo'))
            self.assertEqual(env['RUSTUP_HOME'], str(root / 'rustup'))
            self.assertEqual(env['RUSTUP_AUTO_INSTALL'], '0')
            self.assertNotIn('RUSTC_WRAPPER', env)

    def test_setup_is_not_a_supported_command_and_cannot_install(self):
        self.assertFalse(hasattr(kani, 'setup'))
        with patch.object(kani.sys, 'argv', ['kani.py', 'setup']), \
             patch.object(kani.subprocess, 'run') as invoked, redirect_stderr(io.StringIO()):
            with self.assertRaises(SystemExit) as result:
                kani.main()
        self.assertEqual(result.exception.code, 2)
        invoked.assert_not_called()


if __name__ == '__main__':
    unittest.main()
