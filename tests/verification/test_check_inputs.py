"""Impact descriptions reuse source inventories without executing proof campaigns."""
import importlib
import json
import dataclasses
from pathlib import Path
import subprocess
import sys
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'verification/tools'))
import checks


class InputDescriptions(unittest.TestCase):
    def test_all_authored_source_areas_have_an_honestly_named_action(self):
        descriptions = checks.descriptors()
        audits = [task for task in descriptions if task['suite'] == 'proof-audit']
        self.assertEqual({task['id'].split(':', 1)[1] for task in audits}, set(checks.components()))
        self.assertEqual(len({task['id'] for task in descriptions}), len(descriptions))
        self.assertTrue(all(task['commands'][0][3] == 'audit' for task in audits))
        self.assertTrue(all(task['timeout'] > 0 for task in descriptions))

    def test_actual_minima_inventory_retains_the_markdown_premise(self):
        paths = checks.inputs_for('proof-audit:minima-bytes')
        self.assertIn('verification/docs/workstreams/minima-bytes-batch10.md', paths)
        self.assertIn('cdk-rsx/crates/cdk-rsx-engine-minima/src/storage.rs', paths)

    def test_store_inventory_preserves_the_lower_source_builder_chain(self):
        paths = checks.inputs_for('proof-audit:store-dirty')
        self.assertIn('verification/tools/store_records.py', paths)
        self.assertIn('verification/tools/store_conversion.py', paths)
        self.assertIn('cdk-rsx/crates/cdk-rsx-store/src/hylix.rs', paths)

    def test_generator_named_sources_is_never_called_for_input_discovery(self):
        import minima_bytes
        checks._inventories.cache_clear()
        self.addCleanup(checks._inventories.cache_clear)
        with patch.object(minima_bytes, 'sources', side_effect=AssertionError('staging is forbidden')):
            paths = checks.inputs_for('proof-audit:minima-bytes')
        self.assertIn('verification/tools/minima_bytes.py', paths)

    def test_description_never_writes_or_starts_a_build(self):
        checks._inventories.cache_clear()
        self.addCleanup(checks._inventories.cache_clear)
        original = subprocess.run
        commands = []
        def readonly(command, *args, **kwargs):
            self.assertEqual(str(command[0]), 'git', 'inventory attempted a non-Git subprocess')
            self.assertTrue(any(action in command for action in ('ls-files', 'rev-parse')))
            commands.append(command)
            return original(command, *args, **kwargs)
        with patch.object(subprocess, 'run', side_effect=readonly), \
                patch.object(Path, 'write_text', side_effect=AssertionError('input discovery wrote text')), \
                patch.object(Path, 'write_bytes', side_effect=AssertionError('input discovery wrote bytes')), \
                patch.object(Path, 'mkdir', side_effect=AssertionError('input discovery created a directory')):
            descriptions = checks.descriptors()
        self.assertTrue(descriptions)
        self.assertTrue(commands)  # Existing broad SDK inventories use read-only Git.

    def test_a_different_revision_cannot_reuse_current_python_inventories(self):
        with tempfile.TemporaryDirectory() as directory:
            with self.assertRaisesRegex(ValueError, 'requested source tree'):
                checks.descriptors(Path(directory))

    def test_formal_tasks_remain_present_when_tools_are_missing(self):
        with patch.object(Path, 'exists', return_value=False):
            task = next(task for task in checks.descriptors() if task['suite'] == 'proof')
        self.assertEqual(task['id'], 'proof:kani-smoke')
        self.assertTrue(task['clean_checkout'])
        self.assertEqual([cmd[2].split('/')[-1] for cmd in task['commands']],
                         ['kani.py', 'kani.py', 'platform_providers.py', 'wasm_authority.py'])
        self.assertIn('cdk-rsx/crates/cdk-rsx-platform/Cargo.toml', task['inputs'])
        self.assertTrue(all('setup' not in command for command in task['commands']))
        self.assertIn('verification/tmp/kani-launcher/bin/kani', task['paths'])
        self.assertFalse(task.get('rust', False))  # Do not activate the product compiler for Kani.

    def test_new_proofs_use_component_inputs_and_strict_controls(self):
        tasks = {task['id']: task for task in checks.descriptors()}
        for component, actions in {
            'rechain-reader': ['all'], 'rechain-pure': ['all'],
            'takt-keep': ['all'], 'takt-retry': ['all'], 'platform-scratch': ['all'],
            'migration-reuse': ['release', 'release-negative', 'mapper', 'mapper-negative'],
            'store-dirty': ['guard', 'flush', 'failure', 'decode-negative', 'dirty-negative', 'body'],
            'store-finalization': ['mixed', 'mixed-negative'],
            'typed-dispatch': ['all'], 'store-fields': ['all'], 'nyxus-lifecycle': ['all'],
            'hylix-map-laws': ['all'], 'ashroot-batch': ['all'], 'takt-persistence': ['all'],
            'rechain-admission': ['all'], 'hylix-induction': ['all'], 'logged-transfer': ['all'],
        }.items():
            with self.subTest(component=component):
                task = tasks['proof:' + component]
                self.assertEqual(task['inputs'], tasks['proof-audit:' + component]['inputs'])
                self.assertEqual(task['paths'], tasks['proof:kani-smoke']['paths'])
                self.assertTrue(task['clean_checkout'])
                self.assertFalse(task.get('rust', False))
                self.assertEqual([cmd[-1] for cmd in task['commands']], actions)
                self.assertIn('verification/tools/' + component.replace('-', '_') + '.py',
                              task['inputs'])

    def test_sdk_scenarios_use_the_native_compiler(self):
        tasks = {task['id']: task for task in checks.descriptors()}
        task = tasks['downstream:sdk-contracts']
        self.assertTrue(task['rust'])
        self.assertIn('verification/contracts/sdk.json', task['inputs'])
        self.assertIn('cdk-rsx/crates/cdk-rsx-takt/src/engine.rs', task['inputs'])
        self.assertIn('check', task['commands'][0])

    def test_owner_laws_and_concrete_engines_share_inputs(self):
        tasks = {task['id']: task for task in checks.descriptors()}
        history = tasks['downstream:owner-history']
        self.assertEqual(history['inputs'], tasks['proof-audit:owner-collections']['inputs'])
        for name in ('HistoryLedger', 'HistoryPoint'):
            self.assertIn('verification/proofs/owner-collections/' + name + '.smt2', history['inputs'])
        task = tasks['downstream:owner-collections']
        self.assertTrue(task['rust'])
        self.assertEqual(task['inputs'], tasks['proof-audit:owner-collections']['inputs'])
        for source in ('verification/proofs/owner-collections/native.rs',
                       'verification/proofs/owner-collections/OwnerCollections.smt2',
                       'verification/proofs/owner-collections/Ordered.smt2',
                       'verification/proofs/owner-collections/ordered.rs',
                       'verification/contracts/sdk.json',
                       'cdk-rsx/crates/cdk-rsx-collections/src/lib.rs'):
            self.assertIn(source, task['inputs'])
        self.assertIn('check', task['commands'][0])

    def test_downstream_models_share_the_source_inventory(self):
        tasks = {task['id']: task for task in checks.descriptors()}
        for name in ('recovery', 'owner-laws', 'ic-cycles', 'ic-services'):
            task = tasks['tla:' + name]
            self.assertTrue(set(tasks['tla:app-kit']['inputs']) <= set(task['inputs']))
            self.assertIn('verification/proofs/app-kit/OwnerLaws.tla', task['inputs'])
            self.assertIn('verification/proofs/app-kit/Recovery.tla', task['inputs'])
            self.assertIn('verification/contracts/targets.toml', task['inputs'])
            self.assertIn('verification/targets/ic/kit.toml', task['inputs'])
            self.assertIn('verification/targets/ic/ICClock.tla', task['inputs'])
            self.assertIn('verification/tools/tlc_result.py', task['inputs'])
            self.assertIn(task['commands'][0][2], task['inputs'])
        for name in ('delivery-induction', 'ic-protocol', 'async-delivery', 'transaction-expiry',
                     'icrc-ledger', 'icrc-history', 'app-kit'):
            task = tasks['tla:' + name]
            self.assertEqual(task['inputs'], tasks['proof-audit:' + name]['inputs'])
            self.assertIn('--jar', task['commands'][0])
            self.assertIn('verification/tools/' + name.replace('-', '_') + '.py', task['inputs'])

    def test_protocol_models_follow_runtime_changes(self):
        inputs = checks.inputs_for('tla:ic-protocol')
        for crate in ('takt', 'reactor', 'timers'):
            self.assertIn(f'cdk-rsx/crates/cdk-rsx-{crate}/src/**', inputs)

    def test_graph_uses_kit_and_a_real_native_command(self):
        tasks = {task['id']: task for task in checks.descriptors()}
        graph = tasks['tla:reducer-graph']
        self.assertTrue(graph['rust'])
        self.assertIn('--example', graph['commands'][0])
        self.assertIn('verification/proofs/reducer-graph/**', graph['inputs'])
        self.assertTrue(set(tasks['tla:app-kit']['inputs']) <= set(graph['inputs']))
        nested = tasks['tla:nested-owner']
        self.assertTrue(nested['rust'])
        self.assertTrue(set(graph['inputs']) <= set(nested['inputs']))
        unit, compare = nested['commands']
        self.assertEqual(unit[:2], ['cargo', 'test'])
        self.assertIn('tests/canisters/nested-owner/Cargo.toml', unit)
        self.assertIn('verification/tools/nested_owner.py', compare)
        for path in ('verification/proofs/nested-owner/**', 'tests/canisters/**',
                     'tests/Cargo.lock', 'cdk-rsx/crates/**'):
            self.assertIn(path, nested['inputs'])
        starter = tasks['tla:model-starter']
        self.assertTrue(starter['rust'])
        self.assertTrue(set(graph['inputs']) <= set(starter['inputs']))
        self.assertIn('cdk-rsx-cli', starter['commands'][0])
        self.assertIn('verification/tools/model_starter.py', starter['commands'][1])
        self.assertIn('tests/canisters/ashroot-probe/**', starter['inputs'])
        self.assertIn('tests/pocketic/ashroot-scenario.mjs', starter['inputs'])
        dex = tasks['downstream:dex-bids']
        self.assertEqual(starter['inputs'], dex['inputs'])
        self.assertIn('verification/proofs/**', dex['inputs'])
        self.assertIn('verification/tools/dex_bids.py', dex['commands'][1])
        payment = tasks['downstream:peer-payment']
        self.assertEqual(starter['inputs'], payment['inputs'])
        self.assertIn('verification/tools/peer_payment.py', payment['commands'][1])

    def test_payment_audit_rechecks_the_peer_and_the_application(self):
        import peer_payment
        inputs = checks.inputs_for('proof-audit:peer-payment')
        self.assertIn('verification/proofs/icrc-ledger/ICRCLedger.tla', inputs)
        self.assertIn('verification/proofs/icrc-history/ICRCHistory.tla', inputs)
        self.assertIn('verification/contracts/standards.toml', inputs)
        self.assertIn('verification/proofs/ic-protocol/ICRules.tla', inputs)
        self.assertEqual(checks.audit('peer-payment')['componentGuard'], 'peer_payment.audit_source')
        with patch.object(peer_payment, 'WITNESSES', ()), self.assertRaisesRegex(ValueError, 'witnesses'):
            checks.audit('peer-payment')

    def test_all_task_descriptions_use_the_existing_task_model(self):
        import importlib.util
        name = 'input_checks_task_model'
        spec = importlib.util.spec_from_file_location(name, checks.ROOT / 'tools/test.py')
        module = importlib.util.module_from_spec(spec)
        sys.modules[name] = module
        self.addCleanup(sys.modules.pop, name, None)
        spec.loader.exec_module(module)
        allowed = {field.name for field in dataclasses.fields(module.Task)}
        for task in checks.descriptors():
            self.assertFalse(task.keys() - allowed)
            module.Task(**task)

    def test_tooling_cli_returns_all_groups_without_a_shared_import_context(self):
        result = subprocess.run([sys.executable, '-B', str(checks.ROOT / 'verification/tools/checks.py'),
                                 'describe', '--tooling', '--json'], cwd=checks.ROOT,
                                text=True, capture_output=True, check=True)
        mapping = json.loads(result.stdout)
        self.assertIn('tests/verification/test_check_inputs.py', mapping)
        self.assertIn('verification/docs/workstreams/minima-bytes-batch10.md',
                      mapping['tests/verification/test_minima_bytes.py'])
        self.assertTrue(all(isinstance(paths, list) and paths for paths in mapping.values()))

    def test_tooling_uses_the_same_component_inventory(self):
        paths = checks.tooling_inputs('tests/verification/test_minima_bytes.py')
        self.assertIn('verification/docs/workstreams/minima-bytes-batch10.md', paths)
        self.assertIn('verification/tools/minima_bytes.py', paths)

    def test_unclassified_scope_keeps_a_conservative_sdk_boundary(self):
        paths = checks._component_inputs('unclassified', {})
        self.assertIn('cdk-rsx/crates/**', paths)
        self.assertIn('verification/proofs/unclassified/**', paths)

    def test_input_paths_are_normalized_without_following_tool_symlinks(self):
        path = checks.ROOT / 'verification/../cdk-rsx/Cargo.toml'
        self.assertEqual(checks._relative(path), 'cdk-rsx/Cargo.toml')
        with self.assertRaisesRegex(ValueError, 'leaves its source tree'):
            checks._relative(checks.ROOT / '../outside/source.rs')

    def test_path_inventory_rejects_an_external_source(self):
        with self.assertRaisesRegex(ValueError, 'leaves its source tree'):
            checks._relative(Path('/outside/sdk.rs'))


