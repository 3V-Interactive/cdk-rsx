"""Synthetic compiler/executable IO tests; never execute a production compiler."""
from contextlib import ExitStack, redirect_stdout
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch
import copy
import json
import io
import tempfile
import unittest

import creusot
import creusot_index
import creusot_perm_place
import native_witness as native


class NativeWitnessAdmission(unittest.TestCase):
    def setUp(self):
        stack = ExitStack()
        self.addCleanup(stack.close)
        self.root = Path(stack.enter_context(tempfile.TemporaryDirectory(dir=creusot.TEMP)))
        self.compiler = self.root / 'rustc'
        self.source = self.root / 'source.rs'
        self.sentinel = 'EXACT_NATIVE_WITNESS'
        self.witnesses = ((self.source, self.sentinel),)
        self.paths = [self.source, *native.INPUTS]
        self.version = native.equality_bridge.VERSIONS['production']
        self.mutation = None
        self.stdout = None
        self.compile_code = self.run_code = 0
        self.counter = 0
        stack.enter_context(patch.dict(native.os.environ, {'EQUALITY_PRODUCTION_RUSTC': str(self.compiler)}))
        sdk = creusot.ROOT / 'cdk-rsx'
        stack.enter_context(patch.object(creusot, 'git', side_effect=lambda repo, *args:
            '' if 'status' in args else ('2' if repo == sdk else '1') * 40))
        self.process = stack.enter_context(patch.object(native.subprocess, 'run', side_effect=self.simulate))

    def simulate(self, argv, **kwargs):
        if '--version' in argv:
            if self.mutation == 'during-version': self.compiler.write_bytes(b'changed compiler')
            return SimpleNamespace(returncode=0, stdout=self.version + '\n', stderr='')
        directory = Path(kwargs['cwd'])
        if '-o' in argv:
            artifact = Path(argv[argv.index('-o') + 1])
            artifact.write_bytes(b'compiled native fixture')
            artifact.chmod(0o755)
            kwargs['stderr'].write(b'ordinary compiler warning\n')
            if self.mutation == 'source-during-compile': self.source.write_text('changed source\n')
            if self.mutation == 'staged-during-compile': (directory / 'witness.rs').write_text('changed staging\n')
            if self.mutation == 'compiler-during-compile': self.compiler.write_bytes(b'changed compiler')
            return SimpleNamespace(returncode=self.compile_code)
        kwargs['stdout'].write((self.sentinel + '\n').encode() if self.stdout is None else self.stdout)
        kwargs['stderr'].write(b'caught panic diagnostic is intentionally allowed\n')
        if self.mutation == 'artifact-during-run': Path(argv[0]).write_bytes(b'changed artifact')
        if self.mutation == 'compiler-during-run': self.compiler.write_bytes(b'changed compiler')
        if self.mutation == 'compile-log-during-run': (directory / 'compile.stderr').write_text('changed log\n')
        return SimpleNamespace(returncode=self.run_code)

    def qualify(self):
        self.compiler.write_bytes(b'preprovisioned compiler identity')
        self.compiler.chmod(0o755)
        self.source.write_text('fn main() { /* authored synthetic source */ }\n')
        self.before = native.snapshot(self.paths)
        self.counter += 1
        return native.qualify(self.root / ('run-' + str(self.counter)), self.witnesses, self.paths, self.before)

    def test_complete_compile_run_records_bind_all_streams_and_allow_panic_stderr(self):
        ticket = self.qualify()
        native.verify(ticket, self.witnesses, self.paths, self.before)
        self.assertEqual(ticket['qualification']['compiler']['path'], str(self.compiler.resolve()))
        self.assertEqual(ticket['qualification']['checkout'], {'factory': '1'*40, 'sdk': '2'*40})
        record = next(iter(ticket['qualification']['witnesses'].values()))
        self.assertEqual(set(record['files']), set(native.FILES))
        compile_call = next(call for call in self.process.call_args_list if '-o' in call.args[0])
        self.assertIn('-Cpanic=unwind', compile_call.args[0])
        self.assertIn(native.equality_bridge.TARGET, compile_call.args[0])

    def test_missing_wrong_version_and_changed_identity_during_version_fail(self):
        with self.assertRaisesRegex(RuntimeError, 'Missing preprovisioned'): native.compiler_identity()
        self.process.assert_not_called()
        self.version = 'rustc wrong version'
        with self.assertRaisesRegex(RuntimeError, 'Wrong production compiler'): self.qualify()
        self.version = native.equality_bridge.VERSIONS['production']
        self.mutation = 'during-version'
        with self.assertRaisesRegex(RuntimeError, 'identity capture'): self.qualify()

    def test_source_staging_artifact_compiler_and_log_drift_fail(self):
        for mutation in ('source-during-compile', 'staged-during-compile', 'compiler-during-compile',
                         'artifact-during-run', 'compiler-during-run', 'compile-log-during-run'):
            self.mutation = mutation
            with self.subTest(mutation=mutation), self.assertRaisesRegex(RuntimeError, 'changed'):
                self.qualify()

    def test_compile_failure_run_failure_or_any_sentinel_difference_fails(self):
        self.compile_code = 1
        with self.assertRaisesRegex(RuntimeError, 'compilation failed'): self.qualify()
        self.compile_code, self.run_code = 0, 1
        with self.assertRaisesRegex(RuntimeError, 'failed or returned wrong sentinel'): self.qualify()
        self.run_code = 0
        for stdout in (b'', self.sentinel.encode(), (self.sentinel + '\nextra\n').encode()):
            self.stdout = stdout
            with self.subTest(stdout=stdout), self.assertRaisesRegex(RuntimeError, 'wrong sentinel'): self.qualify()

    def test_consumer_rechecks_artifacts_source_compiler_and_receipt(self):
        ticket = self.qualify()
        directory = Path(ticket['output']) / self.source.stem
        for path in [self.compiler, self.source, Path(ticket['output']) / 'native.json',
                     *[directory / name for name in native.FILES]]:
            original = path.read_bytes()
            try:
                path.write_bytes(original + b'changed')
                with self.subTest(path=path.name), self.assertRaises(RuntimeError):
                    native.verify(ticket, self.witnesses, self.paths, self.before)
            finally: path.write_bytes(original)
        for invalid in (None, False, '', 'g'*64):
            changed = copy.deepcopy(ticket)
            changed['record_sha256'] = invalid
            with self.assertRaisesRegex(RuntimeError, 'record changed'):
                native.verify(changed, self.witnesses, self.paths, self.before)

    def test_equal_content_symlinks_do_not_replace_artifacts(self):
        ticket = self.qualify()
        path = Path(ticket['output']) / self.source.stem / 'witness.rs'
        replacement = self.root / 'replacement.rs'
        path.rename(replacement)
        path.symlink_to(replacement)
        with self.assertRaisesRegex(RuntimeError, 'artifacts changed'):
            native.verify(ticket, self.witnesses, self.paths, self.before)


