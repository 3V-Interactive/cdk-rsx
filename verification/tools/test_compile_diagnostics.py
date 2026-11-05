"""Complete expected compiler failures cannot hide an independent backend failure."""
from contextlib import ExitStack, redirect_stdout
import io
import json
from pathlib import Path
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

import creusot
import creusot_frontend as frontend
import provider_resource as provider
import resource_admission as resource


SUMMARY = 'error: could not compile `page-pool-creusot` due to 1 previous error\n'
FATAL = (
    "thread 'rustc' panicked at backend.rs:1\n", '  thread panicked at backend.rs:1\n',
    'LLVM ERROR: unrelated crash\n', 'FATAL: unrelated failure\n',
    '\x1b[31mLLVM ERROR: colored crash\x1b[0m\n', 'Segmentation fault (core dumped)\n',
    'Error: unrelated tool failure\n',
    json.dumps({'level': 'error', 'message': 'Rust JSON error'}) + '\n',
    *[json.dumps({'reason': 'compiler-message', 'message': {'level': level}}) + '\n'
      for level in ('error', 'fatal', 'ice')],
)
BENIGN = ('warning: error: panic words in warning text\n' +
    json.dumps({'reason': 'compiler-message', 'message': {'level': 'warning',
        'children': [{'level': 'error'}]}}) + '\n' +
    json.dumps({'reason': 'symbolic-property', 'message': {'level': 'error'}}) + '\n')


def erasure_log(target):
    return 'error: failed #[erasure] check for ' + target + '\n mismatched statement\n' + SUMMARY


