"""Contract inventory, downstream source admission and exact native test selection."""
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import sdk_contracts as sdk


class Contracts(unittest.TestCase):
    def test_exact_families_inputs_and_scope(self):
        spec = sdk.audit_source()
        self.assertEqual(len(spec['contracts']), 9)
        self.assertEqual(sum(len(prod['tests']) for contract in spec['contracts'].values()
                             for prod in contract['producers']), 41)
        local = {case for prod in spec['contracts']['takt']['producers']
                 for case in prod['tests'] if case.startswith('oversized_local_')}
        self.assertEqual(local, {
            'oversized_local_success_or_error_preserves_next',
            'oversized_local_retry_replaces_prior_error_and_next',
            'oversized_local_branch_resumes_before_join',
            'oversized_local_terminal_and_resolved_error_do_not_run_next',
        })
        takt = {p['target']: p['tests'] for p in spec['contracts']['takt']['producers']}
        self.assertIn('first_expiry_fails_without_launch_and_releases_admission', takt['engine'])
        self.assertIn('oversized_immediate_remote_reply_can_resolve_without_call_or_repreparation', takt['engine'])
        self.assertEqual(takt['admission'], ['unsavable_request_fails_before_launch_and_releases_both_admission_slots'])
        self.assertNotIn('cdk-rsx-cli', spec['packages'])
        self.assertNotIn('cdk-rsx-takt-generator', spec['packages'])
        self.assertEqual(spec['target'], 'x86_64-unknown-linux-gnu')
        inputs = sdk.inputs()
        self.assertIn(sdk.CALLER, inputs)
        self.assertIn(sdk.COLLECTIONS_CALLER, inputs)
        self.assertIn(sdk.package_dir('cdk-rsx-collections') / 'tests/collections.rs', inputs)
        self.assertIn(sdk.package_dir('cdk-rsx-store') / 'tests/reducers.rs', inputs)
        for family, (_, path, _) in sdk.CALLERS.items():
            self.assertEqual(spec['contracts'][family]['consumer']['file'], path.name)
            self.assertIn('contracts/' + path.name, (sdk.MANIFEST.parent / 'inputs.txt').read_text().splitlines())
        self.assertIn(sdk.package_dir('cdk-rsx-takt') / 'tests/support/mod.rs', inputs)
        for family in sdk.FAMILIES:
            contract = spec['contracts'][family]
            self.assertEqual(contract['evidence'], 'native-scenarios')
            for prod in contract['producers']:
                self.assertIn(sdk.package_dir(prod['package']) / 'src/lib.rs', inputs)

    def test_changed_guarantee_and_caller_require_requalification(self):
        with tempfile.TemporaryDirectory() as d:
            manifest = Path(d) / 'sdk.json'
            manifest.write_text(sdk.MANIFEST.read_text().replace('native-scenarios', 'theorem'))
            with patch.object(sdk, 'MANIFEST', manifest), self.assertRaisesRegex(ValueError, 'Unreviewed'):
                sdk.read_manifest()
        sha = sdk.sha
        for fixture in (sdk.CALLER, sdk.COLLECTIONS_CALLER,
                        sdk.package_dir('cdk-rsx-store') / 'tests/reducers.rs'):
            with self.subTest(fixture=fixture), patch.object(sdk, 'sha', lambda p: 'changed' if p == fixture else sha(p)):
                with self.assertRaisesRegex(ValueError, 'fixture drift'):
                    sdk.audit_source()

    def test_store_library_and_nested_reducer_runs_retain_separate_logs(self):
        spec = sdk.read_manifest()
        producers = spec['contracts']['store']['producers']
        self.assertEqual([p['target'] for p in producers], ['lib', 'reducers'])
        with patch.object(sdk, 'invoke') as invoke:
            for producer in producers:
                cases = producer['tests']
                invoke.return_value = ''.join(f'test {case} ... ok\n' for case in cases) + (
                    f'test result: ok. {len(cases)} passed; 0 failed; 0 ignored; 0 measured;\n')
                sdk.run_cases(producer, Path('Cargo.toml'), spec['target'], {}, Path('logs'))
            self.assertEqual([call.args[2].name for call in invoke.call_args_list],
                             ['cdk-rsx-store.log', 'cdk-rsx-store.reducers.log'])

    def test_wrong_compiler_or_target_stops_before_cargo_test(self):
        with patch.object(sdk.subprocess, 'check_output', return_value='host: wasm32-unknown-unknown\n'):
            with self.assertRaisesRegex(ValueError, 'toolchain or target'):
                sdk.check_toolchain(sdk.read_manifest())

    def test_missing_extra_or_ignored_case_rejected(self):
        good = ('test case::a ... ok\ntest case::b ... ok\n'
                'test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out;\n')
        cases = ['case::a', 'case::b']
        sdk.verify_tests(good, cases)
        for altered in (good.replace('case::a', 'case::b'), good.replace('0 ignored', '1 ignored'),
                        good.replace('2 passed', '0 passed'), good.replace(' ... ok', ' ... FAILED'),
                        good + 'test another ... ok\n', good + good):
            with self.assertRaises(ValueError):
                sdk.verify_tests(altered, cases)

    def test_blake3_c_ignore_metadata_does_not_hide_code_changes(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            (root / 'src').mkdir()
            (root / 'src/lib.rs').write_text('pub fn fixture() {}')
            (root / 'c').mkdir()
            before = sdk.sources(root)
            (root / 'c/.gitignore').write_text('*.o\n')
            self.assertEqual(sdk.sources(root), before)
            (root / 'c/implementation.c').write_text('int fixture;')
            self.assertNotEqual(sdk.sources(root), before)

    def test_reviewed_registry_dependencies_are_distinct_and_non_importable(self):
        spec = sdk.read_manifest()
        for name, approved in spec['reviewedUpstream'].items():
            native = spec['packages'][name]
            self.assertNotEqual(native['sourceSha256'], approved['sourceSha256'])
            with self.subTest(name=name), tempfile.TemporaryDirectory() as directory:
                root = Path(directory)
                manifest = root / 'Cargo.toml'
                lock = root / 'Cargo.lock'
                (root / 'src').mkdir()
                code = root / 'src/lib.rs'
                manifest.write_text('[package]\n')
                code.write_text('pub fn registry_version() {}')
                approved['sourceSha256'] = sdk.sources(root)
                approved['manifestSha256'] = sdk.sha(manifest)
                pkg = dict(name=name, version=approved['version'], source=approved['source'],
                           manifest_path=str(manifest))
                metadata = dict(workspace_root=str(root))
                good = (f'[[package]]\nname="{name}"\nversion="{pkg["version"]}"\n'
                        f'source="{pkg["source"]}"\nchecksum="{approved["checksum"]}"\n')
                lock.write_text(good)
                result = sdk.installed_identity(spec, pkg, metadata)
                self.assertEqual(result['status'], 'reviewed-upstream-non-importable')
                self.assertEqual(result['nativeSourceSha256'], native['sourceSha256'])
                self.assertEqual(result['sourceSha256'], approved['sourceSha256'])
                with self.assertRaisesRegex(ValueError, 'drift'):
                    sdk.installed_identity(spec, dict(pkg, source=None), metadata)
                for bad in (good.replace(approved['checksum'], '0' * 64), good + good,
                            good.replace(approved['source'], 'registry+other')):
                    lock.write_text(bad)
                    with self.assertRaisesRegex(ValueError, 'identity or checksum'):
                        sdk.installed_identity(spec, pkg, metadata)
                lock.write_text(good)
                code.write_text('pub fn unreviewed() {}')
                with self.assertRaisesRegex(ValueError, 'drift'):
                    sdk.installed_identity(spec, pkg, metadata)
                native_pkg = dict(pkg, source=None, manifest_path=str(sdk.package_dir(name) / 'Cargo.toml'))
                self.assertEqual(sdk.installed_identity(spec, native_pkg, {})['status'], 'matched-source-only')

    def test_only_local_selected_producers_can_feed_the_caller(self):
        with tempfile.TemporaryDirectory() as d, patch.object(sdk, 'check_toolchain'), \
                patch.object(sdk, 'run_cases') as run, patch.object(sdk, 'check_caller') as caller:
            root = Path(d)
            _, result = sdk.run(['store'], root / 'store')
            caller.assert_not_called()
            self.assertEqual(result['contracts']['call-adapter']['status'], 'not-selected')
            run.side_effect = ValueError('broken producer')
            with self.assertRaisesRegex(ValueError, 'broken producer'):
                sdk.run(['call-adapter'], root / 'rejected')
            caller.assert_not_called()
            run.side_effect = None
            sdk.run(['call-adapter'], root / 'accepted')
            caller.assert_called_once()
            self.assertEqual(caller.call_args.args[-1], 'call-adapter')
            caller.reset_mock()
            _, result = sdk.run(['collections'], root / 'collections')
            caller.assert_called_once()
            self.assertEqual(caller.call_args.args[-1], 'collections')
            self.assertEqual(result['contracts']['collections']['consumer']['file'], sdk.COLLECTIONS_CALLER.name)
            self.assertEqual(result['contracts']['call-adapter']['status'], 'not-selected')
            caller.side_effect = ValueError('bad consumer')
            with self.assertRaisesRegex(ValueError, 'bad consumer'):
                sdk.run(['collections'], root / 'bad')
            with self.assertRaises(FileExistsError):
                sdk.run(['call-adapter'], root / 'accepted')

    def test_installed_is_an_exact_reachable_source_match_without_proof_import(self):
        with tempfile.TemporaryDirectory() as directory:
            app = Path(directory) / 'app/Cargo.toml'
            root = Path(directory) / 'registry/engine'
            (root / 'src').mkdir(parents=True)
            implementation = root / 'src/lib.rs'
            implementation.write_text('pub fn engine() {}\n')
            spec = sdk.read_manifest()
            package = 'cdk-rsx-engine-hylix'
            pin = spec['packages'][package]
            pin['sourceSha256'] = sdk.sources(root)
            packages = [dict(id='app', name='app', manifest_path=str(app)),
                        dict(id='engine', name=package, version=pin['version'],
                             manifest_path=str(root / 'Cargo.toml'), source='registry+example'),
                        dict(id='unused', name='cdk-rsx', manifest_path='/other/Cargo.toml')]
            nodes = [dict(id='app', deps=[dict(pkg='engine')]), dict(id='engine', deps=[])]
            metadata = dict(packages=packages, resolve=dict(nodes=nodes))
            result = sdk.installed_packages(spec, metadata, app)
            self.assertFalse(result['importable'])
            self.assertEqual(result['dependencyDifferences'], {})
            self.assertEqual(set(result['contracts']), set(sdk.FAMILIES))
            self.assertEqual(result['contracts']['call-adapter']['status'], 'not-applicable')
            self.assertEqual(result['contracts']['memory-engines']['status'], 'partial-source-match')
            with self.assertRaisesRegex(ValueError, 'missing'):
                sdk.installed_packages(spec, metadata, app, ['memory-engines'])
            implementation.write_text('pub fn changed() {}\n')
            with self.assertRaisesRegex(ValueError, 'drift'):
                sdk.installed_packages(spec, metadata, app)
            nodes[0]['deps'] = []
            with self.assertRaisesRegex(ValueError, 'No covered'):
                sdk.installed_packages(spec, metadata, app)


if __name__ == '__main__':
    unittest.main()
