from unit_fixtures import synthetic_kani_environment
from pathlib import Path
from unittest.mock import patch
import copy
import tempfile
import tomllib
import unittest
import hylix_cache as subject


class HylixCacheAdmission(unittest.TestCase):
    def setUp(self):
        self.enterContext(patch.object(subject.kani, "environment", return_value=synthetic_kani_environment(subject.kani)))
        self.enterContext(patch.dict(subject.kani.EXPECTED_HARNESSES))
        self.enterContext(patch.dict(subject.kani.NEGATIVE_CONTROLS))
        subject.register()

    def report(self, suite):
        manifest = tomllib.loads(subject.MANIFEST.read_text())
        rows = subject.kani.kani_obligations.required('hylix-cache-' + suite,
                    subject.SUITES[suite][1], manifest=manifest)
        negative = suite in subject.NEGATIVES
        results = []
        for name, items in rows.items():
            checks = [item.check() for item in items]
            if negative:
                next(c for c in checks if subject.NEGATIVES[suite][1] in c['description'])['status'] = 'Failure'
            results.append({'harness_id': name, 'status': 'Failure' if negative else 'Success', 'checks': checks})
        count = len(results)
        return {'tools': {'kani': subject.kani.PIN['version'], 'rustc': subject.kani.PIN['rustc_version'],
                         'cbmc': subject.kani.PIN['cbmc_version'] + ' pinned'},
                'metadata': {'target': subject.kani.PIN['target']},
                'verification_results': {'summary': {'status': 'completed', 'executed': count,
                    'total_harnesses': count, 'successful': 0 if negative else count,
                    'failed': count if negative else 0}, 'results': results}}, manifest

    def test_every_selected_production_item_is_unchanged(self):
        body, fragments = subject.selected_arena()
        original = subject.ARENA.read_text()
        for marker in subject.DECLARATIONS + subject.METHODS:
            selected = subject.complete_item(original, marker)
            self.assertIn(selected, body)
            self.assertEqual(fragments[marker], subject.hashlib.sha256(selected.encode()).hexdigest())
        self.assertIn('const DESCRIPTOR_CACHE_ENTRIES: usize = 16;', body)
        self.assertIn('const HEADER_CACHE_ENTRIES: usize = 16;', body)

    def test_each_staged_file_is_canonical_and_regular(self):
        for suite in subject.SUITES:
            with self.subTest(suite=suite), tempfile.TemporaryDirectory() as name:
                out = Path(name)
                files, _ = subject.stage(out, suite)
                subject.verify_stage(out, suite)
                self.assertEqual(files, {path: subject.kani.sha(out / path) for path in files})
                self.assertEqual((out / 'working_set.rs').read_bytes(),
                                 (subject.PROOFS / 'kani/provider.rs').read_bytes())

    def test_resealed_changed_selected_key_invalidation_and_eviction_refused(self):
        for old, new in (
            ('if *cached == block {', 'if cached.generation == block.generation {'),
            ('*entry = None;', 'let _ = entry;'),
            ('self.flush_slab(slot);', 'let _ = slot;'),
        ):
            with self.subTest(old=old), tempfile.TemporaryDirectory() as name:
                out = Path(name)
                files, _ = subject.stage(out, 'header_slot_one_exact_keys_and_invalidation')
                path = out / 'arena.rs'
                self.assertEqual(path.read_text().count(old), 1)
                path.write_text(path.read_text().replace(old, new))
                files['arena.rs'] = subject.kani.sha(path)
                subject.run_receipt.verify_staged(out, files)
                with self.assertRaisesRegex(RuntimeError, 'canonical source changed'):
                    subject.verify_stage(out, 'header_slot_one_exact_keys_and_invalidation')

    def test_same_byte_staged_symlink_refused(self):
        with tempfile.TemporaryDirectory() as name:
            out = Path(name)
            subject.stage(out, 'slab_codec_round_trip')
            path = out / 'arena.rs'
            original = out / 'original.rs'
            path.rename(original)
            path.symlink_to(original)
            with self.assertRaises(RuntimeError): subject.verify_stage(out, 'slab_codec_round_trip')

    def test_every_authored_obligation_is_required(self):
        for suite in subject.SUITES:
            report, manifest = self.report(suite)
            subject.validate_report(report, suite, int(suite in subject.NEGATIVES), manifest)
            for index in range(len(report['verification_results']['results'][0]['checks'])):
                changed = copy.deepcopy(report)
                changed['verification_results']['results'][0]['checks'].pop(index)
                with self.subTest(suite=suite, index=index), self.assertRaises(RuntimeError):
                    subject.validate_report(changed, suite, int(suite in subject.NEGATIVES), manifest)

    def test_semantic_assertions_and_covers_must_be_reachable(self):
        for suite in set(subject.SUITES) - set(subject.NEGATIVES):
            report, manifest = self.report(suite)
            for index, check in enumerate(report['verification_results']['results'][0]['checks']):
                changed = copy.deepcopy(report)
                changed['verification_results']['results'][0]['checks'][index]['status'] = (
                    'Unsatisfiable' if check['category'] == 'cover' else 'Unreachable')
                with self.subTest(suite=suite, index=index), self.assertRaises(RuntimeError):
                    subject.validate_report(changed, suite, 0, manifest)

    def test_each_negative_is_pinned_to_its_exact_authored_failure(self):
        for suite in subject.NEGATIVES:
            report, manifest = self.report(suite)
            for mutate in ('location', 'extra-safety-failure'):
                changed = copy.deepcopy(report)
                checks = changed['verification_results']['results'][0]['checks']
                if mutate == 'location':
                    next(c for c in checks if c['status'] == 'Failure')['location']['line'] = '1'
                else:
                    checks.append({'category': 'pointer', 'status': 'Failure', 'description': 'bad pointer'})
                with self.subTest(suite=suite, mutate=mutate), self.assertRaises(RuntimeError):
                    subject.validate_report(changed, suite, 1, manifest)

    def test_supplied_backing_and_algorithm_scope_are_separate(self):
        provider = (subject.PROOFS / 'kani/provider.rs').read_text()
        support = (subject.PROOFS / 'kani/support.rs').read_text()
        self.assertIn('bytes: Box<[u8; 8192]>', support)
        self.assertIn('self.bytes.get_mut(start..end)', support)
        self.assertIn('bytes.copy_from_slice(input)', support)
        self.assertNotIn('kani::assume', provider + support)
        self.assertNotIn('Clone for Image', support)
        self.assertIn('no actual WorkingSet', subject.SCOPE)

    def test_source_closure_contains_all_authored_inputs_and_originals(self):
        paths = subject.inputs()
        for path in (Path(subject.__file__), subject.MANIFEST, subject.ARENA, subject.LIB, *subject.MEMORY):
            self.assertIn(path, paths)
        for path in subject.PROOFS.rglob('*'):
            if path.is_file(): self.assertIn(path, paths)

    def test_support_and_provider_pins_are_admitted_independently(self):
        subject.manifest()
        original = subject.kani.sha
        for target in ('support.rs', 'provider.rs', 'positive.rs', 'negative.rs'):
            def changed(path):
                return '0' * 64 if Path(path) == subject.PROOFS / 'kani' / target else original(path)
            with self.subTest(target=target), patch.object(subject.kani, 'sha', side_effect=changed):
                with self.assertRaisesRegex(RuntimeError, 'proof/support pin changed'): subject.manifest()

    def test_unchecked_proof_seams_are_refused_before_tool_work(self):
        original = Path.read_text
        provider = subject.PROOFS / 'kani/provider.rs'
        for text in ('kani::assume(true);', '#[kani::stub(foo, bar)]', '#[kani::requires(true)]'):
            def changed(path, *args, **kwargs):
                return original(path, *args, **kwargs) + ('\n' + text if path == provider else '')
            with self.subTest(text=text), patch.object(Path, 'read_text', changed):
                with self.assertRaisesRegex(RuntimeError, 'unchecked assumption/stub'): subject.manifest()

    def resealed(self, output, metadata):
        # Synthetic owner-controlled seal: hashing alone must not admit settings.
        identity = {'factory': 'a' * 40, 'sdk': 'b' * 40, 'factory_status': '', 'sdk_status': ''}
        path = output / 'fixture.txt'
        path.write_text('authored admission fixture\n')
        with patch.object(subject.run_receipt, 'checkout', return_value=identity):
            subject.run_receipt.write(subject.ROOT, output, {**metadata, 'binaries': {},
                'staged': {'fixture.txt': subject.kani.sha(path)}})
            seal = subject.checkpoint_seal.capture(output, kind='synthetic-command-admission', qualification={})
            subject.checkpoint_seal.verify(output, seal, factory=identity['factory'], sdk=identity['sdk'], tools={})
        return __import__('json').loads((output / 'inputs.json').read_text())

    def test_resealed_proof_command_and_fixed_environment_drift_are_refused(self):
        for label in ('valid', 'disabled-checks', 'cap', 'missing-key', 'install', 'wrapper', 'manifest'):
            with self.subTest(label=label), tempfile.TemporaryDirectory() as name:
                output = Path(name)
                _, settings = subject.proof_environment()
                metadata = {'command': subject.proof_command(output, 'slab_codec_round_trip'),
                            'environment': settings, 'manifest_sha256': subject.kani.sha(subject.MANIFEST)}
                if label == 'disabled-checks': metadata['command'].append('--no-default-checks')
                if label == 'cap': metadata['command'][metadata['command'].index('90s')] = '190s'
                if label == 'missing-key': del metadata['environment']['RUSTFLAGS']
                if label == 'install': metadata['environment']['RUSTUP_AUTO_INSTALL'] = '1'
                if label == 'wrapper': metadata['environment']['RUSTC_WRAPPER'] = '/foreign/wrapper'
                if label == 'manifest': metadata['manifest_sha256'] = '0' * 64
                metadata = self.resealed(output, metadata)
                if label == 'valid': subject.validate_proof_declaration(metadata, output, 'slab_codec_round_trip')
                else:
                    with self.assertRaisesRegex(RuntimeError, 'proof command/settings'):
                        subject.validate_proof_declaration(metadata, output, 'slab_codec_round_trip')

    def test_resealed_native_commands_and_environment_subsets_are_refused(self):
        cargo = Path('/pinned/compiler/bin/cargo')
        env = {name: 'expected:' + name for name in subject.NATIVE_ENVIRONMENT_KEYS}
        sources = {'/pinned/env.sh': 'c' * 64}
        for label in ('valid', 'metadata-online', 'build-feature', 'missing-key', 'extra-key', 'source'):
            with self.subTest(label=label), tempfile.TemporaryDirectory() as name:
                output = Path(name)
                meta_command, build_command = subject.native_commands(cargo)
                data = {'metadata_command': meta_command, 'build_command': build_command}
                metadata = {'environment': dict(env), 'environmentSources': dict(sources), 'native': data}
                if label == 'metadata-online': data['metadata_command'].remove('--offline')
                if label == 'build-feature': data['build_command'] += ['--features', 'working-set-profile']
                if label == 'missing-key': del metadata['environment']['CARGO_BUILD_FINGERPRINT']
                if label == 'extra-key': metadata['environment']['RUSTC_WRAPPER'] = 'foreign'
                if label == 'source': metadata['environmentSources']['/pinned/env.sh'] = 'd' * 64
                metadata = self.resealed(output, metadata)
                if label == 'valid': subject.validate_native_declaration(metadata, metadata['native'], cargo, env, sources)
                else:
                    with self.assertRaisesRegex(RuntimeError, 'native command/settings'):
                        subject.validate_native_declaration(metadata, metadata['native'], cargo, env, sources)

    def test_dirty_checkout_refuses_before_tool_execution(self):
        with patch.object(subject.run_receipt, 'checkout', side_effect=RuntimeError('dirty checkout')), \
             patch.object(subject.kani.kani_install, 'capture') as capture:
            with self.assertRaisesRegex(RuntimeError, 'dirty checkout'):
                subject.run('slab_codec_round_trip')
            capture.assert_not_called()

    def test_native_cases_require_the_exact_nonempty_test_population(self):
        name = subject.NATIVE_TESTS[0]
        stdout = '\nrunning 1 test\ntest arena::allocator_tests::' + name + ' ... ok\n\n'
        stdout += 'test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 50 filtered out; finished in 0.01s\n'
        subject.native_case(stdout, '', 0, name)
        for altered in (stdout.replace('running 1 test', 'running 0 tests'),
                        stdout.replace(name, 'another_test'),
                        stdout.replace('1 passed', '0 passed'),
                        stdout.replace('0 failed', '1 failed')):
            with self.subTest(altered=altered), self.assertRaises(RuntimeError):
                subject.native_case(altered, '', 0, name)
        with self.assertRaises(RuntimeError): subject.native_case(stdout, 'error', 0, name)
        with self.assertRaises(RuntimeError): subject.native_case(stdout, '', 101, name)

    def test_native_artifact_uses_the_pinned_content_cargo_layout(self):
        output = Path('/an/owned/output')
        artifact = output / 'target' / subject.kani.PIN['target'] / 'debug/build/cdk-rsx-engine-hylix/a408381a2977904a/out/cdk_rsx_engine_hylix-a408381a2977904a'
        row = {'reason': 'compiler-artifact', 'executable': str(artifact),
               'manifest_path': str(subject.SDK / 'crates/cdk-rsx-engine-hylix/Cargo.toml'),
               'target': {'name': 'cdk_rsx_engine_hylix', 'src_path': str(subject.LIB), 'kind': ['lib']},
               'profile': {'test': True}}
        self.assertEqual(subject.native_artifact(output, [row]), artifact)
        for label in ('source', 'outside', 'hash', 'duplicate'):
            changed = copy.deepcopy(row)
            if label == 'source': changed['target']['src_path'] = '/another/lib.rs'
            if label == 'outside': changed['executable'] = '/outside/cdk_rsx_engine_hylix-a408381a2977904a'
            if label == 'hash': changed['executable'] = str(artifact).replace('/out/cdk_', '/out/other_')
            rows = [row, row] if label == 'duplicate' else [changed]
            with self.subTest(label=label), self.assertRaises(RuntimeError): subject.native_artifact(output, rows)

    def test_default_driver_runs_all_formal_native_and_body_lanes(self):
        called = []
        with tempfile.TemporaryDirectory() as name, patch.object(subject.kani, 'TEMP', Path(name)), \
             patch.object(subject.sys, 'argv', ['hylix_cache.py', 'all']), \
             patch.object(subject, 'native', side_effect=lambda: (called.append('native') or ('native', 'seal'))), \
             patch.object(subject, 'body_control', side_effect=lambda: (called.append('body') or ('body', 'seal'))), \
             patch.object(subject, 'run', side_effect=lambda suite: (called.append(suite) or (suite, 'seal'))), \
             patch.object(subject, 'audit') as audit:
            subject.main()
        self.assertEqual(called, ['native', 'body', *subject.SUITES])
        self.assertEqual(audit.call_count, len(called))


if __name__ == '__main__': unittest.main()