class CompileDiagnostics(unittest.TestCase):
    def check_faults(self, log, consume):
        consume(log)
        consume('\x1b[31m' + log + '\x1b[0m' + BENIGN)
        for fault in FATAL:
            with self.subTest(fault=fault), self.assertRaises(RuntimeError):
                consume(log + fault)

    def test_exact_astra_provider_and_frontend_witness(self):
        log = erasure_log("native::proof::<impl native::VecBacking<'_>>::pages_proof")
        self.check_faults(log, lambda text: provider.validate_compile_control(text, 1, 'erasure'))
        self.check_faults(log, lambda text: frontend.require_rejection(text, 'failed #[erasure] check'))

    def test_actual_core_and_native_erasure_targets_require_exact_exit(self):
        targets = [item[3] for item in creusot.ERASURE_CONTROLS.values()]
        targets += ["native::growth::<impl native::VecBacking<'_>>::grow_to_proof",
                    "native::zero::<impl native::VecBacking<'_>>::zero_proof"]
        for target in targets:
            with self.subTest(target=target):
                log = erasure_log(target) + 'Error: Compilation failed\n'
                self.check_faults(log, lambda text: creusot.require_erasure_rejection(text, 1, target))
                for code in (0, 2, -11, True):
                    with self.assertRaises(RuntimeError):
                        creusot.require_erasure_rejection(log, code, target)

    def test_provider_borrow_context_keeps_its_designated_error(self):
        log = ('error[E0499]: cannot borrow `*backing.0` as mutable more than once at a time\n'
               'first borrow later used here\n' + SUMMARY)
        self.check_faults(log, lambda text: provider.validate_compile_control(text, 1, 'alias'))

    def test_frontend_complete_compile_failure_needs_exit_one(self):
        log = erasure_log('proof::checked_byte')
        self.check_faults(log, lambda text: frontend.require_compile_rejection(text, 1, 'proof::checked_byte'))
        for code in (0, 2, -11, True):
            with self.assertRaises(RuntimeError):
                frontend.require_compile_rejection(log, code, 'proof::checked_byte')
        for extra in ('error: unrelated compiler error\n',
                      'error: could not compile `x` due to 2 previous errors\n'):
            with self.assertRaises(RuntimeError):
                frontend.require_rejection(log + extra, 'proof::checked_byte')

    def test_frontend_wrong_tag_exact_diagnostics_and_exit(self):
        log = "Goal Coma.vc_checked_byte: failed\nError: 1 unproved file\nError: 'why3find prove' failed\n"
        self.check_faults(log, lambda text: frontend.require_wrong_tag_rejection(text, 1))
        for code in (0, 2, -11, True):
            with self.assertRaises(RuntimeError):
                frontend.require_wrong_tag_rejection(log, code)
        for change in (log.replace('vc_checked_byte', 'vc_unrelated'),
                       log + 'Goal Coma.vc_unrelated: failed\n',
                       log.replace('1 unproved file', '2 unproved files')):
            with self.assertRaises(RuntimeError):
                frontend.require_wrong_tag_rejection(change, 1)

    def test_resource_exact_error_and_source_location_stay_required(self):
        for mode, anchor, primary, detail in (
            ('erasure', '    pub(super) fn base_observation(&self) -> *mut u8 { core::ptr::null_mut() }',
             "error: failed #[erasure] check for page_pool::proof::provider::resource_admission::<impl page_pool::borrowed_backing::BorrowedBacking<'_>>::base_observation",
             '#[erasure] expression (std::ptr::null_mut[u8])\ntarget expression (Deref)\n'),
            ('overlap', '    let unique = unsafe { Perm::as_mut(pointer, ghost!(&mut *permission.inner)) };',
             'error[E0502]: cannot borrow `permission` as mutable', ''),
            ('duplicate', '    let second = ghost!(&mut *permission.inner);',
             'error[E0499]: cannot borrow `permission` as mutable', ''),
        ):
            with self.subTest(mode=mode), tempfile.TemporaryDirectory() as temporary:
                source = Path(temporary) / 'src/resource_admission.rs'
                source.parent.mkdir()
                source.write_text(anchor + '\n')
                log = primary + '\n --> ' + str(source) + ':1:1\n' + anchor + '\n' + detail + SUMMARY
                self.check_faults(log, lambda text: resource.compilation_rejection(mode, text, 1, source))

    def test_frontend_pipeline_refuses_wrong_exit_despite_expected_log(self):
        for code in (0, 2, -11):
            with self.subTest(code=code), tempfile.TemporaryDirectory(dir=creusot.TEMP) as temporary, ExitStack() as mocks:
                folder = Path(temporary)
                cache = folder / 'cache'
                (cache / 'cargo-home').mkdir(parents=True)
                mocks.enter_context(patch.object(frontend, 'CACHE', cache))
                mocks.enter_context(patch.object(creusot, 'TEMP', folder))
                mocks.enter_context(patch.object(creusot, 'validate_source'))
                mocks.enter_context(patch.object(creusot, 'validate_binaries', return_value={}))
                mocks.enter_context(patch.object(creusot, 'git', return_value='fixture-source'))
                inventory = SimpleNamespace(verify=lambda: None)
                mocks.enter_context(patch.object(frontend.creusot_report, 'goal_inventory', return_value=inventory))
                mocks.enter_context(patch.object(frontend, 'check_reports', return_value={}))
                def invoke(argv, *, cwd, stdout, **kwargs):
                    label = Path(cwd).name
                    if label == 'erasure':
                        stdout.write(erasure_log('proof::checked_byte'))
                        return SimpleNamespace(returncode=code)
                    if label == 'wrong-tag' and '--only=prove' in argv:
                        stdout.write("Goal Coma.vc_checked_byte: failed\nError: 1 unproved file\nError: 'why3find prove' failed\n")
                        return SimpleNamespace(returncode=1)
                    return SimpleNamespace(returncode=0)
                mocks.enter_context(patch.object(frontend.subprocess, 'run', side_effect=invoke))
                with redirect_stdout(io.StringIO()), self.assertRaisesRegex(RuntimeError, 'exit code one'):
                    frontend.run()


if __name__ == '__main__':
    unittest.main()
