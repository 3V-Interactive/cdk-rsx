"""Minima's conditional target witnesses must preserve source and useful work."""
import os
import io
import json
import subprocess
from contextlib import ExitStack, redirect_stdout
from types import SimpleNamespace
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import minima_owner as owner
import minima_targets as target


def execution(mode='fixed'):
    return {'mode': mode, 'directWasm': True, 'pocketIc': True,
            'response': [32, 31 if mode == 'fixed' else 29],
            'work': [{'count': count, 'completed': str(count), 'instructions': str(211 + 71 * count)}
                     for count in (0, 1, 1024, 4096)]}


class MinimaWitnessAdmission(unittest.TestCase):
    def test_source_identity_preserves_historical_and_unified_layouts(self):
        with tempfile.TemporaryDirectory() as temporary:
            repo = Path(temporary)
            def git(*args):
                return subprocess.check_output(['git', '-C', str(repo),
                    '-c', 'user.name=Source fixture', '-c', 'user.email=fixture@example.invalid',
                    *args], text=True).strip()
            git('init', '--quiet')
            originals = {name: ('original ' + name).encode() for name in target.PATHS}
            for name, contents in {**originals, 'Cargo.toml': b'[workspace]\n'}.items():
                path = repo / 'ver1' / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(contents)
            git('add', '.')
            git('commit', '--quiet', '-m', 'Original SDK layout')
            original = git('rev-parse', 'HEAD')
            sdk = repo / 'cdk-rsx'
            sdk.mkdir()
            (repo / 'ver1').rename(sdk / 'ver1')
            changed = {**originals, target.PATHS[0]: b'current unified source'}
            (sdk / 'ver1' / target.PATHS[0]).write_bytes(changed[target.PATHS[0]])
            git('add', '-A')
            git('commit', '--quiet', '-m', 'Unified layout')
            current = git('rev-parse', 'HEAD')
            historical_tree = git('rev-parse', current + ':cdk-rsx')
            for path in list((sdk / 'ver1').iterdir()):
                path.rename(sdk / path.name)
            (sdk / 'ver1').rmdir()
            git('add', '-A')
            git('commit', '--quiet', '-m', 'Flattened SDK layout')
            flattened = git('rev-parse', 'HEAD')
            with patch.object(target, 'SDK', sdk):
                for revision, expected, tree, prefix in (
                        (original, originals, git('rev-parse', original + '^{tree}'), 'ver1/'),
                        (current, changed, historical_tree, 'cdk-rsx/ver1/'),
                        (flattened, changed, git('rev-parse', 'HEAD:cdk-rsx'), 'cdk-rsx/')):
                    with self.subTest(revision=revision):
                        record, blobs = target.sdk_source(revision)
                        self.assertEqual(record['commit'], revision)
                        self.assertEqual(record['tree'], tree)
                        self.assertEqual(record['pathPrefix'], prefix)
                        self.assertEqual(blobs, expected)

    def test_allocator_and_metadata_substitution_requires_exact_source_bindings(self):
        source, library = owner.PRODUCT.read_text(), owner.LIB.read_text()
        owner.source_context(source, library)
        for binding in ('use cdk_rsx_engine_nyxus::{Nyxus, NyxusData};',
                        'type RetainedVec<T> = std::vec::Vec<T, Nyxus>;',
                        'use std::rc::Rc;', 'use core::cell::{Cell, RefCell};'):
            for changed in (source.replace(binding, '// changed binding', 1), source + '\n' + binding):
                with self.subTest(binding=binding), self.assertRaisesRegex(RuntimeError, 'binding changed'):
                    owner.source_context(changed, library)

    def test_full_target_work_is_required(self):
        for mode in ('baseline', 'fixed'):
            target.validate_execution(execution(mode), mode)
        for mutate in (lambda r: r['work'].pop(),
                       lambda r: r['work'].reverse(),
                       lambda r: r['work'][2].update(completed='1023'),
                       lambda r: r['work'][1].update(count=True),
                       lambda r: r.update(response=[64, 31]),
                       lambda r: r.update(directWasm=1),
                       lambda r: r.update(pocketIc=False)):
            value = execution()
            mutate(value)
            with self.subTest(value=value), self.assertRaises(RuntimeError):
                target.validate_execution(value, 'fixed')

    def test_accounting_rejects_noncanonical_or_missing_counters(self):
        for instructions in ('-1', '1.5', '01', '', None, True, 1):
            value = execution()
            value['work'][1]['instructions'] = instructions
            with self.subTest(instructions=instructions), self.assertRaises(RuntimeError):
                target.validate_execution(value, 'fixed')
        for key in execution():
            value = execution()
            del value[key]
            with self.subTest(key=key), self.assertRaises(RuntimeError):
                target.validate_execution(value, 'fixed')

    def test_node_injection_and_shared_cache_environment_are_removed(self):
        names = ('NODE_OPTIONS', 'NODE_PATH', 'NODE_COMPILE_CACHE', 'NODE_V8_COVERAGE')
        with patch.dict(os.environ, {name: '/unrelated' for name in names}):
            env = target.execution_environment()
        self.assertTrue(all(name not in env for name in names))
        self.assertIn('PATH', env)

    def test_host_loader_path_survives_shared_environment_helper(self):
        with patch.dict(os.environ, {'LD_LIBRARY_PATH': '/owner/prepared/lib', 'NODE_OPTIONS': '/unrelated'}):
            env = target.execution_environment()
        self.assertEqual(env['LD_LIBRARY_PATH'], '/owner/prepared/lib')
        self.assertNotIn('NODE_OPTIONS', env)

    def test_existing_target_host_uses_short_state_root_under_private_tmpdir(self):
        with tempfile.TemporaryDirectory() as directory, ExitStack() as stack:
            base = Path(directory)
            output = base / 'outputs'
            output.mkdir()
            compiler, node = base / 'rustc', base / 'node'
            for path in (compiler, node):
                path.write_bytes(path.name.encode())
                path.chmod(0o755)
            modules = base / 'node_modules'
            modules.mkdir()
            resolve = Path.resolve
            def dependency_fixture(path, *args, **kwargs):
                if path == target.ROOT / 'tests/pocketic/node_modules':
                    return modules
                return resolve(path, *args, **kwargs)
            blobs = {target.PATHS[0]: owner.PRODUCT.read_bytes(), target.PATHS[1]: owner.LIB.read_bytes(),
                     target.PATHS[2]: (target.SDK / target.PATHS[2]).read_bytes()}
            def version(args, **kwargs):
                return target.equality_bridge.VERSIONS['production'] if Path(args[0]) == compiler else 'v24.0.0'
            def compile_only(args, log, env, cwd):
                artifact = Path(args[-1])
                artifact.write_bytes(b'artifact')
                artifact.chmod(0o755)
                return SimpleNamespace(returncode=0)
            def execute(args, **kwargs):
                if len(args) == 1:
                    return SimpleNamespace(returncode=0, stdout='31')
                self.assertEqual(Path(args[4]).parent, Path('/tmp'))
                Path(args[-1]).write_text(json.dumps(execution()))
                return SimpleNamespace(returncode=0, stdout='TARGET_HOST_OK')
            stack.enter_context(redirect_stdout(io.StringIO()))
            stack.enter_context(patch.object(tempfile, 'tempdir', str(base)))
            stack.enter_context(patch.object(target.kani, 'TEMP', output))
            stack.enter_context(patch.object(target.run_receipt, 'checkout', return_value={
                'factory': 'factory', 'sdk': 'sdk', 'factory_status': '', 'sdk_status': ''}))
            stack.enter_context(patch.object(target, 'sdk_source', return_value=({'commit': 'fixed'}, blobs)))
            stack.enter_context(patch.object(target.equality_bridge, 'production_compiler', return_value=compiler))
            stack.enter_context(patch.object(target.shutil, 'which', return_value=str(node)))
            stack.enter_context(patch.object(target, 'tree_hash', return_value='dependencies'))
            stack.enter_context(patch.object(Path, 'resolve', dependency_fixture))
            stack.enter_context(patch.object(target, 'verify_dependencies'))
            stack.enter_context(patch.object(target.subprocess, 'check_output', side_effect=version))
            stack.enter_context(patch.object(target.subprocess, 'run', side_effect=execute))
            stack.enter_context(patch.object(target.target_configs, 'compile_command', side_effect=compile_only))
            target.run('fixed', 'HEAD', compiler)

    def test_complete_dependency_tree_and_links_are_sealed(self):
        with tempfile.TemporaryDirectory() as temporary:
            base = Path(temporary)
            sealed = base / 'modules'
            sealed.mkdir()
            source = sealed / 'module.mjs'
            source.write_text('export const value = 1;')
            original = target.tree_hash(sealed)
            source.write_text('export const value = 2;')
            self.assertNotEqual(target.tree_hash(sealed), original)
            outside = base / 'external'
            outside.mkdir()
            (outside / 'loaded.mjs').write_text('outside sealed tree')
            (sealed / 'foreign').symlink_to(outside, target_is_directory=True)
            with self.assertRaisesRegex(RuntimeError, 'leaves its sealed tree'):
                target.tree_hash(sealed)

    def test_unfinished_metadata_probe_cannot_become_a_theorem(self):
        report = {'tools': {'kani': owner.kani.PIN['version'], 'rustc': owner.kani.PIN['rustc_version'],
                           'cbmc': owner.kani.PIN['cbmc_version'] + ' pinned'},
                  'metadata': {'target': owner.kani.PIN['target']},
                  'verification_results': {'summary': {'status': 'incomplete', 'executed': 0,
                       'total_harnesses': 1}, 'results': []}}
        with self.assertRaises(RuntimeError):
            owner.validate_report(report, 'probe', 1)

    def test_same_content_dependency_alias_retargeting_is_rejected(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            first, second, access = root / 'first', root / 'second', root / 'access'
            for folder in (first, second):
                folder.mkdir()
                (folder / 'entry.mjs').write_text('same module bytes')
            access.symlink_to(first, target_is_directory=True)
            expected_hash = target.tree_hash(first)
            target.verify_dependencies(access, first, expected_hash)
            access.unlink()
            access.symlink_to(second, target_is_directory=True)
            with self.assertRaisesRegex(RuntimeError, 'dependency identity changed'):
                target.verify_dependencies(access, first, expected_hash)


if __name__ == '__main__':
    unittest.main()
