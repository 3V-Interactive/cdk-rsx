"""Planner source correspondence, complete obligations and fail-closed controls."""
import copy
from contextlib import ExitStack, redirect_stdout
import io
import json
from pathlib import Path
import subprocess
import tempfile
import tomllib
import unittest
from unittest.mock import patch

import ashroot_admit as admit
import ashroot_planner as planner
import creusot
import kani


def synthetic_report():
    required = planner.obligations('probe')
    return {'tools': {'kani': kani.PIN['version'], 'rustc': kani.PIN['rustc_version'],
                     'cbmc': kani.PIN['cbmc_version'] + ' (synthetic fixture)'},
            'metadata': {'target': kani.PIN['target']},
            'verification_results': {
                'summary': {'status': 'completed', 'executed': 1, 'total_harnesses': 1,
                            'successful': 1, 'failed': 0},
                'results': [{'harness_id': name, 'status': 'Success',
                             'checks': [item.check() for item in checks]}
                            for name, checks in required.items()]}}


def native_positive_log():
    return '\n'.join('test ' + name + ' ... ok' for name in sorted(planner.NATIVE_POSITIVES))


class PlannerCorrespondenceTests(unittest.TestCase):
    def test_kani_and_native_stage_complete_unmodified_planner_and_exact_types(self):
        original = (planner.ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-ashroot/src/planner.rs').read_bytes()
        lib = (planner.ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-ashroot/src/lib.rs').read_text()
        for stage in (lambda output: planner.stage(output, 'probe'), planner.native_stage):
            with tempfile.TemporaryDirectory() as folder:
                output = Path(folder)
                staged = stage(output)
                self.assertEqual((output / 'planner.rs').read_bytes(), original)
                self.assertEqual(staged, {name: kani.sha(output / name) for name in staged})
                context = (output / 'context.rs').read_text()
                for signature in ('pub enum Error {', 'pub enum DeleteRule {',
                                  'pub struct Limits {', 'pub struct RowId<K> {'):
                    self.assertIn(planner.declaration(lib, signature), context)

    def test_context_rejects_missing_duplicate_or_detached_declaration(self):
        original = (planner.ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-ashroot/src/lib.rs').read_text()
        for signature in ('pub enum Error {', 'pub enum DeleteRule {',
                          'pub struct Limits {', 'pub struct RowId<K> {'):
            for source in (original.replace(signature, signature.replace('pub ', ''), 1),
                           original + '\n' + planner.declaration(original, signature),
                           original.replace(signature, '\n' + signature, 1)):
                with self.subTest(signature=signature), self.assertRaises(RuntimeError):
                    planner.context(source)

    def test_deductive_bodies_erase_to_complete_actual_bodies(self):
        actual = (planner.ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-ashroot/src/planner.rs').read_text()
        for control in (None, 'semantic', 'erasure', 'client-semantic'):
            with tempfile.TemporaryDirectory() as folder:
                output = Path(folder)
                admit.stage(output, control)
                checked = (output / 'src/proof.rs').read_text()
                for name in ('charge', 'admit'):
                    original_body = creusot.function_body(actual, name)
                    checked_body = creusot.function_body(checked, name + '_checked').replace('charge_checked(', 'charge(')
                    if name == 'admit' and control == 'erasure':
                        self.assertNotEqual(original_body, checked_body)
                        self.assertEqual(checked_body.count('rows.push(row);'), 2)
                    else:
                        self.assertEqual(original_body, checked_body)
                self.assertNotIn('super::admit(', checked)
                self.assertNotIn('super::charge(', checked)

    def test_erasure_target_full_items_allow_only_the_recorded_bounds_and_attributes(self):
        actual = (planner.ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-ashroot/src/planner.rs').read_text()
        targets = '\n'.join('#[trusted]\n' + planner.item(actual, signature)
                            for signature in ('fn charge(', 'fn admit<K: Copy + Ord>('))
        targets = targets.replace('K: Copy + Ord', admit.KEY_BOUNDS)
        admit.audit_targets(actual, targets)
        for changed in (targets.replace('rows.push(row);', 'rows.push(row); rows.push(row);'),
                        targets.replace('extra: usize', 'extra: u64'),
                        targets.replace('#[trusted]', '#[trusted]\n#[allow(dead_code)]', 1),
                        targets.replace('DeepModelTy: OrdLogic', 'DeepModelTy: Clone')):
            with self.subTest(changed=changed), self.assertRaises(RuntimeError):
                admit.audit_targets(actual, changed)

    def test_checked_client_cannot_import_call_or_alias_unchecked_targets_or_assumptions(self):
        for source in ('fn bad() { admit(row); }', 'use super::charge as hidden;',
                       'fn bad() { let hidden = super::admit; }', '#[trusted] fn bad() {}',
                       'fn bad() { Ghost::conjure() }'):
            with self.subTest(source=source), self.assertRaises(RuntimeError):
                admit.audit_checked(source)

    def test_exact_source_obligation_inventory_cannot_drop_or_hide_assertions_and_cover(self):
        original = synthetic_report()
        planner.validate_report(original, 'probe', 0)
        checks = original['verification_results']['results'][0]['checks']
        self.assertEqual(len(checks), 3)
        for index in range(len(checks)):
            for mutation in ('missing', 'duplicate', 'unreachable', 'wrong location', 'wrong description'):
                value = copy.deepcopy(original)
                items = value['verification_results']['results'][0]['checks']
                if mutation == 'missing': items.pop(index)
                elif mutation == 'duplicate': items.append(copy.deepcopy(items[index]))
                elif mutation == 'unreachable': items[index]['status'] = 'Unreachable'
                elif mutation == 'wrong location': items[index]['location']['line'] = '9999'
                else: items[index]['description'] = 'unrelated'
                with self.subTest(index=index, mutation=mutation), self.assertRaises(RuntimeError):
                    planner.validate_report(value, 'probe', 0)

    def test_unqualified_timeout_and_wrong_tool_or_target_cannot_become_pass(self):
        for mutation in ('timeout', 'empty checks', 'wrong target', 'wrong tool', 'wrong exit'):
            value = synthetic_report()
            if mutation == 'timeout': value['verification_results']['results'][0]['status'] = 'Failure'
            if mutation == 'empty checks': value['verification_results']['results'][0]['checks'] = []
            if mutation == 'wrong target': value['metadata']['target'] = 'wasm32-unknown-unknown'
            if mutation == 'wrong tool': value['tools']['kani'] = 'unreviewed'
            with self.subTest(mutation=mutation), self.assertRaises(RuntimeError):
                planner.validate_report(value, 'probe', 1 if mutation == 'wrong exit' else 0)

    def test_original_derived_goals_are_explicitly_separate(self):
        original = tomllib.loads((admit.PROOFS / 'original_goals.toml').read_text())['original_source_goals']
        self.assertEqual(len(original), 22)
        self.assertFalse(any(name.startswith('proof/') for name in original))
        self.assertEqual(set(admit.EXPECTED), {'admit_checked/proof.json', 'charge_checked/proof.json',
                                             'admit_two_owned/proof.json'})
        for path in planner.PROOFS.glob('*.rs'):
            if path.name in ('probe.rs', 'support.rs'):
                manifest = tomllib.loads(planner.MANIFEST.read_text())
                self.assertEqual(manifest['files'][path.name], kani.sha(path))


class NativeAdmissionTests(unittest.TestCase):
    def test_native_missing_duplicate_failed_or_extra_test_is_rejected(self):
        original = native_positive_log()
        planner.validate_native(original, 0)
        lines = original.splitlines()
        for value, code in ((('\n'.join(lines[1:])), 0), (original + '\n' + lines[0], 0),
                            (original.replace(' ... ok', ' ... FAILED', 1), 0),
                            (original + '\ntest native::unregistered ... ok', 0), (original, 101)):
            with self.assertRaises(RuntimeError): planner.validate_native(value, code)

    def test_each_native_negative_demands_only_its_designated_failure(self):
        for control, (name, message) in planner.NATIVE_NEGATIVES.items():
            original = 'test native::' + name + ' ... FAILED\nthread test panicked at native.rs:42\n' + message
            planner.validate_native(original, 101, control)
            for value, code in ((original, 0), (original.replace(message, 'unrelated'), 101),
                                (original + '\nthread other panicked at source.rs:1', 101),
                                (original + '\nerror: compiler failed', 101),
                                (original.replace('FAILED', 'ok'), 101)):
                with self.subTest(control=control), self.assertRaises(RuntimeError):
                    planner.validate_native(value, code, control)

    def test_actual_runner_rechecks_receipt_staging_checkout_and_compiler(self):
        # Mocked processes are validator regression fixtures, never proof results.
        for mutation in (None, 'metadata', 'staging', 'symlink', 'checkout', 'compiler', 'binary'):
            with self.subTest(mutation=mutation), tempfile.TemporaryDirectory() as folder, ExitStack() as stack:
                temp = Path(folder)
                compiler = temp / 'rustc'
                compiler.write_text('immutable compiler fixture')
                identity = {'factory': 'factory-a', 'sdk': 'sdk-a', 'factory_status': '', 'sdk_status': ''}
                changed = False

                def checkout(root):
                    return {**identity, 'factory': 'factory-b'} if changed and mutation == 'checkout' else identity

                def process(command, **kwargs):
                    nonlocal changed
                    command = list(map(str, command))
                    if '-o' in command:
                        Path(command[command.index('-o') + 1]).write_text('native executable fixture')
                        return subprocess.CompletedProcess(command, 0, '')
                    if '--list' in command:
                        names = planner.NATIVE_POSITIVES | {'native::' + value[0] for value in planner.NATIVE_NEGATIVES.values()}
                        return subprocess.CompletedProcess(command, 0, '\n'.join(name + ': test' for name in sorted(names)))
                    output = Path(kwargs['cwd'])
                    changed = True
                    if mutation == 'metadata': (output / 'inputs.json').write_text('{}')
                    if mutation == 'staging': (output / 'planner.rs').write_text('rewritten planner')
                    if mutation == 'symlink':
                        (output / 'planner.rs').unlink()
                        (output / 'planner.rs').symlink_to(planner.ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-ashroot/src/planner.rs')
                    if mutation == 'compiler': compiler.write_text('changed compiler')
                    if mutation == 'binary': Path(command[0]).write_text('changed executable')
                    return subprocess.CompletedProcess(command, 0, native_positive_log())

                stack.enter_context(patch.object(kani, 'TEMP', temp))
                stack.enter_context(patch.object(kani, 'environment', return_value={}))
                stack.enter_context(patch.object(planner.equality_bridge, 'production_compiler', return_value=compiler))
                stack.enter_context(patch.object(planner.run_receipt, 'checkout', side_effect=checkout))
                stack.enter_context(patch.object(planner.subprocess, 'check_output', return_value=planner.equality_bridge.VERSIONS['production']))
                stack.enter_context(patch.object(planner.subprocess, 'run', side_effect=process))
                stack.enter_context(redirect_stdout(io.StringIO()))
                if mutation is None:
                    planner.native_run()
                else:
                    with self.assertRaises(RuntimeError): planner.native_run()


if __name__ == '__main__':
    unittest.main()
