"""Execution-boundary mutation controls using real receipts and staged fixtures."""
from contextlib import ExitStack, redirect_stdout
from functools import partial
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch
import io
import json
import os
import tempfile
import unittest

import kani
import run_receipt
import target_configs as targets
import verus
from test_verus import report


class RunState:
    def __init__(self):
        self.factory = 'factory'
        self.sdk = 'sdk'
        self.factory_status = ''
        self.sdk_status = ''
        self.native = 0
        self.host = 0
        self.actions = 0
        self.tool_changed = False
        self.hook = lambda phase, output: None

    def git(self, root, args, **kwargs):
        sdk = Path(args[2]) == root / 'cdk-rsx'
        return (self.sdk if sdk else self.factory) if args[3:] == ['rev-parse', 'HEAD'] else (
            self.sdk_status if sdk else self.factory_status)


def substitute(path):
    other = path.with_name(path.name + '.same')
    path.rename(other)
    path.symlink_to(other)


class VerusExecutionAdmission(unittest.TestCase):
    def execute(self, state):
        with tempfile.TemporaryDirectory(dir=verus.TEMP) as directory, ExitStack() as stack:
            temporary = Path(directory)
            proofs = temporary / 'proofs'
            proofs.mkdir()
            for filename, *_ in verus.SUITES.values():
                (proofs / filename).write_bytes((verus.PROOFS / filename).read_bytes())
            product = temporary / 'product.rs'
            product.write_bytes(verus.PRODUCT.read_bytes())
            def installed():
                if state.tool_changed:
                    raise RuntimeError('Installed tool changed')
            def launch(args, **kwargs):
                source = Path(args[1])
                output = source.parent.parent
                state.actions += 1
                suite = 'words' if source.name == 'word_lemmas.rs' else 'authority'
                negative = source.parent.name.endswith('-negative')
                # Both future cases must already exist when the first tool runs.
                self.assertTrue((output / 'authority-negative/authority.rs').is_file())
                value = report(suite, negative)
                kwargs['stdout'].write(json.dumps(value))
                if negative:
                    marker = 'ensures owner_pair(word, slot) <= 2,' if suite == 'words' else '{ assert(false); }'
                    diagnostic = verus.MUTATIONS[suite][2]
                    kwargs['stderr'].write('error: ' + diagnostic + '\n   --> ' + str(source)
                        + ':1:1\n' + marker + '\nerror: aborting due to 1 previous error\n')
                state.hook('proof', output)
                return SimpleNamespace(returncode=1 if negative else 0)
            stack.enter_context(redirect_stdout(io.StringIO()))
            stack.enter_context(patch.object(verus, 'TEMP', temporary))
            stack.enter_context(patch.object(verus, 'PROOFS', proofs))
            stack.enter_context(patch.object(verus, 'PRODUCT', product))
            stack.enter_context(patch.object(verus, 'environment', return_value={}))
            stack.enter_context(patch.object(verus, 'validate_install', side_effect=installed))
            stack.enter_context(patch.object(run_receipt.subprocess, 'check_output', side_effect=partial(state.git, verus.ROOT)))
            stack.enter_context(patch.object(verus.subprocess, 'run', side_effect=launch))
            output = verus.run(180)
            self.assertEqual(state.actions, 4)
            metadata = json.loads((output / 'inputs.json').read_text())
            self.assertEqual(len(metadata['staged']), 8)
            self.assertEqual(set(json.loads((output / 'summary.json').read_text())),
                             {'words', 'words-negative', 'authority', 'authority-negative'})

    def test_all_four_cases_pass_under_original_receipt(self):
        self.execute(RunState())

    def test_post_action_mutations_are_refused(self):
        for mutation in ('metadata', 'metadata-link', 'future-source', 'future-link',
                         'command', 'factory', 'sdk', 'factory-dirty', 'sdk-dirty', 'tool'):
            state = RunState()
            def change(phase, output):
                if state.actions != 1:
                    return
                if mutation == 'metadata': (output / 'inputs.json').write_text('{}')
                elif mutation == 'metadata-link': substitute(output / 'inputs.json')
                elif mutation == 'future-source': (output / 'authority-negative/authority.rs').write_text('changed')
                elif mutation == 'future-link': substitute(output / 'authority-negative/authority.rs')
                elif mutation == 'command': (output / 'authority-negative/command.json').write_text('[]')
                elif mutation == 'factory': state.factory = 'changed'
                elif mutation == 'sdk': state.sdk = 'changed'
                elif mutation == 'factory-dirty': state.factory_status = ' M source'
                elif mutation == 'sdk-dirty': state.sdk_status = ' M source'
                else: state.tool_changed = True
            state.hook = change
            with self.subTest(mutation=mutation), self.assertRaises(RuntimeError):
                self.execute(state)
            self.assertEqual(state.actions, 1)

    def test_dirty_entry_precedes_authentication(self):
        for which in ('factory_status', 'sdk_status'):
            state = RunState()
            setattr(state, which, ' M source')
            with patch.object(run_receipt.subprocess, 'check_output', side_effect=partial(state.git, verus.ROOT)), \
                 patch.object(verus, 'validate_install') as authenticate:
                with self.assertRaises(RuntimeError):
                    verus.run(180)
                authenticate.assert_not_called()


