"""Independent synthetic admission controls; no verifier or native execution."""
import copy
from contextlib import ExitStack
from pathlib import Path
import hashlib
import json
import os
import signal
import sys
import tempfile
import unittest
from unittest.mock import Mock, patch

import nyxus_histories as lane


IDENTITY = {'factory': 'synthetic-factory', 'sdk': 'synthetic-sdk',
            'factory_status': '', 'sdk_status': ''}


def write(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(value if isinstance(value, bytes) else value.encode())


def dump(path, value):
    write(path, json.dumps(value, indent=2) + '\n')


def leaf():
    return {'prover': 'z3', 'time': 0.01}


class PrivateTests(unittest.TestCase):
    def setUp(self):
        temporary = Path(__file__).resolve().parents[2] / 'verification/tmp'
        temporary.mkdir(exist_ok=True)
        self.folder = tempfile.TemporaryDirectory(prefix='nyxus-unit-', dir=temporary)
        self.addCleanup(self.folder.cleanup)
        self.temp = Path(self.folder.name)
        self.stack = ExitStack()
        self.addCleanup(self.stack.close)
        self.stack.enter_context(patch.dict(lane.kani.EXPECTED_HARNESSES))
        self.stack.enter_context(patch.dict(lane.kani.NEGATIVE_CONTROLS))
        self.mock(lane.subprocess, 'Popen', side_effect=AssertionError('no subprocesses in admission units'))
        self.mock(lane.subprocess, 'run', side_effect=AssertionError('no proof/compiler/native jobs in admission units'))
        self.mock(lane.creusot, 'INSTALL', new=self.temp / 'private-creusot')
        self.mock(lane.creusot, 'TOOL', new=self.temp / 'immutable-tool')
        self.mock(lane.creusot, 'TEMP', new=self.temp / 'private-creusot-output')
        self.mock(lane.kani, 'TEMP', new=self.temp / 'private-kani')
        declaration = lane.component_declaration
        def fixture_declaration(action, output):
            profile = declaration(action, output)
            if action == 'source-control':
                # Admission fixtures hash a real interpreter without requiring
                # the deployment-specific Nix installation; no child executes.
                profile['commands'][0][0] = str(Path(sys.executable).resolve())
            return profile
        self.mock(lane, 'component_declaration', side_effect=fixture_declaration)

    def mock(self, obj, name, **kwargs):
        return self.stack.enter_context(patch.object(obj, name, **kwargs))

    def temporary(self):
        return tempfile.TemporaryDirectory(dir=self.temp)


class HistoriesProbeTests(PrivateTests):
    def test_scalar_constants_do_not_swallow_following_items(self):
        files = lane.sources()
        root = files['src/lib.rs'].decode()
        for name in ('PAGE:', 'MIN_BLOCK:', 'CELLS:', 'TREE_BITS:', 'TREE_WORDS:'):
            self.assertEqual(root.count('const ' + name), 1)
        self.assertNotIn('PageSource', root)
        self.assertNotIn('RECIPE_SOURCE', root)
        self.assertIn('struct PageHeader {', root)
        for bad in ('const A: usize = { 1 };', 'const A: usize =\n 1;'):
            with self.assertRaises(RuntimeError): lane.constant(bad, 'const A:')

    def test_original_statements_are_exact_and_targets_erasure_only(self):
        source = lane.PRODUCT.read_text()
        root = lane.sources()['src/lib.rs'].decode()
        for statement in ('(*page).live_spans += 1;', '(*page).live_spans -= 1;'):
            self.assertEqual(source.count(statement), 1)
            self.assertEqual(root.count(statement), 1)
        self.assertEqual(lane.trusted_items.trusted_functions(root), ['issue_counter', 'return_counter', 'link_page'])
        self.assertNotIn('#[ensures', root)
        self.assertNotIn('#[requires', root)
        proof = lane.sources()['src/ledger.rs'].decode()
        self.assertIn('Perm::from_mut(image)', proof)
        self.assertIn('(**pool).free.remove_ghost(&key)', proof)
        self.assertIn('Ticket { key, cell }', proof)
        self.assertIn('(**pool).free.insert_ghost(ticket.key, ticket.cell)', proof)
        for forbidden in ('Ghost::conjure', '#[trusted]', 'requires(false)', 'kani::assume'):
            self.assertNotIn(forbidden, proof)

    def test_frame_is_exported_and_a_returned_capability_is_reissued(self):
        proof = lane.sources()['src/ledger.rs'].decode()
        self.assertIn('#[ensures((^image)@ == image@)]\nfn owning_ledger', proof)
        self.assertIn('let reused_ticket = unsafe { issue_counter_checked', proof)
        self.assertIn('ghost!(&mut *pool), reused_ticket)', proof)
        self.assertNotIn('#[derive(Clone', proof)
        self.assertNotIn('#[derive(Copy', proof)

    def test_prepend_pointer_operand_projection_is_reversible(self):
        raw = lane.PRODUCT.read_text()
        original = lane.provider_resource.complete_item(raw, '    unsafe fn link_page(')
        projected = lane.link_projection(raw)
        new = '                let existing_head = self.pages[band][order];\n                (*existing_head).previous = page;'
        old = '                (*self.pages[band][order]).previous = page;'
        self.assertEqual(projected.replace(new, old), original)
        self.assertEqual(projected.count(new), 1)
        with self.assertRaises(RuntimeError): lane.link_projection(raw.replace(old, old + '\n' + old))
        declaration = lane.provider_resource.complete_item(raw, 'pub struct AllocatorHeap<')
        self.assertEqual(lane.heap_projection(raw).replace('    partial_heads:', '    partial:'), declaration)

    def test_counter_observer_covers_each_word_without_a_memcmp_loop(self):
        source = (lane.PROOFS / 'kani.rs').read_text()
        self.assertNotIn('header.free == free', source)
        for word in range(8): self.assertIn('a[' + str(word) + '] == b[' + str(word) + ']', source)
        self.assertIn('#[kani::unwind(4)]', source)

    def test_bounded_process_records_actual_invocation_and_timeout(self):
        with self.temporary() as directory:
            output = Path(directory)
            argv = ['/synthetic/python', '-B', '-c', 'raise SystemExit(7)']
            env = {'PATH': '/usr/bin:/bin', 'LC_ALL': 'C'}
            process = Mock(returncode=7)
            with patch.object(lane.subprocess, 'Popen', return_value=process) as child:
                record = lane.execute(argv, output, env, 2, output / 'exit.log')
            self.assertEqual(child.call_args.args, (argv,))
            self.assertEqual(child.call_args.kwargs['cwd'], output)
            self.assertEqual(child.call_args.kwargs['env'], env)
            self.assertTrue(child.call_args.kwargs['start_new_session'])
            self.assertEqual(record['argv'], argv)
            self.assertEqual(record['cwd'], str(output))
            self.assertEqual(record['environment'], env)
            self.assertEqual(record['actual_exit'], 7)
            self.assertFalse(record['timed_out'])
            process = Mock(returncode=-signal.SIGKILL, pid=123456)
            process.wait.side_effect = [lane.subprocess.TimeoutExpired(argv, 0.1), None]
            with patch.object(lane.subprocess, 'Popen', return_value=process), patch.object(lane.os, 'killpg') as kill:
                timed = lane.execute(argv, output, env, 0.1, output / 'timeout.log')
            kill.assert_called_once_with(123456, signal.SIGKILL)
            self.assertTrue(timed['timed_out'])
            self.assertEqual(timed['actual_exit'], -signal.SIGKILL)
            self.assertLess(timed['elapsed_seconds'], 2)

    def test_unlisted_cargo_and_source_inputs_are_not_allowed(self):
        for name in ('build.rs', 'src/extra.rs', '.cargo/config.toml'):
            with self.subTest(name=name), self.temporary() as directory:
                output = Path(directory)
                files = lane.sources()
                for key, data in files.items():
                    path = output / key
                    path.parent.mkdir(parents=True, exist_ok=True)
                    path.write_bytes(data)
                metadata = {**lane.declaration(output), 'suite': 'kernel',
                    'staged': {key:hashlib.sha256(data).hexdigest() for key,data in files.items()}}
                lane.validate(output, metadata)
                extra = output / name
                extra.parent.mkdir(parents=True, exist_ok=True)
                extra.write_text('unlisted\n')
                with self.assertRaises(RuntimeError): lane.validate(output, metadata)


class ComponentAdmissionTests(PrivateTests):
    def fixture(self, action='kernel'):
        output = self.temp / ('component-' + action)
        output.mkdir()
        root = self.temp / 'private-factory'
        compiler = self.temp / 'rustup/toolchains/unit/bin/rustc'
        write(compiler, 'non-executable synthetic compiler identity')
        write(root / 'cdk-rsx/crates/private/src/lib.rs', '// private SDK source fixture')
        home = root / 'cdk-rsx/.rustup'
        if not home.is_symlink(): home.symlink_to(compiler.parents[3], target_is_directory=True)
        self.mock(lane, 'ROOT', new=root)
        self.mock(lane, 'snapshot', return_value={'synthetic-source': 'independent-source-identity'})
        self.mock(lane.creusot, 'validate_source')
        self.mock(lane.creusot, 'validate_binaries', return_value={'synthetic': 'proof-tools'})
        self.mock(lane.kani.kani_install, 'verify')
        self.mock(lane.native_witness.equality_bridge, 'production_compiler', return_value=compiler)
        self.mock(lane, 'native_compiler', return_value={'path': str(compiler), 'synthetic': 'compiler/sysroot identity'})
        self.mock(lane.native_witness, 'executable_hash', side_effect=lambda p, expected=None: self.executable_hash(p, expected))
        files = lane.component_sources(action, output)
        lane.write_sources(output, files)
        profile = lane.component_declaration(action, output)
        binaries = {'synthetic': 'proof-tools'}
        if action == 'native': binaries = {'compiler': lane.native_compiler(), 'environment_sources': {}}
        if action == 'source-control':
            python = profile['commands'][0][0]
            binaries = {'python': {'path': python, 'sha256': lane.kani.sha(Path(python))}}
        data = {**IDENTITY, **profile, 'suite': action, 'sources': lane.snapshot(), 'binaries': binaries,
                'staged': {n: hashlib.sha256(b).hexdigest() for n, b in files.items()}}
        if action in lane.KANI_SUITES: data['authored_inventory'] = lane.counter_manifest(action)
        records = [self.execution(profile, index) for index in range(len(profile['commands']))]
        qualification = {'suite': action}
        if action in lane.PROOF_ACTIONS:
            short = action in lane.ERASURES or action in lane.FRONTIERS or action == 'ticket-move'
            if short:
                records[0]['actual_exit'] = 1
                write(output / 'translate.log', self.control_log(action))
                qualification.update(actual_exit=1, frontier='OPEN' if action in lane.FRONTIERS else 'designated rejection')
            else:
                write(output / 'translate.log', 'synthetic translated source\n')
                inventory = {}
                for name, goal in lane.EXPECTED.items():
                    inventory[name] = [goal, 'vc_synthetic_dependency']
                    proofs = {goal: leaf(), 'vc_synthetic_dependency': leaf()}
                    if action in lane.SEMANTICS and name == lane.SEMANTICS[action][3] + '/proof.json':
                        proofs[goal] = {'tactic': 'split_vc', 'children': [leaf(), None]}
                    dump(output / 'verif/nyxus_histories_rlib/ledger' / name, {'profile': [], 'proofs': {'Coma': proofs}})
                # Only fresh enumeration is mocked; full report admission stays real.
                self.mock(lane, 'reinventory', return_value=inventory)
                if action in lane.SEMANTICS:
                    records[1]['actual_exit'] = 1
                    goal = 'vc_' + lane.SEMANTICS[action][3].rsplit('/', 1)[-1]
                    write(output / 'prove.log', 'Goal Coma.' + goal + ': unproved\nError: 1 unproved file\nError: \'why3find prove\' failed\n')
                    summary = lane.creusot_report.validate_negative_directory(output / 'verif/nyxus_histories_rlib/ledger', inventory, lane.EXPECTED, lane.SEMANTICS[action][3] + '/proof.json')
                else:
                    write(output / 'prove.log', 'synthetic proved reports\n')
                    summary = lane.creusot_report.validate_directory(output / 'verif/nyxus_histories_rlib/ledger', inventory, lane.EXPECTED)
                qualification.update(translation_exit=0, actual_exit=records[1]['actual_exit'], summary=summary, raw_source_bridge='OPEN')
            execution = dict(zip(('translation',) if short else ('translation', 'proof'), records))
        elif action in lane.KANI_SUITES:
            value, clauses = self.counter_report(action)
            dump(output / 'result.json', value)
            write(output / 'run.log', 'synthetic counter diagnostics\n')
            records[0]['actual_exit'] = int(action == 'counter-negative')
            qualification.update(actual_exit=records[0]['actual_exit'], summary=value['verification_results']['summary'], authored_obligations=len(clauses))
            execution = records[0]
        elif action == 'native':
            write(output / 'witness', 'synthetic non-executable artifact')
            write(output / 'compile.log', 'synthetic compiler diagnostics\n')
            write(output / 'run.log', 'NYXUS_HISTORY_ACTUAL_NATIVE_OK\n')
            qualification.update(actual_exits=[0, 0], artifact_sha256=self.executable_hash(output / 'witness'), histories=16)
            execution = records
        else:
            records[0]['actual_exit'] = 1
            write(output / 'run.log', 'Nyxus histories refused: Changed original source body\n')
            qualification.update(actual_exit=1)
            execution = records[0]
        dump(output / 'execution.json', execution)
        dump(output / 'inputs.json', data)
        dump(output / 'accepted.json', qualification)
        return output, data, qualification

    def executable_hash(self, path, expected=None):
        digest = lane.kani.sha(Path(path))
        lane.kani.require(expected is None or digest == expected, 'Synthetic executable changed')
        return digest

    def execution(self, profile, index):
        return {'argv': copy.deepcopy(profile['commands'][index]), 'cwd': str(Path(profile['cwd']).resolve()),
                'environment': copy.deepcopy(profile['environment']),
                'seconds_limit': profile['execution_profile']['process_seconds'][index],
                'actual_exit': 0, 'timed_out': False, 'elapsed_seconds': 0.01}

    def reseal(self, output, data, qualification, kind='nyxus-histories-batch12', accepted=None):
        dump(output / 'inputs.json', data)
        dump(output / 'accepted.json', qualification if accepted is None else accepted)
        (output / lane.checkpoint_seal.NAME).unlink(missing_ok=True)
        return lane.checkpoint_seal.capture(output, kind=kind, qualification=qualification)

    def audit(self, output, data, qualification, **kwargs):
        digest = self.reseal(output, data, qualification, **kwargs)
        return lane.audit(output, digest, factory=IDENTITY['factory'], sdk=IDENTITY['sdk'])

    def control_log(self, action):
        if action in lane.ERASURES or action == 'raw-place-open':
            target = lane.ERASURES[action if action in lane.ERASURES else 'erasure-prepend'][3]
            log = 'error: failed #[erasure] check for ' + target + '\nerror: aborting due to 1 previous error\n'
            if action == 'raw-place-open': log += '#[erasure] expression (read)\ntarget expression (Assign(Plain))\n'
            return log
        if action == 'raw-source-open':
            return ('error: Dereference of a raw pointer is forbidden in creusot: '
                'use `creusot_std::ghost::perm::Perm<*const T>` instead\n'
                '(*page).live_spans += 1;\nerror: could not compile `nyxus-histories` (lib) due to 1 previous error\nError: Compilation failed\n')
        text = lane.checked_texts(action)['ledger.rs']
        line = next(n for n, row in enumerate(text.splitlines(), 1) if 'let moved_twice = first_ticket;' in row)
        return 'error[E0382]: use of moved value: `first_ticket`\n --> src/ledger.rs:' + str(line) + ':1\nerror: could not compile `nyxus-histories` (lib) due to 1 previous error\nError: Compilation failed\n'

    def counter_report(self, action):
        key = 'nyxus-histories-' + action
        name = 'witness::' + lane.KANI_SUITES[action]
        lane.kani.EXPECTED_HARNESSES[key] = {name}
        if action == 'counter-negative': lane.kani.NEGATIVE_CONTROLS[key] = lane.NEGATIVE
        clauses = lane.kani_obligations.required(key, {name}, manifest=lane.counter_manifest(action))[name]
        checks = [item.check() for item in clauses]
        negative = action == 'counter-negative'
        if negative:
            next(c for c in checks if c['description'].strip('"') == lane.NEGATIVE)['status'] = 'Failure'
        value = {'tools': {'kani': lane.kani.PIN['version'], 'rustc': lane.kani.PIN['rustc_version'], 'cbmc': lane.kani.PIN['cbmc_version'] + ' (synthetic)'},
            'metadata': {'target': lane.kani.PIN['target']},
            'verification_results': {'summary': {'status': 'completed', 'executed': 1, 'total_harnesses': 1,
                'successful': int(not negative), 'failed': int(negative)},
                'results': [{'harness_id': name, 'status': 'Failure' if negative else 'Success', 'checks': checks}]}}
        return value, clauses

    def test_action_population_and_explicit_open_boundaries(self):
        self.assertEqual(len(lane.ACTIONS), 17)
        self.assertEqual(len(set(lane.ACTIONS)), 17)
        self.assertEqual(len(lane.SEMANTICS), 6)
        self.assertEqual(len(lane.ERASURES), 3)
        self.assertEqual(lane.ORIGINAL, {})
        self.assertEqual(len(lane.EXPECTED), 8)
        for action in lane.FRONTIERS:
            profile = lane.component_declaration(action, self.temp)
            self.assertIn('OPEN', profile['scope'])
            self.assertEqual(len(profile['commands']), 1)

    def test_original_targets_cannot_gain_contracts_or_be_called_from_checked_code(self):
        for change in ('call', 'alias', 'assumption'):
            texts = lane.checked_texts()
            texts['ledger.rs'] += {'call': '\nfn bad(){unsafe{super::issue_counter(page)}}',
                'alias': '\nuse super::link_page as hidden;',
                'assumption': '\n#[trusted] fn accepted_without_proof(){}'}[change]
            with self.subTest(change=change), patch.object(lane, 'checked_texts', return_value=texts), self.assertRaises(RuntimeError):
                lane.component_sources('kernel', self.temp)

    def test_each_control_changes_exactly_its_declared_anchor(self):
        original = lane.checked_texts()
        for action, (name, anchor, addition, _) in lane.SEMANTICS.items():
            changed = lane.checked_texts(action)
            self.assertEqual(changed[name].replace(anchor + '\n' + addition, anchor, 1), original[name])
            self.assertEqual(changed.keys(), original.keys())
        for action, (name, anchor, changed, _) in lane.ERASURES.items():
            actual = lane.checked_texts(action)
            self.assertEqual(actual[name].replace(changed, anchor, 1), original[name])
        raw = lane.component_sources('raw-source-open', self.temp)['src/lib.rs'].decode()
        self.assertEqual(lane.trusted_items.trusted_functions(raw), [])

    def test_resealed_canonical_scope_command_cwd_environment_target_and_caps(self):
        output, data, result = self.fixture()
        self.audit(output, data, result)
        for change in ('scope', 'argv', 'cwd', 'env-extra', 'env-missing', 'target', 'depth', 'time', 'jobs', 'cap', 'projection', 'raw-bridge', 'command-alias'):
            changed = copy.deepcopy(data)
            if change == 'scope': changed['scope'] += ' whole-history theorem'
            elif change == 'argv': changed['commands'][0].append('--no-erasure')
            elif change == 'cwd': changed['cwd'] = str(self.temp)
            elif change == 'env-extra': changed['environment']['RUSTC_BOOTSTRAP'] = '1'
            elif change == 'env-missing': del changed['environment']['LC_ALL']
            elif change == 'target': changed['target'] = 'wasm32-unknown-unknown'
            elif change == 'cap': changed['execution_profile']['process_seconds'][1] = 241
            elif change == 'projection': changed['execution_profile']['source_projection'] = 'different projection'
            elif change == 'raw-bridge': changed['execution_profile']['raw_source_bridge'] = 'CLOSED'
            elif change == 'command-alias': changed['command'] = changed['commands'][0]
            else: changed['execution_profile'][{'depth': 'why3_depth', 'time': 'why3_seconds', 'jobs': 'jobs'}[change]] = 999
            with self.subTest(change=change), self.assertRaisesRegex(RuntimeError, 'profile differs'):
                self.audit(output, changed, result)

    def test_complete_environment_is_deterministic_despite_ambient_injection(self):
        output = self.temp / 'stage'
        with patch.dict(os.environ, {'PATH': '/untrusted', 'RUSTFLAGS': '--disable-safety-checks', 'LD_PRELOAD': 'injected'}, clear=True):
            profiles = [lane.component_declaration(action, output) for action in ('kernel', 'counter', 'source-control')]
        for profile in profiles:
            self.assertNotIn('LD_PRELOAD', profile['environment'])
            self.assertNotEqual(profile['environment']['PATH'], '/untrusted')
            self.assertNotIn('disable', profile['environment'].get('RUSTFLAGS', ''))
            self.assertEqual(profile['environment']['RUSTUP_AUTO_INSTALL'], '0')

    def test_canonical_boolean_flags_are_not_interchangeable_with_integer_roles(self):
        output, data, result = self.fixture()
        for key, value in (('jobs', True), ('strict_erasure', 1)):
            changed = copy.deepcopy(data)
            changed['execution_profile'][key] = value
            with self.subTest(key=key), self.assertRaises(RuntimeError):
                self.audit(output, changed, result)
        output, data, result = self.fixture('counter')
        for key in ('default_safety_checks', 'unwinding_assertions'):
            changed = copy.deepcopy(data)
            changed['execution_profile'][key] = 1
            with self.subTest(key=key), self.assertRaises(RuntimeError):
                self.audit(output, changed, result)

    def test_resealed_staged_bytes_and_omitted_source_are_rejected(self):
        output, data, result = self.fixture()
        for mode in ('bytes', 'missing', 'listed-hash'):
            changed = copy.deepcopy(data)
            path = output / 'src/ledger.rs'
            original = path.read_bytes()
            if mode == 'missing': path.unlink()
            else:
                write(path, original + b'\nfn unreviewed(){}\n')
                if mode == 'listed-hash': changed['staged']['src/ledger.rs'] = lane.kani.sha(path)
            with self.subTest(mode=mode), self.assertRaises(RuntimeError):
                lane.validate_component(output, changed, 'kernel')
            write(path, original)

    def test_unlisted_cargo_source_and_private_or_ancestor_config_are_rejected(self):
        output, data, result = self.fixture()
        for relative in ('build.rs', 'src/unlisted.rs', 'examples/hidden.rs', '.cargo/config.toml', 'rust-toolchain', 'rust-toolchain.toml'):
            path = output / relative
            write(path, '// unlisted authored input')
            with self.subTest(relative=relative), self.assertRaises(RuntimeError): lane.validate_component(output, data, 'kernel')
            path.unlink()
            if relative.startswith(('examples/', '.cargo/')): path.parent.rmdir()
        for path in (self.temp / '.cargo/config', lane.creusot.INSTALL / 'cargo-home/config.toml'):
            write(path, '[build]\nrustflags=[]\n')
            with self.subTest(path=path), self.assertRaisesRegex(RuntimeError, 'Cargo configuration'):
                lane.validate_component(output, data, 'kernel')
            path.unlink()

    def test_symlinked_source_directory_is_rejected(self):
        output, data, result = self.fixture()
        original = output / 'src'
        moved = self.temp / 'detached-src'
        original.rename(moved)
        original.symlink_to(moved, target_is_directory=True)
        with self.assertRaises(RuntimeError): lane.validate_component(output, data, 'kernel')

    def test_symlinked_output_directory_is_rejected(self):
        output, data, result = self.fixture()
        linked = self.temp / 'linked-stage'
        linked.symlink_to(output, target_is_directory=True)
        rewritten = copy.deepcopy(data)
        rewritten.update(lane.component_declaration('kernel', linked))
        with self.assertRaises(RuntimeError): lane.validate_component(linked, rewritten, 'kernel')

    def test_symlinked_output_parent_is_rejected(self):
        output, data, result = self.fixture()
        parent = self.temp / 'regular-parent'
        parent.mkdir()
        output.rename(parent / 'stage')
        linked_parent = self.temp / 'linked-parent'
        linked_parent.symlink_to(parent, target_is_directory=True)
        linked = linked_parent / 'stage'
        rewritten = copy.deepcopy(data)
        rewritten.update(lane.component_declaration('kernel', linked))
        self.assertFalse(linked.is_symlink())
        with self.assertRaises(RuntimeError): lane.validate_component(linked, rewritten, 'kernel')

    def test_actual_execution_has_exact_types_fields_and_finite_elapsed_time(self):
        profile = lane.component_declaration('kernel', self.temp)
        original = self.execution(profile, 0)
        lane.verify_execution(original, profile, 0)
        for mode in ('extra', 'missing', 'argv', 'cwd', 'environment', 'budget', 'timeout', 'timeout-int', 'exit-bool', 'exit-float', 'elapsed-bool', 'elapsed-nan', 'elapsed-infinite', 'elapsed-negative'):
            value = copy.deepcopy(original)
            if mode == 'extra': value['unregistered'] = True
            elif mode == 'missing': del value['actual_exit']
            elif mode == 'argv': value['argv'] = []
            elif mode == 'cwd': value['cwd'] += '/different'
            elif mode == 'environment': value['environment']['UNLISTED'] = '1'
            elif mode == 'budget': value['seconds_limit'] += 1
            elif mode == 'timeout': value['timed_out'] = True
            elif mode == 'timeout-int': value['timed_out'] = 0
            elif mode == 'exit-bool': value['actual_exit'] = False
            elif mode == 'exit-float': value['actual_exit'] = 0.0
            else: value['elapsed_seconds'] = {'elapsed-bool': False, 'elapsed-nan': float('nan'), 'elapsed-infinite': float('inf'), 'elapsed-negative': -1}[mode]
            with self.subTest(mode=mode), self.assertRaises(RuntimeError): lane.verify_execution(value, profile, 0)

    def test_missing_extra_or_wrong_execution_stage_population_is_rejected(self):
        for action in ('kernel', 'erasure-issue', 'native', 'counter'):
            output, data, result = self.fixture(action)
            saved = json.loads((output / 'execution.json').read_text())
            lane.validate_execution_stages(output, lane.component_declaration(action, output), action)
            changed = [saved, saved] if isinstance(saved, dict) else {'translation': saved[0]}
            dump(output / 'execution.json', changed)
            with self.subTest(action=action), self.assertRaises((RuntimeError, TypeError)):
                lane.validate_execution_stages(output, lane.component_declaration(action, output), action)
            if action == 'kernel':
                for value in ({'translation': saved['translation']}, {**saved, 'unlisted': saved['proof']}):
                    dump(output / 'execution.json', value)
                    with self.assertRaises(RuntimeError): lane.validate_execution_stages(output, lane.component_declaration(action, output), action)

    def test_all_frontier_erasure_and_move_diagnostics_are_exactly_scoped(self):
        for action in (*lane.FRONTIERS, *lane.ERASURES, 'ticket-move'):
            output, data, result = self.fixture(action)
            self.audit(output, data, result)
            log = output / 'translate.log'
            original = log.read_text()
            write(log, original.replace('live_spans += 1;', 'live_spans += 2;') if action == 'raw-source-open' else original + '\nerror: unrelated compiler failure\n')
            with self.subTest(action=action), self.assertRaises(RuntimeError): self.audit(output, data, result)

    def test_raw_source_frontier_rejects_an_unrelated_extra_error_code(self):
        output, data, result = self.fixture('raw-source-open')
        self.audit(output, data, result)
        log = output / 'translate.log'
        write(log, log.read_text() + '\nerror[E9999]: unrelated compiler failure\n')
        with self.assertRaises(RuntimeError): self.audit(output, data, result)

    def test_resealed_accepted_qualification_and_open_boundary_drift_are_rejected(self):
        output, data, result = self.fixture()
        self.audit(output, data, result)
        for mode in ('accepted', 'qualification', 'raw-bridge', 'dirty-source', 'source-hash'):
            changed, metadata = copy.deepcopy(result), copy.deepcopy(data)
            if mode == 'qualification': changed['extra_guarantee'] = 'global history'
            elif mode == 'raw-bridge': changed['raw_source_bridge'] = 'CLOSED'
            elif mode == 'dirty-source': metadata['factory_status'] = ' M source.rs'
            elif mode == 'source-hash': metadata['sources']['synthetic-source'] = 'different'
            accepted = {**result, 'actual_exit': 1} if mode == 'accepted' else None
            with self.subTest(mode=mode), self.assertRaises(RuntimeError): self.audit(output, metadata, changed, accepted=accepted)

    def test_resealed_wrong_component_seal_kind_is_rejected(self):
        output, data, result = self.fixture()
        with self.assertRaises(RuntimeError): self.audit(output, data, result, kind='unregistered-component')

    def test_resealed_recorded_action_and_authored_inventory_are_reconstructed(self):
        output, data, result = self.fixture()
        for action in (None, 'source-control', 'whole-history'):
            changed = copy.deepcopy(data)
            if action is None: del changed['suite']
            else: changed['suite'] = action
            with self.subTest(action=action), self.assertRaisesRegex(RuntimeError, 'action differs'):
                self.audit(output, changed, result)
        output, data, result = self.fixture('counter')
        self.audit(output, data, result)
        for mode in ('missing', 'files', 'suite'):
            changed = copy.deepcopy(data)
            if mode == 'missing': del changed['authored_inventory']
            elif mode == 'files': changed['authored_inventory']['files'] = {}
            else: changed['authored_inventory']['suites'] = {}
            with self.subTest(mode=mode), self.assertRaisesRegex(RuntimeError, 'authored counter inventory differs'):
                self.audit(output, changed, result)

    def test_qualified_exit_integer_cannot_be_relabelled_as_boolean(self):
        output, data, result = self.fixture()
        changed = {**result, 'actual_exit': False, 'translation_exit': False}
        with self.assertRaises(RuntimeError): self.audit(output, data, changed)

    def test_complete_report_inventory_rejects_missing_extra_open_and_imported_goal_drift(self):
        output, data, result = self.fixture()
        self.audit(output, data, result)
        root = output / 'verif/nyxus_histories_rlib/ledger'
        path = root / 'owning_ledger/proof.json'
        saved = path.read_bytes()
        original = json.loads(saved)
        for mode in ('missing-file', 'extra-file', 'missing-goal', 'extra-goal', 'open-import', 'open-main'):
            value = copy.deepcopy(original)
            extra = root / 'unregistered/proof.json'
            if mode == 'missing-file': path.unlink()
            elif mode == 'extra-file': dump(extra, original)
            else:
                goals = value['proofs']['Coma']
                if mode == 'missing-goal': del goals['vc_synthetic_dependency']
                elif mode == 'extra-goal': goals['vc_unregistered'] = leaf()
                else: goals['vc_synthetic_dependency' if mode == 'open-import' else 'vc_owning_ledger'] = None
                dump(path, value)
            with self.subTest(mode=mode), self.assertRaises(RuntimeError): self.audit(output, data, result)
            write(path, saved)
            extra.unlink(missing_ok=True)

    def test_semantic_negative_requires_one_open_designated_goal_only(self):
        output, data, result = self.fixture('count-negative')
        self.audit(output, data, result)
        path = output / 'verif/nyxus_histories_rlib/ledger/owning_ledger/proof.json'
        original = json.loads(path.read_text())
        for mode in ('no-open', 'extra-open', 'wrong-goal', 'import-open'):
            value = copy.deepcopy(original)
            goals = value['proofs']['Coma']
            if mode == 'no-open': goals['vc_owning_ledger'] = leaf()
            elif mode == 'extra-open': goals['vc_owning_ledger']['children'].append(None)
            elif mode == 'wrong-goal': goals['vc_unregistered'] = goals.pop('vc_owning_ledger')
            else: goals['vc_synthetic_dependency'] = None
            dump(path, value)
            with self.subTest(mode=mode), self.assertRaises(RuntimeError): self.audit(output, data, result)

    def test_counter_authored_inventory_rejects_omitted_duplicate_or_unreachable_claims(self):
        output, data, result = self.fixture('counter')
        self.audit(output, data, result)
        original = json.loads((output / 'result.json').read_text())
        for index in range(len(original['verification_results']['results'][0]['checks'])):
            for mode in ('omit', 'duplicate', 'unreachable'):
                value = copy.deepcopy(original)
                checks = value['verification_results']['results'][0]['checks']
                if mode == 'omit': checks.pop(index)
                elif mode == 'duplicate': checks.append(copy.deepcopy(checks[index]))
                else: checks[index]['status'] = 'Unreachable'
                dump(output / 'result.json', value)
                with self.subTest(index=index, mode=mode), self.assertRaises(RuntimeError): self.audit(output, data, result)

    def test_counter_negative_rejects_extra_failure_wrong_source_and_wrong_exit(self):
        output, data, result = self.fixture('counter-negative')
        self.audit(output, data, result)
        original = json.loads((output / 'result.json').read_text())
        for mode in ('extra-failure', 'wrong-source', 'success'):
            value = copy.deepcopy(original)
            checks = value['verification_results']['results'][0]['checks']
            failed = next(c for c in checks if c['status'] == 'Failure')
            if mode == 'extra-failure': checks[0]['status'] = 'Failure'
            elif mode == 'wrong-source': failed['location']['line'] = '99999'
            else: failed['status'] = 'Success'
            dump(output / 'result.json', value)
            with self.subTest(mode=mode), self.assertRaises(RuntimeError): self.audit(output, data, result)
        dump(output / 'result.json', original)
        execution = json.loads((output / 'execution.json').read_text())
        execution['actual_exit'] = 0
        dump(output / 'execution.json', execution)
        with self.assertRaises(RuntimeError): self.audit(output, data, result)

    def test_native_compiler_sentinel_phase_and_artifact_are_separate_requirements(self):
        output, data, result = self.fixture('native')
        self.audit(output, data, result)
        execution = json.loads((output / 'execution.json').read_text())
        for mode in ('compile-exit', 'run-exit', 'sentinel', 'artifact', 'compiler'):
            changed = copy.deepcopy(execution)
            metadata = copy.deepcopy(data)
            if mode.endswith('exit'): changed[0 if mode == 'compile-exit' else 1]['actual_exit'] = 1
            elif mode == 'sentinel': write(output / 'run.log', 'a different finite witness\n')
            elif mode == 'artifact': write(output / 'witness', 'different artifact bytes')
            else: metadata['binaries']['compiler']['synthetic'] = 'different compiler identity'
            dump(output / 'execution.json', changed)
            with self.subTest(mode=mode), self.assertRaises(RuntimeError): self.audit(output, metadata, result)
            write(output / 'run.log', 'NYXUS_HISTORY_ACTUAL_NATIVE_OK\n')
            write(output / 'witness', 'synthetic non-executable artifact')

    def test_cohort_rejects_missing_duplicate_extra_or_overclaimed_components(self):
        components, binaries = [], {}
        for action in lane.ACTIONS:
            output, data, result = self.fixture(action)
            digest = self.reseal(output, data, result)
            components.append({**result, 'output': str(output), 'seal_sha256': digest})
            binaries[action] = copy.deepcopy(data['binaries'])
        output = self.temp / 'aggregate'
        output.mkdir()
        mapping = {**IDENTITY, 'results': components}
        dump(output / 'cohort-map.json', mapping)
        profile = lane.component_declaration('cohort', output)
        files = lane.component_sources('cohort', output)
        lane.write_sources(output, files)
        data = {**IDENTITY, **profile, 'suite': 'cohort', 'sources': lane.snapshot(native=True), 'binaries': binaries,
                'staged': {n: hashlib.sha256(b).hexdigest() for n, b in files.items()}}
        result = {'suite': 'cohort', 'components': 17, 'actual_driver_exit': 0, 'full_allocator_history': 'OPEN', 'raw_source_bridge': 'OPEN'}
        self.audit(output, data, result)
        for mode in ('missing', 'duplicate', 'extra', 'overclaim', 'tool-map'):
            value = copy.deepcopy(mapping)
            changed = copy.deepcopy(result)
            if mode == 'missing': value['results'].pop()
            elif mode == 'duplicate': value['results'][-1] = copy.deepcopy(value['results'][0])
            elif mode == 'extra': value['results'].append(copy.deepcopy(value['results'][0]))
            elif mode == 'overclaim': changed['full_allocator_history'] = 'CLOSED'
            dump(output / 'cohort-map.json', value)
            canonical = lane.component_sources('cohort', output)
            lane.write_sources(output, canonical)
            metadata = {**data, 'staged': {n: hashlib.sha256(b).hexdigest() for n, b in canonical.items()}}
            if mode == 'tool-map': metadata['binaries'] = {}
            with self.subTest(mode=mode), self.assertRaises(RuntimeError): self.audit(output, metadata, changed)


if __name__ == '__main__': unittest.main()
