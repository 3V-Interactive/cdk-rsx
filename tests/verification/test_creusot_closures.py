"""Effective configuration and input seals must match the closure invocation."""
from contextlib import ExitStack, redirect_stdout
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch
import io
import tempfile
import unittest

import creusot
import creusot_closures as closures
import creusot_frontend as frontend


class EffectiveEnvironment(unittest.TestCase):
    def test_frontend_and_closures_inherit_the_gated_why3_config(self):
        class EnvironmentChecked(Exception):
            pass

        for runner in (frontend, closures):
            with self.subTest(runner=runner.__name__), tempfile.TemporaryDirectory(dir=creusot.TEMP) as directory, ExitStack() as mocks:
                temp = Path(directory)
                cache = temp / 'private-cache'
                (cache / 'cargo-home').mkdir(parents=True)
                mocks.enter_context(patch.object(runner, 'CACHE', cache))
                mocks.enter_context(patch.object(creusot, 'TEMP', temp))
                mocks.enter_context(patch.object(creusot, 'validate_source'))
                mocks.enter_context(patch.object(creusot, 'validate_binaries',
                                               return_value={'fixture': 'synthetic immutable verifier identity'}))
                mocks.enter_context(patch.object(creusot, 'git', return_value='fixture-source'))

                def inspect(argv, *, env, **kwargs):
                    self.assertEqual(env['XDG_CONFIG_HOME'], str(creusot.INSTALL / 'config'))
                    self.assertEqual(env['CARGO_HOME'], str(cache / 'cargo-home'))
                    self.assertTrue(Path(env['CARGO_TARGET_DIR']).is_relative_to(cache))
                    self.assertTrue(Path(env['XDG_CACHE_HOME']).is_relative_to(cache))
                    self.assertNotIn('WHY3CONFIG', env)
                    self.assertNotIn('WHY3_CONFIG', env)
                    raise EnvironmentChecked

                mocks.enter_context(patch.object(runner.subprocess, 'run', side_effect=inspect))
                with redirect_stdout(io.StringIO()), self.assertRaises(EnvironmentChecked):
                    runner.run()


class ClosureInputAdmission(unittest.TestCase):
    def run_fixture(self, *, mutation=None, previous=False, tool_drift=None):
        with tempfile.TemporaryDirectory(dir=creusot.TEMP) as directory, ExitStack() as mocks:
            temp = Path(directory)
            cache = temp / 'private-cache'
            (cache / 'cargo-home').mkdir(parents=True)
            fixture = temp / 'closures.rs'
            fixture.write_bytes(closures.FIXTURE.read_bytes())
            cases = {name: designated for name, _, designated in closures.variants(fixture.read_text())}
            calls = []

            def simulate(argv, *, cwd, stdout, **kwargs):
                cwd = Path(cwd)
                calls.append(cwd.name)
                self.assertIn('--only=coma', argv)
                self.assertNotIn('--only=prove', argv)
                if mutation is not None and (not previous or cwd.name == 'capture-choice'):
                    target_root = cwd.parent / 'positive' if previous else cwd
                    target = target_root / mutation.removeprefix('symlink:')
                    if mutation.startswith('symlink:'):
                        replacement = target_root / 'replacement'
                        target.rename(replacement)
                        target.symlink_to(replacement)
                    elif mutation == 'extra.rs':
                        target.write_text('fn added_after_staging() {}\n')
                    else:
                        target.write_bytes(target.read_bytes() + b'\n// changed while translating\n')
                designated = cases[cwd.name]
                if designated is not None:
                    if cwd.name.startswith('unsupported-'):
                        stdout.write('error: unsupported syntax for #[erasure] check in proof::checked_binder_pattern\n'
                                     + designated + '\n')
                    else:
                        stdout.write('error: failed #[erasure] check for proof::' + designated + '\n')
                return SimpleNamespace(returncode=int(designated is not None))

            mocks.enter_context(patch.object(closures, 'CACHE', cache))
            mocks.enter_context(patch.object(closures, 'FIXTURE', fixture))
            mocks.enter_context(patch.object(creusot, 'TEMP', temp))
            mocks.enter_context(patch.object(creusot, 'validate_source'))
            mocks.enter_context(patch.object(creusot, 'git', return_value='fixture-source'))
            baseline = {'fixture': 'synthetic immutable verifier identity'}
            identities = [baseline] * (len(cases) + 2)
            if tool_drift == 'first': identities[1:] = [{'changed': 'tool/config'}] * (len(identities) - 1)
            elif tool_drift == 'final': identities[-1] = {'changed': 'tool/config'}
            auth = mocks.enter_context(patch.object(creusot, 'validate_binaries', side_effect=identities))
            mocks.enter_context(patch.object(closures.subprocess, 'run', side_effect=simulate))
            with redirect_stdout(io.StringIO()):
                closures.run()
            self.assertEqual(calls, list(cases))
            self.assertEqual(auth.call_count, len(cases) + 2)

    def test_complete_translation_only_variants_check_tools_each_time_and_finally(self):
        self.run_fixture()

    def test_every_staged_source_manifest_and_config_is_sealed(self):
        for name in ('src/lib.rs', 'Cargo.toml', 'Cargo.lock', 'why3find.json', 'extra.rs'):
            with self.subTest(name=name), self.assertRaisesRegex(RuntimeError, 'Closure staged inputs changed'):
                self.run_fixture(mutation=name)

    def test_equal_content_symlinks_cannot_replace_staged_inputs(self):
        for name in ('src/lib.rs', 'Cargo.toml', 'Cargo.lock', 'why3find.json'):
            with self.subTest(name=name), self.assertRaisesRegex(RuntimeError, 'Closure staged inputs changed'):
                self.run_fixture(mutation='symlink:' + name)

    def test_a_previous_variants_staged_sources_remain_bound(self):
        with self.assertRaisesRegex(RuntimeError, 'Closure staged inputs changed'):
            self.run_fixture(mutation='src/lib.rs', previous=True)

    def test_tool_or_effective_configuration_drift_fails_after_variant_and_finally(self):
        for when in ('first', 'final'):
            with self.subTest(when=when), self.assertRaisesRegex(RuntimeError, 'Closure tool/configuration identity changed'):
                self.run_fixture(tool_drift=when)


if __name__ == '__main__':
    unittest.main()