class SourceAdmission(unittest.TestCase):
    def test_actual_source_audit_reports_no_solver_claim(self):
        result = checks.audit('minima-bytes')
        self.assertEqual(result['kind'], 'source-admission')
        self.assertGreater(result['authoredFiles'], 0)
        self.assertEqual(result['componentGuard'], 'minima_bytes.audit_source')
        self.assertIn('no solver proof', result['claim'])

    def test_new_unchecked_assumption_fails_the_existing_premise_gate(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            component = root / 'model'
            component.mkdir()
            source = component / 'proof.rs'
            source.write_text('fn proof() { assume(true); }\n')
            with patch.object(checks, 'PROOFS', root), patch.object(checks, 'components', return_value=['model']), \
                    patch.object(checks, '_authored_files', return_value=[source]):
                with self.assertRaisesRegex(RuntimeError, 'unchecked constructs changed'):
                    checks.audit('model')

    def test_changed_component_source_refusal_is_not_swallowed(self):
        module = SimpleNamespace(audit_source=lambda: (_ for _ in ()).throw(RuntimeError('source mismatch')))
        actual_import = importlib.import_module
        def selected(name):
            return module if name == 'component_guard' else actual_import(name)
        with patch.dict(checks._SOURCE_GUARDS, {'minima-bytes': ('component_guard', 'audit_source')}), \
                patch.object(checks.importlib, 'import_module', side_effect=selected):
            with self.assertRaisesRegex(RuntimeError, 'source mismatch'):
                checks.audit('minima-bytes')

    def test_empty_source_area_does_not_pass_admission(self):
        with patch.object(checks, 'components', return_value=['new-model']), \
                patch.object(checks, '_authored_files', return_value=[]):
            with self.assertRaisesRegex(RuntimeError, 'No supported authored source-admission inputs'):
                checks.audit('new-model')

    def test_unknown_component_is_not_a_zero_test_pass(self):
        with self.assertRaisesRegex(ValueError, 'Unknown proof source area'):
            checks.audit('unregistered')


if __name__ == '__main__':
    unittest.main()