class TargetProofAdmission(unittest.TestCase):
    def execute(self, state):
        with tempfile.TemporaryDirectory() as directory, ExitStack() as stack:
            root = Path(directory)
            seed = root / 'input.rs'
            seed.write_text('source')
            def launch(args, **kwargs):
                state.actions += 1
                output = Path(args[args.index('--export-json') + 1]).parent
                (output / 'result.json').write_text('{}')
                state.hook('proof', output)
                return SimpleNamespace(returncode=0)
            stack.enter_context(redirect_stdout(io.StringIO()))
            stack.enter_context(patch.object(tempfile, 'tempdir', str(root)))
            stack.enter_context(patch.object(targets, 'ROOT', root))
            stack.enter_context(patch.object(targets, 'all_inputs', return_value=[seed]))
            stack.enter_context(patch.object(kani, 'TEMP', root / 'proof-output'))
            stack.enter_context(patch.object(kani, 'environment', return_value={}))
            stack.enter_context(patch.object(kani.kani_install, 'capture', return_value={'tool': 'fixed'}))
            stack.enter_context(patch.object(kani.kani_install, 'verify'))
            stack.enter_context(patch.object(run_receipt.subprocess, 'check_output', side_effect=partial(state.git, root)))
            stack.enter_context(patch.object(targets.subprocess, 'run', side_effect=launch))
            consume = stack.enter_context(patch.object(kani, 'validate_run', return_value={}))
            targets.run_kani()
            consume.assert_called_once()

    def test_clean_proof_pipeline(self):
        self.execute(RunState())

    def test_proof_input_metadata_and_checkout_changes_refuse_consumption(self):
        for mutation in ('metadata', 'metadata-link', 'stage', 'stage-link',
                         'factory', 'sdk', 'factory-dirty', 'sdk-dirty'):
            state = RunState()
            def change(phase, output):
                if mutation == 'metadata': (output / 'inputs.json').write_text('{}')
                elif mutation == 'metadata-link': substitute(output / 'inputs.json')
                elif mutation == 'stage': (output / 'runtime.rs').write_text('changed')
                elif mutation == 'stage-link': substitute(output / 'runtime.rs')
                elif mutation == 'factory': state.factory = 'changed'
                elif mutation == 'sdk': state.sdk = 'changed'
                elif mutation == 'factory-dirty': state.factory_status = ' M source'
                else: state.sdk_status = ' M source'
            state.hook = change
            with self.subTest(mutation=mutation), self.assertRaises(RuntimeError): self.execute(state)
            self.assertEqual(state.actions, 1)

    def test_dirty_entry_is_refused_before_tool_work(self):
        for entry in ('proof', 'compiled'):
            for which in ('factory_status', 'sdk_status'):
                state = RunState()
                setattr(state, which, ' M source')
                with self.subTest(entry=entry, which=which), ExitStack() as stack:
                    stack.enter_context(patch.object(run_receipt.subprocess, 'check_output', side_effect=partial(state.git, targets.ROOT)))
                    authenticate = stack.enter_context(patch.object(kani.kani_install, 'capture'))
                    compiler = stack.enter_context(patch.object(targets, 'compiler_identity'))
                    with self.assertRaises(RuntimeError):
                        targets.run_kani() if entry == 'proof' else targets.run_targets(Path('/missing'))
                    authenticate.assert_not_called()
                    compiler.assert_not_called()


