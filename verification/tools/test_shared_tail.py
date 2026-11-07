"""Source, raw-origin and independent obligation admission checks."""
from pathlib import Path
import copy
import json
import os
import tempfile
import unittest
from unittest.mock import patch

import kani_obligations
import kani
import shared_tail as lane


class SharedTailTests(unittest.TestCase):
    def test_exact_pointer_origin_and_owning_bodies_retained(self):
        fragments = lane.fragments()
        self.assertIn('ptr::addr_of_mut!((*header.as_ptr()).elements).cast::<T>()', fragments['elements'])
        self.assertIn('header.as_ptr().write(Header {', fragments['building_impl'])
        self.assertIn('let pointer = unsafe { self.tail.add(self.used) };', fragments['append'])
        self.assertIn('self.used = end;', fragments['append'])
        self.assertIn('unsafe { Nyxus.deallocate(self.pointer, self.layout) };', fragments['release_drop'])
        self.assertIn('self.initialized,', fragments['building_drop'])
        self.assertIn('core::mem::forget(self)', fragments['building_impl'])
        self.assertNotIn('split_at', ''.join(fragments.values()))

    def test_changed_original_bodies_refuse(self):
        originals = {name: path.read_text() for name, path in lane.PRODUCTS.items()}
        for key, old, new in (
            ('span', 'self.used = end;', 'self.used = 0;'),
            ('shared', '.checked_add(1)', '.checked_add(2)'),
            ('span', 'self.pointer.as_ptr(), 0, self.len', 'self.pointer.as_ptr(), 1, self.len')):
            changed = dict(originals)
            self.assertIn(old, changed[key])
            changed[key] = changed[key].replace(old, new)
            with self.subTest(old=old), self.assertRaisesRegex(RuntimeError, 'complete production source changed'):
                lane.fragments(changed)

    def test_reconstruction_detects_correctly_receipted_changed_body(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            staged = lane.stage(output, 'append')
            lane.verify_stage(output)
            self.assertIn('fragments/elements.rs', staged)
            path = output / 'fragments/append.rs'
            path.write_text(path.read_text().replace('self.used = end;', 'self.used = 0;'))
            with self.assertRaisesRegex(RuntimeError, 'staged body correspondence'):
                lane.verify_stage(output)

    def test_changed_top_level_include_is_not_admitted_by_matching_fragments(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            lane.stage(output, 'append')
            (output / 'main.rs').write_text('fn main() {}\n')
            with self.assertRaisesRegex(RuntimeError, 'caller correspondence'):
                lane.verify_stage(output, 'append')

    def test_independent_source_assertions_and_covers_are_complete(self):
        for suite, (_, name, _) in lane.SUITES.items():
            with self.subTest(suite=suite):
                qualified = 'selected::' + name
                obligations = kani_obligations.required('shared-tail-' + suite, {qualified}, manifest=lane.manifest(suite))[qualified]
                self.assertTrue(any(clause.category == 'cover' for clause in obligations))
                self.assertGreater(len(obligations), 5)
                checks = [clause.check() for clause in obligations]
                kani_obligations.validate(checks, obligations, name)
                for index in range(len(checks)):
                    with self.assertRaises(RuntimeError):
                        kani_obligations.validate(checks[:index] + checks[index + 1:], obligations, name)
                with tempfile.TemporaryDirectory() as directory:
                    output = Path(directory)
                    lane.stage(output, suite)
                    product = lane.product_obligations(output, suite)
                    self.assertEqual(len(product), 2 if suite == 'origin' else 3)

    def test_no_assumption_stub_or_safe_origin_replacement(self):
        source = '\n'.join((lane.PROOFS / name).read_text() for name in ('support.rs', 'callers.rs', 'harnesses.rs', 'negative.rs'))
        for forbidden in ('kani::assume', 'kani::stub', '#[trusted]', 'split_at_mut', 'Ghost::conjure'):
            self.assertNotIn(forbidden, source)
        self.assertIn('Global.allocate(layout)?', source)
        self.assertIn('Global.deallocate(pointer, layout)', source)
        self.assertIn('let prefix = first_owner.as_slice();', source)
        self.assertIn('let (second_owner, next_calls) = append_checked', source)
        self.assertIn('MaybeUninit::uninit()', source)

    def test_changed_proof_pin_refused(self):
        authored = lane.manifest('origin')
        authored['files']['shared-tail/callers.rs'] = '0' * 64
        with self.assertRaisesRegex(RuntimeError, 'source obligations changed'):
            kani_obligations.required('shared-tail-origin', {'selected::actual_raw_origin'}, manifest=authored)

    def test_complete_reports_refuse_every_missing_assertion_cover_and_wrong_exit(self):
        for suite, (_, name, _) in lane.SUITES.items():
            with self.subTest(suite=suite), tempfile.TemporaryDirectory() as directory:
                output = Path(directory)
                lane.stage(output, suite)
                name = 'selected::' + name
                required = kani_obligations.required('shared-tail-' + suite, {name}, manifest=lane.manifest(suite))[name]
                checks = [c.check() for c in required + lane.product_obligations(output, suite)]
                negative = suite in lane.NEGATIVES
                if negative:
                    for check in checks:
                        if check['description'].strip('"') == lane.NEGATIVES[suite]: check['status'] = 'Failure'
                report = {'tools': {'kani': kani.PIN['version'], 'rustc': kani.PIN['rustc_version'],
                        'cbmc': kani.PIN['cbmc_version'] + ' (synthetic validator fixture)'},
                    'metadata': {'target': kani.PIN['target']}, 'verification_results': {
                        'summary': {'status': 'completed', 'executed': 1, 'total_harnesses': 1,
                            'successful': 0 if negative else 1, 'failed': int(negative)},
                        'results': [{'harness_id': name, 'status': 'Failure' if negative else 'Success', 'checks': checks}]}}
                (output / 'result.json').write_text(json.dumps(report))
                (output / 'run.log').write_text('synthetic validator fixture; not solver evidence\n')
                lane.validate(output, suite, int(negative))
                for index in range(len(checks)):
                    changed = copy.deepcopy(report)
                    changed['verification_results']['results'][0]['checks'].pop(index)
                    (output / 'result.json').write_text(json.dumps(changed))
                    with self.assertRaises(RuntimeError): lane.validate(output, suite, int(negative))
                (output / 'result.json').write_text(json.dumps(report))
                with self.assertRaises(RuntimeError): lane.validate(output, suite, int(not negative))

    def test_fixed_environment_excludes_ambient_injection_and_preserves_freshness(self):
        with patch.dict(os.environ, {'PATH': '/unrecorded', 'RUSTC_WRAPPER': '/unrecorded',
                'LD_PRELOAD': '/unrecorded', 'CARGO_REGISTRY_TOKEN': 'do-not-record'}):
            env = lane.declaration('origin', Path('/synthetic-output'))['environment']
        native_env = lane.declaration('native', Path('/synthetic-output'))['environment']
        self.assertEqual(native_env['CARGO_BUILD_FINGERPRINT'], 'content')
        self.assertEqual(env['RUSTUP_AUTO_INSTALL'], '0')
        self.assertEqual(env['LC_ALL'], 'C')
        self.assertTrue(env['PATH'].endswith(':' + lane.BASE_PATH))
        self.assertNotIn('/unrecorded', env['PATH'])
        for name in ('RUSTC_WRAPPER', 'LD_PRELOAD', 'CARGO_REGISTRY_TOKEN'): self.assertNotIn(name, env)

    def resealed_fixture(self, output, action):
        """Synthetic validator input only: no subprocess or proof evidence."""
        files = lane.canonical_stage(action, output)
        for name, data in files.items():
            path = output / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)
        metadata = {'factory': 'f' * 40, 'sdk': 'a' * 40,
            'sources': lane.snapshot(lane.inputs(native=action == 'native')),
            'staged': {name: lane.kani.sha(output / name) for name in files}, 'binaries': {},
            **lane.declaration(action, output)}
        lane.validate_declaration(metadata, action, output)
        return metadata

    def seal_and_audit_fixture(self, output, action, metadata):
        (output / 'inputs.json').write_text(json.dumps(metadata, indent=2) + '\n')
        digest = lane.checkpoint_seal.capture(output, kind='synthetic-validator-test-only',
            qualification={'suite': action})
        return lane.audit(output, digest, factory='f' * 40, sdk='a' * 40)

    def test_resealed_scope_command_cwd_environment_and_budget_drift_refuse(self):
        for action in ('origin', 'body-control', 'moved', 'native', 'permission-direct', 'permission-frontier'):
            for drift in ('scope', 'commands', 'cwd', 'environment', 'target', 'execution_profile', 'command-alias'):
                with self.subTest(action=action, drift=drift), tempfile.TemporaryDirectory() as directory:
                    output = Path(directory)
                    metadata = self.resealed_fixture(output, action)
                    if drift == 'scope': metadata['scope'] = 'incorrect complete permission theorem'
                    elif drift == 'commands': metadata['commands'][0] += ['--no-memory-safety-checks']
                    elif drift == 'cwd': metadata['cwd'] = str(output / 'different-cwd')
                    elif drift == 'environment': metadata['environment']['LD_PRELOAD'] = '/unrecorded-loader'
                    elif drift == 'target': metadata['target'] = 'wasm32-unknown-unknown'
                    elif drift == 'execution_profile': metadata['execution_profile']['harness_seconds'] = 900
                    else: metadata['command'] = ['different', 'execution']
                    with self.assertRaisesRegex(RuntimeError, 'Canonical execution declaration differs'):
                        self.seal_and_audit_fixture(output, action, metadata)

    def test_resealed_complete_stage_drift_refuses_even_when_hashes_match(self):
        for action, target in (('origin', 'main.rs'), ('body-control', 'fragments/append.rs'),
                ('moved', 'main.rs'), ('native', 'project/main.rs'),
                ('permission-direct', 'src/lib.rs'), ('permission-frontier', 'Cargo.toml')):
            for extra in (False, True):
                with self.subTest(action=action, extra=extra), tempfile.TemporaryDirectory() as directory:
                    output = Path(directory)
                    metadata = self.resealed_fixture(output, action)
                    name = 'injected-stage.rs' if extra else target
                    path = output / name
                    path.write_bytes((b'' if extra else path.read_bytes()) + b'\n// resealed authored stage drift\n')
                    metadata['staged'][name] = lane.kani.sha(path)
                    with self.assertRaisesRegex(RuntimeError, 'Canonical complete staged inventory differs'):
                        self.seal_and_audit_fixture(output, action, metadata)

    def test_permission_frontiers_supply_no_trusted_origin_or_safe_split(self):
        direct = (lane.PROOFS / 'creusot/direct.rs').read_text()
        aware = (lane.PROOFS / 'creusot/permission.rs').read_text()
        self.assertIn('ptr::addr_of_mut!((*header.as_ptr()).elements)', direct)
        self.assertIn('Perm::as_mut(header.as_ptr(), header_permission)', aware)
        for source in (direct, aware):
            for forbidden in ('#[trusted]', 'split_at_mut', 'Ghost::conjure', 'requires(false)'):
                self.assertNotIn(forbidden, source)
            self.assertIn('#[erasure(super::elements::<u8>)]', source)

    def test_direct_frontier_refuses_unrelated_error_or_location(self):
        reason = 'error: Dereference of a raw pointer is forbidden in creusot: use `creusot_std::ghost::perm::Perm<*const T>` instead'
        text = (reason + '\n  --> src/permission.rs:13:14\n'
            'error: could not compile `shared-tail-creusot` (lib) due to 1 previous error; 3 warnings emitted\n'
            'Error: Compilation failed\n')
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            (output / 'translate.log').write_text(text)
            self.assertEqual(lane.validate_permission_frontier(output, True, 1), 'OPEN_FRONTEND_RAW_DEREFERENCE')
            for altered in (text.replace('13:14', '14:14'), text.replace(reason, 'error: unrelated'), text + 'error: unrelated\n'):
                (output / 'translate.log').write_text(altered)
                with self.assertRaises(RuntimeError): lane.validate_permission_frontier(output, True, 1)

    def test_native_uses_actual_product_public_apis_and_natural_drops(self):
        source = (lane.PROOFS / 'native/main.rs').read_text()
        self.assertIn('use cdk_rsx_collections::nyxus', source)
        self.assertIn('catch_unwind', source)
        self.assertIn('drop(second);', source)
        self.assertIn('!cdk_rsx_engine_nyxus::contains', source)
        self.assertNotIn('assume_init', source.replace('// assume_init', ''))


if __name__ == '__main__': unittest.main()
