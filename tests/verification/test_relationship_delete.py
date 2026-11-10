"""Synthetic admission regressions; no compiler, prover or native execution.

Readiness, compiler and dependency fixtures are explicit. Physical stage and
private SDK checks still run their production implementation on temporary files.
"""
import copy
from contextlib import ExitStack
import hashlib
import json
import os
from pathlib import Path
import tempfile
import tomllib
import unittest
from unittest.mock import patch

import relationship_delete as lane


IDENTITY = {'factory': 'test-factory', 'sdk': 'test-sdk',
            'factory_status': '', 'sdk_status': ''}
CACHE_VERSION = b'v4@why3.1.8.2+git\n'
CACHE_SHA = '580526beb5e81e6ab04dfe926e79d13ababb97d8fa9e5eea680a1cfdfc01bb7b'


def write(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(value if isinstance(value, bytes) else value.encode())


def dump(path, value):
    write(path, json.dumps(value, indent=2) + '\n')


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def report(suite):
    lane.register()
    manifest = tomllib.loads(lane.MANIFEST.read_text())
    required = lane.kani.kani_obligations.required('relationship-delete-' + suite,
        lane.kani.EXPECTED_HARNESSES['relationship-delete-' + suite], manifest=manifest)
    negative = suite in lane.NEGATIVES
    rows = []
    for name, obligations in required.items():
        checks = [item.check() for item in obligations]
        if negative:
            marker = lane.kani.kani_obligations.normalized(json.dumps(lane.NEGATIVES[suite]))
            [check for check, item in zip(checks, obligations)
             if item.description == marker][0]['status'] = 'Failure'
        rows.append({'harness_id': name, 'status': 'Failure' if negative else 'Success', 'checks': checks})
    return {'tools': {'kani': lane.kani.PIN['version'], 'rustc': lane.kani.PIN['rustc_version'],
                      'cbmc': lane.kani.PIN['cbmc_version'] + ' (synthetic)'},
            'metadata': {'target': lane.kani.PIN['target']},
            'verification_results': {'summary': {'status': 'completed', 'executed': len(rows),
                'total_harnesses': len(rows), 'successful': 0 if negative else len(rows),
                'failed': len(rows) if negative else 0}, 'results': rows}}


class AdmissionTests(unittest.TestCase):
    def setUp(self):
        temporary = Path(__file__).resolve().parents[2] / 'verification/tmp'
        temporary.mkdir(exist_ok=True)
        self.folder = tempfile.TemporaryDirectory(prefix='relationship-unit-', dir=temporary)
        self.addCleanup(self.folder.cleanup)
        self.temp = Path(self.folder.name)
        self.stack = ExitStack()
        self.addCleanup(self.stack.close)
        self.stack.enter_context(patch.object(lane.kani, 'TEMP', self.temp / 'private'))
        self.stack.enter_context(patch.object(lane.kani, 'environment', return_value={}))
        self.stack.enter_context(patch.object(lane.subprocess, 'run',
            side_effect=AssertionError('unit tests must not execute a compiler, prover or native child')))

    def mock(self, obj, name, **kwargs):
        return self.stack.enter_context(patch.object(obj, name, **kwargs))

    def project(self, files, name='stage'):
        output = self.temp / name
        output.mkdir()
        for name, data in files.items():
            write(output / name, data)
        return output

    def kani_fixture(self, suite='grouped'):
        output = self.project(lane.staged(suite)[0])
        _, fragments = lane.staged(suite)
        self.mock(lane.run_receipt, 'checkout', return_value=IDENTITY)
        self.mock(lane, 'sources', return_value=[])
        self.mock(lane.kani.kani_install, 'verify')
        data = {**IDENTITY, 'sources': {}, 'suite': suite, 'scope': lane.SCOPES[suite],
                'fragments': [hashlib.sha256(f.encode()).hexdigest() for f in fragments],
                'manifest_sha256': sha(lane.MANIFEST), 'tools': {'synthetic': 'tool'},
                'command': lane.command(output, suite), 'cwd': str(lane.ROOT),
                'environment': lane.environment(output), 'execution_profile': lane.profile(suite)}
        value = report(suite)
        code = 1 if suite in lane.NEGATIVES else 0
        dump(output / 'result.json', value)
        write(output / 'run.log', 'synthetic admission fixture\n')
        dump(output / 'process.json', {'command': data['command'], 'cwd': data['cwd'], 'child_exit_code': code})
        record = {'kind': 'kani', 'suite': suite, 'status': lane.kani.result_status('relationship-delete-' + suite),
                  'child_exit_code': code, 'summary': lane.validate(value, suite, code)}
        return output, data, record

    def reseal(self, output, data, record):
        dump(output / 'inputs.json', data)
        (output / 'completed.json').unlink(missing_ok=True)
        return lane.seal(output, record)

    def test_selected_callback_and_filter_inverse_recover_original_source(self):
        staged, fragments = lane.selected()
        actual = lane.PLANNER.read_text()
        plan = lane.complete_item(actual, 'pub fn plan<K: Copy + Ord>(')
        callback = lane.complete_item(plan, 'graph.incoming(row, |dependent| {')
        projected = lane.complete_item(staged, 'fn selected_incoming(')
        projected = projected[projected.index('{'):].replace('<u8>', '<K>')
        for name in ('rows', 'visited', 'null_rows', 'nullifies', 'affected', 'bytes', 'edges', 'refusal'):
            projected = projected.replace('state.' + name, name)
        self.assertEqual(projected, callback[callback.index('{'):])
        self.assertEqual(fragments[0], callback)
        self.assertIn(fragments[1], lane.complete_item(staged, 'fn selected_filter('))
        for name in ('charge', 'admit'):
            self.assertEqual(lane.creusot.function_body(staged, name), lane.creusot.function_body(actual, name))

    def test_grouped_observers_have_exact_inverse_and_read_only_bodies(self):
        source, fragments = lane.grouped_source()
        projected = lane.complete_item(source, 'fn selected_delete(')
        body = projected[projected.index('{') + 1:projected.rfind('}')]
        for call in ('observe_prepared(&changes,gate,&self.handles);',
                     'observe_erased(gate,&self.handles);', 'observe_old_removed(gate,&self.handles);'):
            self.assertEqual(body.count(call), 1)
            body = body.replace('        ' + call + '\n', '')
        original = lane.complete_item((lane.ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-ashroot/src/database.rs').read_text(), '    fn delete(')
        original = original[original.index('let changes = if plan.nullifies().is_empty()'):original.rfind('}')]
        original = original.replace('std::collections::BTreeSet<_>', 'Vec<_>').replace('Child::<D>::', 'Child::')
        self.assertEqual(body, original)
        observations = (lane.PROOFS / 'kani/grouped_observations.rs').read_text()
        for name in ('observe_prepared', 'observe_erased', 'observe_old_removed'):
            tokens = [t.text for t in lane.kani.kani_obligations.function_tokens(observations, name)]
            self.assertNotIn('borrow_mut', tokens)
            self.assertNotIn('unsafe', tokens)
            self.assertNotIn('begin', tokens)
            self.assertNotIn('mut', tokens)
            calls = {token for index, token in enumerate(tokens[:-1])
                     if token.isidentifier() and tokens[index + 1] == '('}
            self.assertLessEqual(calls, {'Ok', 'Some', 'healthy', 'len', 'is_none',
                                        'is_some', 'unwrap', 'borrow', 'entries_are'})
            for index, token in enumerate(tokens):
                if token == '=' and tokens[index - 1] != '=' and tokens[index + 1] != '=':
                    self.assertEqual(tokens[index - 2], 'let')
        self.assertTrue(fragments)

    def test_resealed_body_observer_and_unlisted_source_controls_are_rejected(self):
        canonical, _ = lane.staged('grouped')
        output = self.project(canonical)
        lane.verify_stage(output, 'grouped')
        for control in ('group-body', 'phase-erasure'):
            for name, data in lane.source_mutation(canonical, control).items():
                write(output / name, data)
            with self.subTest(control=control), self.assertRaisesRegex(RuntimeError, 'specialization changed'):
                lane.verify_stage(output, 'grouped')
        write(output / 'main.rs', canonical['main.rs'])
        write(output / 'unlisted.rs', 'fn hidden() {}')
        with self.assertRaises(RuntimeError):
            lane.verify_stage(output, 'grouped')

    def test_kani_source_inventory_rejects_every_omission_duplicate_and_unreachable_obligation(self):
        for suite in ('grouped', 'grouped-unaffected', 'grouped-collision'):
            original = report(suite)
            lane.validate(original, suite, 0)
            checks = original['verification_results']['results'][0]['checks']
            self.assertTrue(any(c['category'] == 'cover' for c in checks))
            for index in range(len(checks)):
                for mutation in ('omit', 'duplicate', 'unreachable', 'location'):
                    changed = copy.deepcopy(original)
                    items = changed['verification_results']['results'][0]['checks']
                    if mutation == 'omit': items.pop(index)
                    elif mutation == 'duplicate': items.append(copy.deepcopy(items[index]))
                    elif mutation == 'unreachable': items[index]['status'] = 'Unreachable'
                    else: items[index]['location']['line'] = '99999'
                    with self.subTest(suite=suite, index=index, mutation=mutation), self.assertRaises(RuntimeError):
                        lane.validate(changed, suite, 0)

    def test_kani_negative_requires_exact_source_identity_and_one_failure(self):
        original = report('grouped-negative')
        lane.validate(original, 'grouped-negative', 1)
        for mode in ('extra', 'location', 'no-failure', 'wrong-failure', 'wrong-exit'):
            value = copy.deepcopy(original)
            checks = value['verification_results']['results'][0]['checks']
            failed = next(c for c in checks if c['status'] == 'Failure')
            if mode == 'extra': checks[0]['status'] = 'Failure'
            elif mode == 'location': failed['location']['column'] = '99999'
            elif mode == 'no-failure': failed['status'] = 'Success'
            elif mode == 'wrong-failure':
                failed['status'] = 'Success'
                checks[0]['status'] = 'Failure'
            with self.subTest(mode=mode), self.assertRaises(RuntimeError):
                lane.validate(value, 'grouped-negative', 0 if mode == 'wrong-exit' else 1)

    def test_kani_target_tool_harness_and_exit_drift_is_rejected(self):
        original = report('grouped')
        for mode in ('target', 'tool', 'harness', 'exit'):
            value = copy.deepcopy(original)
            if mode == 'target': value['metadata']['target'] = 'wasm32-unknown-unknown'
            elif mode == 'tool': value['tools']['rustc'] = 'unqualified compiler'
            elif mode == 'harness': value['verification_results']['results'][0]['harness_id'] = 'proofs::unlisted'
            with self.subTest(mode=mode), self.assertRaises(RuntimeError):
                lane.validate(value, 'grouped', 1 if mode == 'exit' else 0)

    def test_complete_kani_environment_excludes_ambient_values_and_retains_safety_profile(self):
        output = self.temp / 'stage'
        with patch.dict(os.environ, {'RUSTFLAGS': '--disable-safety-checks', 'RUSTC_BOOTSTRAP': '1', 'SECRET_FIXTURE': 'ambient'}, clear=True):
            env = lane.environment(output)
        self.assertEqual(set(env), {'PATH', 'LANG', 'LC_ALL', 'TZ', 'RUSTUP_AUTO_INSTALL', 'PYTHONDONTWRITEBYTECODE',
            'RUSTUP_HOME', 'RUSTUP_TOOLCHAIN', 'KANI_HOME', 'RUSTC', 'CARGO', 'CARGO_HOME', 'CARGO_TARGET_DIR',
            'TMPDIR', 'CARGO_NET_OFFLINE', 'CARGO_BUILD_JOBS', 'RUSTFLAGS'})
        self.assertNotIn('disable', env['RUSTFLAGS'])
        self.assertEqual(lane.profile('grouped'), {'target': 'x86_64-unknown-linux-gnu', 'harness_timeout': '90s', 'global_unwind': 4})
        self.assertIn('90s', lane.command(output, 'grouped'))
        self.assertFalse(any('disable' in x for x in lane.command(output, 'grouped')))

    def test_resealed_kani_full_declaration_drift_is_rejected(self):
        output, data, record = self.kani_fixture()
        lane.audit(output, self.reseal(output, data, record))
        for mode in ('extra-env', 'missing-env', 'argv', 'cwd', 'target', 'budget', 'unwind', 'scope', 'manifest'):
            changed = copy.deepcopy(data)
            if mode == 'extra-env': changed['environment']['UNLISTED'] = '1'
            elif mode == 'missing-env': del changed['environment']['LC_ALL']
            elif mode == 'argv': changed['command'].append('--disable-overflow-checks')
            elif mode == 'cwd': changed['cwd'] = str(output)
            elif mode == 'target': changed['execution_profile']['target'] = 'wasm32-unknown-unknown'
            elif mode == 'budget': changed['execution_profile']['harness_timeout'] = '91s'
            elif mode == 'unwind': changed['execution_profile']['global_unwind'] = 3
            elif mode == 'scope': changed['scope'] += ' unqualified extension'
            else: changed['manifest_sha256'] = '0' * 64
            with self.subTest(mode=mode), self.assertRaises(RuntimeError):
                lane.audit(output, self.reseal(output, changed, record))

    def test_kani_actual_exit_requires_integer_not_json_boolean(self):
        output, data, record = self.kani_fixture()
        record['child_exit_code'] = False
        dump(output / 'process.json', {'command': data['command'], 'cwd': data['cwd'], 'child_exit_code': False})
        with self.assertRaises(RuntimeError):
            lane.audit(output, self.reseal(output, data, record))

    def creusot_fixture(self, control=None):
        output = self.project(lane.creusot_staged(control)[0])
        tool = self.temp / 'immutable-tool'
        install = self.temp / 'private-creusot'
        self.mock(lane.creusot, 'TOOL', new=tool)
        self.mock(lane.creusot, 'INSTALL', new=install)
        write(tool / 'bin/why3', 'synthetic immutable why3 bytes')
        write(tool / 'creusot_why3.conf', 'synthetic immutable config')
        write(tool / 'share/why3find/packages/creusot/import.coma', 'type t\n')
        write(install / 'config/creusot/why3.conf', 'synthetic private config')
        self.mock(lane.creusot, 'effective_why3_configuration')
        self.mock(lane.creusot, 'validate_source')
        self.mock(lane.creusot, 'validate_binaries', return_value={'synthetic': 'tools'})
        self.mock(lane.run_receipt, 'checkout', return_value=IDENTITY)
        self.mock(lane, 'sources', return_value=[])
        self.mock(lane, 'creusot_dependencies', return_value={'synthetic-dependency': 'bytes'})
        env = lane.creusot_environment(output)
        commands = {'metadata': [str(tool / 'bin/cargo'), 'metadata', '--locked', '--offline', '--format-version=1'],
            'translation': [str(tool / 'bin/cargo-creusot'), 'creusot', '--erasure-check=error', 'proof', '--only=coma', '--', '--locked', '--offline'],
            'proving': [str(tool / 'bin/cargo-creusot'), 'creusot', '--only=prove', '-j', '4', 'proof', '--', '--locked', '--offline']}
        _, fragments = lane.creusot_staged(control)
        data = {**IDENTITY, 'sources': {}, 'control': control, 'only_translate': False,
            'scope': lane.creusot_scope(control), 'tools': {'synthetic': 'tools'},
            'staged': lane.creusot_physical(output, control),
            'fragments': [hashlib.sha256(f.encode()).hexdigest() for f in fragments],
            'environment': env, 'configuration': lane.creusot_configuration(output), 'cwd': str(output),
            'dependencies': {'synthetic-dependency': 'bytes'}, 'commands': commands,
            'execution_profile': {'target': 'x86_64-unknown-linux-gnu', 'why3_time_seconds': 5, 'why3_depth': 6,
                'translation_timeout_seconds': 300, 'prove_timeout_seconds': 300, 'why3find_cache_version_sha256': CACHE_SHA}}
        dump(output / 'metadata.stdout', {'packages': []})
        for label, command, budget in (('metadata', commands['metadata'], 90), ('translation', commands['translation'], 300), ('prove', commands['proving'], 300)):
            code = 1 if (label == 'translation' and control == 'erasure') or (label == 'prove' and control in ('semantic', 'client-negative')) else 0
            dump(output / (label + '.process.json'), {'command': command, 'cwd': str(output), 'environment': env,
                'timeout_seconds': budget, 'child_exit_code': code})
            write(output / (label + '.log'), 'synthetic admission fixture\n')
        root = output / 'verif/page_pool_creusot_rlib'
        originals = tomllib.loads((lane.PROOFS / 'creusot/original_goals.toml').read_text())['original_source_goals']
        checked = {name: [goal] for name, goal in lane.creusot_expected().items()}
        for name, goals in checked.items():
            relative = Path(name).parent.with_suffix('.coma')
            write(root / 'proof' / relative, '\n'.join('goal ' + g + ': true' for g in goals))
            write(output / 'goal-inventory/proof' / relative.with_suffix('.why'), 'theory Coma\n' + '\n'.join('goal ' + g + ': true' for g in goals) + '\nend\n')
            target = root / 'proof' / name
            dump(target, {'profile': [], 'proofs': {'Coma': {g: {'prover': 'z3', 'time': 0.01} for g in goals}}})
        for name, goals in originals.items():
            write(root / name, '\n'.join('goal ' + g + ': true' for g in goals))
            write(output / 'goal-inventory' / Path(name).with_suffix('.why'), 'theory Coma\n' + '\n'.join('goal ' + g + ': true' for g in goals) + '\nend\n')
        hashes = lane.creusot_report.input_hashes((root, tool / 'share/why3find/packages/creusot'), (tool / 'bin/why3', tool / 'creusot_why3.conf'))
        dump(output / 'goal-inventory.json', {'checked': checked, 'unproved_originals': originals, 'inputs': hashes})
        summary = lane.creusot_report.validate_directory(root / 'proof', checked, lane.creusot_expected())
        write(output / '.why3find/version', CACHE_VERSION)
        record = {'kind': 'creusot', 'status': 'PASS', 'summary': summary, 'generated_cache': lane.creusot_cache_population(output)}
        self.refresh_creusot(output, data, record)
        return output, data, record

    def refresh_creusot(self, output, data, record):
        dump(output / 'inputs.json', data)
        record['artifacts'] = lane.evidence_files(output)

    def creusot_audit(self, output, record, data):
        self.refresh_creusot(output, data, record)
        (output / 'completed.json').unlink(missing_ok=True)
        return lane.audit(output, lane.creusot_seal(output, record))

    def native_audit(self, output, record, data):
        return lane.audit(output, self.reseal(output, data, record))

    def test_creusot_source_arm_and_checked_charge_are_exact(self):
        files, fragments = lane.creusot_staged()
        proof, target = files['src/proof.rs'].decode(), files['src/lib.rs'].decode()
        body = lane.creusot.function_body(target, 'null_step')
        checked = lane.creusot.function_body(proof, 'null_step_checked').replace('charge_checked(', 'charge(')
        self.assertEqual(checked, body)
        for name in ('null_rows', 'nullifies', 'affected', 'bytes'):
            body = body.replace('state.' + name, name)
        self.assertEqual(body, fragments[0][fragments[0].index('{'):])
        self.assertEqual(lane.creusot.function_body(proof, 'charge_checked'), lane.creusot.function_body(lane.PLANNER.read_text(), 'charge'))
        self.assertIn('concrete_u8_model_injection()', proof)
        self.assertEqual(len(lane.creusot_expected()), 4)

    def test_creusot_version_only_cache_rejects_unknown_entries_and_wrong_hash(self):
        output = self.project(lane.creusot_staged()[0])
        lane.creusot_physical(output)
        self.assertEqual(hashlib.sha256(CACHE_VERSION).hexdigest(), CACHE_SHA)
        write(output / '.why3find/version', CACHE_VERSION)
        lane.creusot_physical(output)
        for mode in ('wrong-version', 'extra-entry', 'symlink-version'):
            if mode == 'wrong-version': write(output / '.why3find/version', CACHE_VERSION + b'\n')
            elif mode == 'extra-entry':
                write(output / '.why3find/version', CACHE_VERSION)
                write(output / '.why3find/result', '{}')
            else:
                (output / '.why3find/result').unlink()
                (output / '.why3find/version').unlink()
                write(self.temp / 'external-version', CACHE_VERSION)
                (output / '.why3find/version').symlink_to(self.temp / 'external-version')
            with self.subTest(mode=mode), self.assertRaises(RuntimeError): lane.creusot_physical(output)

    def test_creusot_physical_source_population_and_config_are_independent(self):
        output, data, record = self.creusot_fixture()
        for name in ('build.rs', 'src/hidden.rs', 'examples/hidden.rs', 'rust-toolchain.toml'):
            write(output / name, '// unlisted Cargo input')
            with self.subTest(name=name), self.assertRaises(RuntimeError): lane.creusot_physical(output)
            (output / name).unlink()
            if name.startswith('examples/'): (output / 'examples').rmdir()
        write(output / '.cargo/config.toml', '[build]\nrustflags=["--cfg", "unlisted"]\n')
        with self.assertRaises(RuntimeError): lane.creusot_configuration(output)

    def test_creusot_raw_goal_census_keeps_47_source_only_programs_separate(self):
        output, data, record = self.creusot_fixture()
        self.creusot_audit(output, record, data)
        inventory = json.loads((output / 'goal-inventory.json').read_text())
        self.assertEqual(len(inventory['unproved_originals']), 47)
        self.assertEqual(set(inventory['checked']), set(lane.creusot_expected()))
        printed = output / 'goal-inventory/proof/charge_checked.why'
        write(printed, printed.read_text().replace('end', 'goal vc_unregistered: true\nend'))
        self.refresh_creusot(output, data, record)
        with self.assertRaisesRegex(RuntimeError, 'raw goal census'): self.creusot_audit(output, record, data)

    def test_creusot_resealed_imported_unproved_helper_is_rejected(self):
        output, data, record = self.creusot_fixture()
        coma = output / 'verif/page_pool_creusot_rlib/proof/null_step_checked.coma'
        write(coma, coma.read_text() + '\nlet cmp_RowId_K = any\n')
        inventory = json.loads((output / 'goal-inventory.json').read_text())
        inventory['inputs'] = lane.creusot_report.input_hashes((output / 'verif/page_pool_creusot_rlib', lane.creusot.TOOL / 'share/why3find/packages/creusot'), (lane.creusot.TOOL / 'bin/why3', lane.creusot.TOOL / 'creusot_why3.conf'))
        dump(output / 'goal-inventory.json', inventory)
        self.refresh_creusot(output, data, record)
        with self.assertRaisesRegex(RuntimeError, 'unchecked original helper'): self.creusot_audit(output, record, data)

    def test_creusot_original_program_omission_and_census_reclassification_are_rejected(self):
        output, data, record = self.creusot_fixture()
        inventory_path = output / 'goal-inventory.json'
        original = json.loads(inventory_path.read_text())
        name = next(iter(original['unproved_originals']))
        printed = output / 'goal-inventory' / Path(name).with_suffix('.why')
        saved = printed.read_bytes()
        printed.unlink()
        with self.assertRaisesRegex(RuntimeError, 'raw goal census'): self.creusot_audit(output, record, data)
        write(printed, saved)
        changed = copy.deepcopy(original)
        changed['unproved_originals'].pop(name)
        dump(inventory_path, changed)
        with self.assertRaisesRegex(RuntimeError, 'classification changed'): self.creusot_audit(output, record, data)
        dump(inventory_path, original)
        write(printed, saved.decode().replace('end', 'goal ' + original['unproved_originals'][name][0] + ': true\nend'))
        with self.assertRaisesRegex(RuntimeError, 'Duplicate generated goal identity'): self.creusot_audit(output, record, data)

    def test_creusot_unlisted_import_hash_change_is_rejected_after_resealing(self):
        output, data, record = self.creusot_fixture()
        write(lane.creusot.TOOL / 'share/why3find/packages/creusot/unlisted.coma', 'type unregistered\n')
        with self.assertRaisesRegex(RuntimeError, 'import hashes changed'): self.creusot_audit(output, record, data)

    def test_creusot_resealed_full_environment_command_profile_drift_is_rejected(self):
        output, data, record = self.creusot_fixture()
        self.creusot_audit(output, record, data)
        for mode in ('environment', 'cwd', 'argv', 'target', 'depth', 'time', 'budget', 'source-only'):
            changed = copy.deepcopy(data)
            if mode == 'environment': changed['environment']['UNLISTED'] = '1'
            elif mode == 'cwd': changed['cwd'] = str(self.temp)
            elif mode == 'argv': changed['commands']['proving'].append('--unlisted')
            elif mode == 'source-only': changed['only_translate'] = True
            else: changed['execution_profile'][{'target': 'target', 'depth': 'why3_depth', 'time': 'why3_time_seconds', 'budget': 'prove_timeout_seconds'}[mode]] = 999
            self.refresh_creusot(output, changed, record)
            with self.subTest(mode=mode), self.assertRaises(RuntimeError): self.creusot_audit(output, record, changed)

    def test_creusot_actual_process_exit_environment_and_budget_are_checked(self):
        output, data, record = self.creusot_fixture()
        path = output / 'prove.process.json'
        original = json.loads(path.read_text())
        for mode in ('exit', 'boolean-exit', 'environment', 'budget'):
            process = copy.deepcopy(original)
            if mode == 'exit': process['child_exit_code'] = 1
            elif mode == 'boolean-exit': process['child_exit_code'] = False
            elif mode == 'environment': process['environment']['UNLISTED'] = '1'
            else: process['timeout_seconds'] = 301
            dump(path, process)
            self.refresh_creusot(output, data, record)
            with self.subTest(mode=mode), self.assertRaisesRegex(RuntimeError, 'actual prover process'): self.creusot_audit(output, record, data)

    def test_generated_memo_cache_has_closed_schema_and_exact_population(self):
        output = self.project(lane.creusot_staged()[0])
        write(output / '.why3find/version', CACHE_VERSION)
        memo = output / '.why3find/alt-ergo@/ab' / ('ab' + '1' * 30)
        dump(memo, {'status': 'Valid', 'time': 0.001})
        population = lane.creusot_cache_population(output)
        self.assertEqual(set(population), {'.why3find/version', str(memo.relative_to(output))})
        lane.creusot_physical(output)
        for row in ({'status': 'Valid', 'time': False}, {'status': 'Valid', 'time': -1},
                    {'status': 'Valid', 'time': float('nan')}, {'status': 'Unknown', 'time': float('inf')},
                    {'status': 'Source', 'time': 0.1}, {'status': 'Valid', 'time': 0.1, 'source': 'ignored'}):
            dump(memo, row)
            with self.subTest(row=row), self.assertRaises(RuntimeError): lane.creusot_cache_population(output)
        write(memo, '{"status":"Valid","time":0.1,"time":0.2}')
        with self.assertRaisesRegex(RuntimeError, 'duplicate'): lane.creusot_cache_population(output)

    def test_generated_memo_cache_rejects_source_paths_and_symlink_parents(self):
        output = self.project(lane.creusot_staged()[0])
        write(output / '.why3find/version', CACHE_VERSION)
        for name in ('intruder.rs', 'config.toml', 'theory.why'):
            path = output / '.why3find' / name
            write(path, 'unlisted')
            with self.subTest(name=name), self.assertRaises(RuntimeError): lane.creusot_cache_population(output)
            path.unlink()
        (output / '.why3find/alt-ergo@').symlink_to(self.temp, target_is_directory=True)
        with self.assertRaisesRegex(RuntimeError, 'symlink'): lane.creusot_cache_population(output)

    def test_resealed_generated_memo_population_is_independent_of_source_stage(self):
        output, data, record = self.creusot_fixture()
        self.creusot_audit(output, record, data)
        memo = output / '.why3find/z3@/ab' / ('ab' + '2' * 30)
        dump(memo, {'status': 'Timeout', 'time': 5.0})
        self.refresh_creusot(output, data, record)
        with self.assertRaisesRegex(RuntimeError, 'cache population changed'): self.creusot_audit(output, record, data)

    def test_process_exit_timeout_and_capped_fields_have_exact_types(self):
        base = {'command': ['tool'], 'cwd': '/fixture', 'environment': {}, 'timeout_seconds': 90,
                'child_exit_code': 0, 'capped': False}
        self.assertTrue(lane.actual_process(base, base))
        for key, value in (('child_exit_code', False), ('child_exit_code', 0.0),
                           ('timeout_seconds', 90.0), ('capped', 0)):
            changed = {**base, key: value}
            with self.subTest(key=key, value=value): self.assertFalse(lane.actual_process(changed, base))

    def test_checked_proof_cannot_call_or_alias_unchecked_targets(self):
        files, _ = lane.creusot_staged()
        source = files['src/proof.rs'].decode()
        lane.audit_checked_source(source)
        for suffix in ('fn bad(){super::null_step();}', 'use super::charge as bypass;',
                       '#[trusted] fn bad(){}', 'fn bad(){assume(false);} '):
            with self.subTest(suffix=suffix), self.assertRaises(RuntimeError):
                lane.audit_checked_source(source + suffix)

    def native_fixture(self):
        canonical = lane.native_staged()
        output = self.project(canonical)
        root = self.temp / 'factory'
        sdk = root / 'cdk-rsx'
        write(root / 'cdk-rsx/ver1/crates/cdk-rsx-ashroot/Cargo.toml', '[package]\nname="private-test-ashroot"\n')
        write(root / 'cdk-rsx/ver1/crates/cdk-rsx-ashroot/src/lib.rs', '// private fixture')
        write(sdk / 'ver1/crates/private/Cargo.toml', '[package]\nname="private-test-sdk"\n')
        write(sdk / 'ver1/crates/private/src/lib.rs', '// private SDK fixture')
        compiler = self.temp / 'rustup/toolchains/test/bin/rustc'
        write(compiler, 'synthetic compiler fixture')
        write(compiler.with_name('cargo'), 'synthetic Cargo fixture')
        write(compiler.parent.parent / 'lib/sysroot', 'synthetic sysroot fixture')
        (sdk / 'ver1/.rustup').symlink_to(compiler.parents[3], target_is_directory=True)
        tracked = {root: 'cdk-rsx/ver1/crates/cdk-rsx-ashroot/Cargo.toml\ncdk-rsx/ver1/crates/cdk-rsx-ashroot/src/lib.rs',
                   sdk: 'ver1/crates/private/Cargo.toml\nver1/crates/private/src/lib.rs\nver1/crates/cdk-rsx-ashroot/Cargo.toml\nver1/crates/cdk-rsx-ashroot/src/lib.rs'}
        self.mock(lane, 'ROOT', new=root)
        self.mock(lane, 'native_staged', return_value=canonical)
        self.mock(lane.kani, 'git', side_effect=lambda repo, *args: tracked[repo])
        self.mock(lane.native_sdk, 'native_environment', return_value=({}, {}))
        self.mock(lane.run_receipt, 'checkout', return_value=IDENTITY)
        self.mock(lane, 'native_sources', return_value=[])
        identity = {'path': str(compiler), 'version': 'synthetic compiler'}
        self.mock(lane.native_witness, 'compiler_identity', return_value=identity)
        self.mock(lane.native_witness, 'executable_hash', side_effect=lambda p: sha(Path(p)))
        self.mock(lane, 'native_dependencies', return_value={'synthetic-registry': 'bytes'})
        env, imports, sysroot, rustup = lane.native_environment(output, compiler)
        commands = lane.native_commands(output, compiler.with_name('cargo'))
        labels = ('version', 'resolve', 'metadata', 'build', 'list', *('test-' + str(i) for i in range(5)))
        data = {**IDENTITY, 'sources': {}, 'scope': lane.NATIVE_SCOPE, 'tests': list(lane.NATIVE_TESTS),
            'compiler': identity, 'cargo': {'path': str(compiler.with_name('cargo')), 'sha256': sha(compiler.with_name('cargo'))},
            'imports': imports, 'sysroot': sysroot, 'rustup_link': rustup, 'environment': env,
            'configuration': lane.native_configuration(output), 'commands': commands, 'cwd': str(output),
            'staged': lane.native_physical(output), 'dependencies': {'synthetic-registry': 'bytes'},
            'execution_profile': {'target': 'x86_64-unknown-linux-gnu', 'edition': 2024, 'panic': 'unwind',
                'fingerprint': 'content', 'offline': True, 'budgets': {k: lane.native_budget(k) for k in labels}}}
        fingerprint = '0123456789abcdef'
        binary = output / ('target/x86_64-unknown-linux-gnu/debug/build/relationship-delete-native/' + fingerprint + '/out/relationship_delete_native-' + fingerprint)
        write(binary, 'synthetic non-executable binary fixture')
        graph = {'packages': []}
        dump(output / 'resolve.stdout', graph)
        dump(output / 'metadata.stdout', graph)
        write(output / 'build.stdout', json.dumps({'reason': 'compiler-artifact', 'target': {'name': 'relationship_delete_native'}, 'executable': str(binary)}) + '\n')
        write(output / 'list.stdout', '\n'.join(n + ': test' for n in lane.NATIVE_TESTS) + '\n')
        for label in labels:
            command = commands.get(label)
            if label == 'list': command = [str(binary), '--list', '--format=terse']
            elif label.startswith('test-'):
                command = [str(binary), '--exact', lane.NATIVE_TESTS[int(label[5:])], '--test-threads=1', '--format=terse']
                write(output / (label + '.stdout'), 'test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 4 filtered out; finished in 0.00s\n')
            if not (output / (label + '.stdout')).exists(): write(output / (label + '.stdout'), '')
            write(output / (label + '.stderr'), '')
            dump(output / (label + '.process.json'), {'command': command, 'cwd': str(output), 'environment': env,
                'timeout_seconds': lane.native_budget(label), 'child_exit_code': 0})
        record = {'kind': 'native', 'status': 'FINITE_NATIVE_PASS', 'binary': str(binary), 'binary_sha256': sha(binary)}
        dump(output / 'inputs.json', data)
        record['artifacts'] = {'Cargo.toml': sha(output / 'Cargo.toml'), 'Cargo.lock': sha(output / 'Cargo.lock'), 'inputs.json': sha(output / 'inputs.json')}
        record['artifacts'].update({label + suffix: sha(output / (label + suffix)) for label in labels for suffix in ('.stdout', '.stderr', '.process.json')})
        return output, data, record

    def test_native_minimal_private_sdk_runs_real_physical_guard(self):
        output, data, record = self.native_fixture()
        self.native_audit(output, record, data)
        for path in (lane.ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-ashroot/build.rs', lane.ROOT / 'cdk-rsx/ver1/crates/private/unlisted.pyc', output / 'src/unlisted.rs'):
            write(path, 'unlisted input')
            with self.subTest(path=path), self.assertRaises(RuntimeError): lane.native_physical(output)
            path.unlink()
        source = lane.ROOT / 'cdk-rsx/ver1/crates/private/src/lib.rs'
        source.unlink()
        write(self.temp / 'external.rs', 'symlink fixture')
        source.symlink_to(self.temp / 'external.rs')
        with self.assertRaisesRegex(RuntimeError, 'symlink'): lane.native_physical(output)

    def test_native_environment_requires_exact_private_sdk_rustup_link(self):
        output, data, record = self.native_fixture()
        compiler = Path(data['compiler']['path'])
        home = lane.ROOT / 'cdk-rsx/ver1/.rustup'
        lane.native_environment(output, compiler)
        home.unlink()
        wrong = self.temp / 'wrong-rustup'
        wrong.mkdir()
        home.symlink_to(wrong, target_is_directory=True)
        with self.assertRaisesRegex(RuntimeError, 'Rustup'): lane.native_environment(output, compiler)

    def test_native_private_registry_dependency_guard_rejects_outside_and_symlink_inputs(self):
        output = self.temp / 'stage'
        output.mkdir()
        registry = lane.kani.TEMP / 'product-cargo-home/registry/src/private/package'
        write(registry / 'Cargo.toml', '[package]\nname="fixture"\n')
        write(registry / 'src/lib.rs', '// dependency fixture')
        graph = {'packages': [{'manifest_path': str(registry / 'Cargo.toml')}]}
        self.assertEqual(set(lane.native_dependencies(graph, output)), {str(registry / 'Cargo.toml'), str(registry / 'src/lib.rs')})
        outside = self.temp / 'outside/Cargo.toml'
        write(outside, '[package]')
        with self.assertRaisesRegex(RuntimeError, 'outside private source roots'):
            lane.native_dependencies({'packages': [{'manifest_path': str(outside)}]}, output)
        (registry / 'src/lib.rs').unlink()
        (registry / 'src/lib.rs').symlink_to(outside)
        with self.assertRaisesRegex(RuntimeError, 'symlink'): lane.native_dependencies(graph, output)

    def test_native_duplicate_listed_case_cannot_hide_behind_set_equality(self):
        output, data, record = self.native_fixture()
        listed = (output / 'list.stdout').read_text()
        write(output / 'list.stdout', listed + listed.splitlines()[0] + '\n')
        with self.assertRaises(RuntimeError): self.native_audit(output, record, data)

    def test_native_population_is_the_declared_five_original_cases(self):
        expected = ('actual_database_group_clears_both_fields_and_reuses_deleted_unique_key',
                    'actual_unaffected_unique_owner_refuses_before_primary_or_index_mutation',
                    'actual_two_new_null_candidates_collide_only_in_global_batch_validation',
                    'actual_planner_later_cascade_removes_intents_but_retains_logical_work',
                    'actual_planner_restrict_refuses_even_an_already_visited_identity')
        self.assertEqual(lane.NATIVE_TESTS, expected)
        client = lane.native_staged()['src/lib.rs'].decode()
        for name in expected:
            self.assertEqual(client.count('fn ' + name + '('), 1)

    def test_native_child_passes_and_records_the_full_declared_environment(self):
        output = self.temp / 'child'
        output.mkdir()
        env = {'PATH': '/synthetic/bin', 'LANG': 'C', 'RUSTUP_AUTO_INSTALL': '0',
               'CARGO_NET_OFFLINE': 'true', 'EXPLICIT_FIXTURE_VALUE': 'retained'}
        command = ['/synthetic/cargo', '--version']
        with patch.object(lane.subprocess, 'run', return_value=lane.subprocess.CompletedProcess(command, 0)) as child:
            row = lane.native_child(output, 'version', command, env)
        self.assertEqual(child.call_args.args, (command,))
        self.assertEqual(child.call_args.kwargs['env'], env)
        self.assertEqual(child.call_args.kwargs['cwd'], output)
        self.assertEqual(child.call_args.kwargs['timeout'], 30)
        self.assertEqual(row, {'command': command, 'cwd': str(output), 'environment': env,
                               'timeout_seconds': 30, 'child_exit_code': 0})
        self.assertEqual(json.loads((output / 'version.process.json').read_text()), row)

    def test_native_resealed_env_argv_cwd_target_budget_and_fingerprint_are_rejected(self):
        output, data, record = self.native_fixture()
        self.native_audit(output, record, data)
        for mode in ('env', 'argv', 'cwd', 'target', 'budget', 'fingerprint', 'tests'):
            changed = copy.deepcopy(data)
            if mode == 'env': changed['environment']['UNLISTED'] = '1'
            elif mode == 'argv': changed['commands']['build'].append('--unlisted')
            elif mode == 'cwd': changed['cwd'] = str(self.temp)
            elif mode == 'target': changed['execution_profile']['target'] = 'wasm32-unknown-unknown'
            elif mode == 'budget': changed['execution_profile']['budgets']['build'] = 301
            elif mode == 'fingerprint': changed['execution_profile']['fingerprint'] = 'mtime'
            else: changed['tests'] = changed['tests'][:-1]
            with self.subTest(mode=mode), self.assertRaises(RuntimeError): self.native_audit(output, record, changed)

    def test_native_actual_exit_environment_budget_and_case_outcomes_are_checked(self):
        output, data, record = self.native_fixture()
        path = output / 'test-0.process.json'
        original = json.loads(path.read_text())
        for mode in ('exit', 'boolean-exit', 'env', 'budget', 'argv'):
            changed = copy.deepcopy(original)
            if mode == 'exit': changed['child_exit_code'] = 101
            elif mode == 'boolean-exit': changed['child_exit_code'] = False
            elif mode == 'env': changed['environment']['UNLISTED'] = '1'
            elif mode == 'budget': changed['timeout_seconds'] += 1
            else: changed['command'].remove('--exact')
            dump(path, changed)
            with self.subTest(mode=mode), self.assertRaisesRegex(RuntimeError, 'actual process'): self.native_audit(output, record, data)
        dump(path, original)
        write(output / 'test-0.stdout', 'test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 5 filtered out')
        with self.assertRaisesRegex(RuntimeError, 'did not execute'): self.native_audit(output, record, data)

    def test_native_content_path_and_exact_five_case_list_are_checked(self):
        output, data, record = self.native_fixture()
        original = (output / 'list.stdout').read_text()
        for content in ('\n'.join(original.splitlines()[1:]), original + 'unlisted: test\n'):
            write(output / 'list.stdout', content)
            with self.assertRaisesRegex(RuntimeError, 'test inventory'): self.native_audit(output, record, data)
        write(output / 'list.stdout', original)
        old = Path(record['binary'])
        wrong = old.with_name('relationship_delete_native-ffffffffffffffff')
        write(wrong, old.read_bytes())
        changed = {**record, 'binary': str(wrong)}
        write(output / 'build.stdout', json.dumps({'reason': 'compiler-artifact', 'target': {'name': 'relationship_delete_native'}, 'executable': str(wrong)}) + '\n')
        with self.assertRaisesRegex(RuntimeError, 'fingerprint'): self.native_audit(output, changed, data)


if __name__ == '__main__':
    unittest.main()