class ExecutableSeal(unittest.TestCase):
    def test_changed_same_content_link_and_lost_execute_permission_are_rejected(self):
        with tempfile.TemporaryDirectory() as temporary:
            path = Path(temporary) / 'witness'
            path.write_bytes(b'compiled witness')
            path.chmod(0o700)
            expected = native.executable_hash(path)
            path.write_bytes(b'changed artifact')
            with self.assertRaisesRegex(RuntimeError, 'executable changed'):
                native.executable_hash(path, expected)
            path.write_bytes(b'compiled witness')
            path.chmod(0o600)
            with self.assertRaisesRegex(RuntimeError, 'substituted'):
                native.executable_hash(path, expected)
            path.chmod(0o700)
            saved = path.with_name('original')
            path.rename(saved)
            path.symlink_to(saved)
            with self.assertRaisesRegex(RuntimeError, 'substituted'):
                native.executable_hash(path, expected)


class NativeWitnessDispatch(unittest.TestCase):
    def test_index_and_perm_runners_require_all_three_native_sources(self):
        with patch.object(creusot_index, 'qualify') as qualify:
            creusot_index.run()
            self.assertEqual(qualify.call_args.kwargs['native_witnesses'], creusot_index.NATIVE_WITNESSES)
            self.assertEqual(len(creusot_index.NATIVE_WITNESSES), 1)
            creusot_perm_place.run()
            witnesses = qualify.call_args.kwargs['native_witnesses']
            self.assertEqual({path.name for path, _ in witnesses}, {'perm_callee_native.rs', 'perm_places_native.rs'})

    def test_native_producer_inputs_and_ticket_reach_later_case_consumption(self):
        with tempfile.TemporaryDirectory(dir=creusot.TEMP) as directory, ExitStack() as mocks:
            temp = Path(directory)
            fixture, witness = temp / 'fixture.rs', temp / 'native.rs'
            fixture.write_text('mod proof { fn checked() {} }\n')
            witness.write_text('fn main() {}\n')
            witnesses = ((witness, 'NATIVE_SENTINEL'),)
            ticket = {'synthetic': 'producer ticket'}
            def qualify_native(output, actual, paths, before):
                self.assertEqual(actual, witnesses)
                self.assertTrue(set(native.INPUTS) | {witness} <= set(paths))
                self.assertEqual(before, native.snapshot(paths))
                return ticket
            mocks.enter_context(patch.object(creusot, 'TEMP', temp))
            mocks.enter_context(patch.object(creusot, 'validate_source'))
            mocks.enter_context(patch.object(creusot, 'validate_binaries', return_value={'fixture': 'pinned'}))
            mocks.enter_context(patch.object(creusot, 'git', return_value='1'*40))
            producer = mocks.enter_context(patch.object(native, 'qualify', side_effect=qualify_native))
            consumer = mocks.enter_context(patch.object(native, 'verify'))
            mocks.enter_context(patch.object(creusot_index.subprocess, 'run', return_value=SimpleNamespace(returncode=0)))
            with redirect_stdout(io.StringIO()):
                creusot_index.qualify(fixture, ('checked',),
                    lambda source: [('effects', source, 'proof', None)], native_witnesses=witnesses)
            producer.assert_called_once()
            consumer.assert_called_once()
            self.assertEqual(consumer.call_args.args[:2], (ticket, witnesses))


if __name__ == '__main__':
    unittest.main()