class TargetExecutionAdmission(unittest.TestCase):
    def execute(self, state, host=False):
        with tempfile.TemporaryDirectory() as directory, ExitStack() as stack:
            root = Path(directory)
            temporary = root / 'output'
            temporary.mkdir()
            source = root / 'input.rs'
            source.write_text('source')
            compiler = root / 'rustc'
            compiler.write_bytes(b'compiler')
            compiler.chmod(0o755)
            node = root / 'node'
            pic = root / 'pic'
            for tool in (node, pic):
                tool.write_bytes(tool.name.encode())
                tool.chmod(0o755)
            dependencies = root / 'tests/pocketic/node_modules'
            dependencies.mkdir(parents=True)
            (dependencies / 'package.json').write_text('{}')
            def output_for_artifact(path):
                return path.parent.parent
            def command(args, **kwargs):
                if args[0] == 'git':
                    return state.git(root, args, **kwargs)
                path = Path(args[0])
                if args[-1] == '--version':
                    return (targets.equality_bridge.VERSIONS['production'] if path == compiler else 'v20.0.0') + '\n'
                self.assertEqual(path.name, 'header')
                state.native += 1
                state.hook('native', output_for_artifact(path))
                return '[64, 1, 1, 1, 0, 1]\n'
            def compile_only(args, log, env, output):
                state.actions += 1
                self.assertNotIn('LD_LIBRARY_PATH', env)
                self.assertTrue((output / 'protected-overflow.rs').is_file())
                args = list(map(str, args))
                if '--crate-name' in args and args[args.index('--crate-name') + 1] == 'bad_config':
                    log.write('error[E0080]: evaluation panicked: NEGATIVE_CONFIG_ADMISSION\n'
                              'error: aborting due to 1 previous error\n')
                    state.hook('compile', output)
                    return SimpleNamespace(returncode=1)
                artifact = Path(args[args.index('-o') + 1])
                artifact.write_bytes(b'artifact')
                artifact.chmod(0o755)
                state.hook('wasm-compile' if 'wasm32-unknown-unknown' in args else 'compile', output)
                return SimpleNamespace(returncode=0)
            def host_run(args, **kwargs):
                self.assertEqual(Path(args[0]), node)
                state.host += 1
                self.assertEqual(Path(args[4]).parent, Path('/tmp'))
                self.assertEqual(kwargs['env'].get('LD_LIBRARY_PATH'), os.environ.get('LD_LIBRARY_PATH'))
                state.hook('host', Path(args[3]).parent.parent)
                return SimpleNamespace(returncode=0, stdout=json.dumps({
                    'status': 'EXECUTED_WASM32_HEADER_WITNESS', 'response': [32, 1, 1, 0, 1, 1]}) + '\n')
            stack.enter_context(redirect_stdout(io.StringIO()))
            stack.enter_context(patch.object(tempfile, 'tempdir', str(root)))
            stack.enter_context(patch.object(targets, 'ROOT', root))
            stack.enter_context(patch.object(kani, 'TEMP', temporary))
            stack.enter_context(patch.object(targets, 'all_inputs', return_value=[source]))
            stack.enter_context(patch.object(run_receipt.subprocess, 'check_output', side_effect=command))
            stack.enter_context(patch.object(targets, 'compile_command', side_effect=compile_only))
            stack.enter_context(patch.object(targets.subprocess, 'run', side_effect=host_run))
            stack.enter_context(patch.object(targets.shutil, 'which', return_value=str(node)))
            output = targets.run_targets(compiler, pic if host else None)
            metadata = json.loads((output / 'inputs.json').read_text())
            observations = json.loads((output / 'observations.json').read_text())
            self.assertEqual(metadata['factory'], 'factory')
            self.assertNotIn('nativeResponse', metadata)
            self.assertEqual(observations['nativeResponse'], '[64, 1, 1, 1, 0, 1]')
            self.assertEqual(state.native, 1)
            self.assertEqual(state.host, int(host))

    def test_clean_native_and_wasm_pipelines(self):
        for host in (False, True):
            with self.subTest(host=host): self.execute(RunState(), host)

    def test_input_and_tool_drift_are_refused_before_consumption(self):
        for mutation in ('metadata', 'metadata-link', 'future-source', 'future-link',
                         'factory', 'sdk', 'factory-dirty', 'sdk-dirty', 'compiler'):
            state = RunState()
            def change(phase, output):
                if state.actions != 1: return
                if mutation == 'metadata': (output / 'inputs.json').write_text('{}')
                elif mutation == 'metadata-link': substitute(output / 'inputs.json')
                elif mutation == 'future-source': (output / 'protected-overflow.rs').write_text('changed')
                elif mutation == 'future-link': substitute(output / 'protected-overflow.rs')
                elif mutation == 'factory': state.factory = 'changed'
                elif mutation == 'sdk': state.sdk = 'changed'
                elif mutation == 'factory-dirty': state.factory_status = ' M source'
                elif mutation == 'sdk-dirty': state.sdk_status = ' M source'
                else: (output.parents[2] / 'rustc').write_bytes(b'changed')
            state.hook = change
            with self.subTest(mutation=mutation), self.assertRaises(RuntimeError): self.execute(state)
            self.assertEqual(state.native, 0)

    def test_native_artifact_is_sealed_before_execution(self):
        for mutation in ('symlink', 'not-executable'):
            state = RunState()
            def change(phase, output):
                header = output / 'x86_64-unknown-linux-gnu/header'
                if not header.exists(): return
                if mutation == 'symlink': substitute(header)
                else: header.chmod(0o644)
            state.hook = change
            with self.subTest(mutation=mutation), self.assertRaises(RuntimeError): self.execute(state)
            self.assertEqual(state.native, 0)

    def test_executed_native_artifact_stays_sealed_across_later_phases(self):
        for mutation in ('after-native', 'during-wasm'):
            state = RunState()
            def change(phase, output):
                if phase == ('native' if mutation == 'after-native' else 'wasm-compile'):
                    (output / 'x86_64-unknown-linux-gnu/header').write_bytes(b'changed')
            state.hook = change
            with self.subTest(mutation=mutation), self.assertRaises(RuntimeError): self.execute(state)
            self.assertEqual(state.native, 1)

    def test_wasm_and_host_inputs_remain_sealed(self):
        for mutation in ('wasm', 'node', 'pic', 'dependencies'):
            state = RunState()
            def change(phase, output):
                if phase != 'host': return
                root = output.parents[2]
                path = {'wasm': output / 'wasm32-unknown-unknown/header.wasm',
                        'node': root / 'node', 'pic': root / 'pic',
                        'dependencies': root / 'tests/pocketic/node_modules/package.json'}[mutation]
                path.write_bytes(b'changed')
            state.hook = change
            with self.subTest(mutation=mutation), self.assertRaises(RuntimeError): self.execute(state, True)
            self.assertEqual(state.host, 1)


if __name__ == '__main__':
    unittest.main()
