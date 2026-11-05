"""Older runner pipelines must reject mutated original inputs, before admission.

These fixtures stage real SDK/proof sources and complete source-derived reports.
Only installed tools and their execution are replaced; they are not proof runs.
"""
from contextlib import ExitStack, redirect_stdout
import io
import json
import os
from pathlib import Path
import subprocess
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

import buddy_induction
import buddy_partition
import global_bins
import kani
import physical
import platform_providers
import platform_targets
import run_receipt
import stable_bytes
import stable_capacity
import verus
from test_buddy_partition import report as partition_report
import test_global_bins as bins_fixtures
from test_global_bins import report as bins_report
from test_kani import report as native_report


CASES = ('physical', 'platform', 'capacity', 'adapter', 'bytes', 'iteration',
         'partition', 'bins', 'target')
VERSION = 'rustc 1.101.0-nightly (7df81381d 2026-10-14)'


class ReceiptCoverage(unittest.TestCase):
    def pipeline(self, case, mutation=None):
        with ExitStack() as stack:
            stack.enter_context(patch.dict(os.environ))
            temporary = Path(stack.enter_context(tempfile.TemporaryDirectory(dir=kani.TEMP)))
            stack.enter_context(patch.object(kani, 'TEMP', temporary))
            fixture = None
            if case == 'bins':
                fixture = bins_fixtures.NativeProducerProvenance()
                fixture.setUp()
                stack.callback(fixture.doCleanups)
                stack.enter_context(patch.object(kani, 'run',
                    side_effect=lambda suite, timeout: fixture.records[suite]))
                stack.enter_context(patch.object(global_bins.bin_live_count, 'run',
                    side_effect=lambda negative: fixture.records['buddy-live-count' + ('-negative' if negative else '')]))
            identity = fixture.tool if fixture else {'test': 'no installed tool invoked'}
            stack.enter_context(patch.object(kani.kani_install, 'capture', return_value=identity))
            stack.enter_context(patch.object(kani.kani_install, 'verify'))
            stack.enter_context(patch.object(kani, 'environment', return_value={}))
            stack.enter_context(patch.object(verus, 'environment', return_value={}))
            stack.enter_context(patch.object(verus, 'validate_install'))
            # Existing Verus guard requires real private distribution structure,
            # which this test replaces without installing or invoking Rustup.
            compiler = kani.TEMP / 'rustup/toolchains' / verus.PIN['rust_toolchain'] / 'bin/rustc'
            compiler.parent.mkdir(parents=True)
            compiler.write_text('synthetic compiler identity; never executed\n')
            target_compiler = kani.TEMP / 'rustc'
            target_compiler.write_text('original target compiler identity\n')
            expected = {**physical.EXPECTED, **platform_providers.EXPECTED, **buddy_induction.EXPECTED}
            expected.update({'stable-' + key: value[1] for key, value in stable_capacity.SUITES.items()})
            expected.update({'stable-bytes-' + key: value[1] for key, value in stable_bytes.SUITES.items()})
            negatives = {'physical-negative': 'NEGATIVE_CONTROL_BIG_ENDIAN_MATCHES_NATIVE_LITTLE_ENDIAN',
                         'platform-negative': 'NEGATIVE_CONTROL_GROWTH_STRICTLY_INCREASES',
                         'buddy-iteration-negative': 'NEGATIVE_CONTROL_COALESCE_BUDDY_REMAINS_FREE'}
            stack.enter_context(patch.dict(kani.EXPECTED_HARNESSES, expected))
            stack.enter_context(patch.dict(kani.NEGATIVE_CONTROLS, negatives))
            original_run, checkout = subprocess.run, run_receipt.checkout
            changed = False
            observed = []

            def current(root):
                state = checkout(root)
                if changed and mutation in ('factory-head', 'sdk-head'):
                    state[mutation.removesuffix('-head')] = '0' * 40
                if changed and mutation in ('factory-dirty', 'sdk-dirty'):
                    state[mutation.removesuffix('-dirty') + '_status'] = ' M changed.rs'
                return state

            def mutate(output):
                nonlocal changed
                metadata = json.loads((output / 'inputs.json').read_text())
                observed.append(metadata)
                # Native producer receipts are tested in their own case; the
                # model case must also check its separate top-level receipt.
                if case in ('partition', 'bins') and not any('/' in name for name in metadata['staged']):
                    return
                changed = True
                receipt = output / 'inputs.json'
                selected = output / next(iter(metadata['staged']))
                if mutation == 'metadata':
                    receipt.write_text('{"factory":"changed-after-capture"}\n')
                elif mutation == 'metadata-symlink':
                    saved = output / 'original-inputs.json'
                    receipt.rename(saved)
                    receipt.symlink_to(saved)
                elif mutation in ('staged-symlink', 'future-stage'):
                    if mutation == 'future-stage':
                        selected = output / list(metadata['staged'])[-1]
                    saved = selected.with_suffix('.original')
                    selected.rename(saved)
                    selected.symlink_to(saved)
                elif mutation == 'compiler':
                    target_compiler.write_text('changed target compiler identity\n')

            def backend(argv, **kwargs):
                binary = Path(argv[0]).name
                if binary == 'git':
                    return original_run(argv, **kwargs)
                if binary == 'rustc' and '--version' in argv:
                    return SimpleNamespace(returncode=0, stdout=VERSION + '\n')
                if binary in ('kani', 'cargo-kani'):
                    result = Path(argv[argv.index('--export-json') + 1])
                    output = result.parent
                    key = next(key for key in sorted(expected, key=len, reverse=True)
                               if '-' + key + '-' in output.name)
                    result.write_text(json.dumps(native_report(key)))
                    mutate(output)
                    return SimpleNamespace(returncode=int(key in kani.NEGATIVE_CONTROLS))
                if binary == 'verus':
                    staged = Path(argv[1])
                    output = staged.parent.parent
                    label = staged.parent.name
                    negative = label != 'positive'
                    data = partition_report(negative) if case == 'partition' else bins_report(label if negative else None)
                    kwargs['stdout'].write(json.dumps(data))
                    if negative:
                        marker = ('    assert(negative_control_buddy_reserved_alias);' if case == 'partition'
                                  else global_bins.NEGATIVES[label][2])
                        line = staged.read_text().splitlines().index(marker) + 1
                        kwargs['stderr'].write(f'error: assertion failed\n --> {staged}:{line}:1\n{marker}\n'
                                               'error: aborting due to 1 previous error\n')
                    mutate(output)
                    return SimpleNamespace(returncode=int(negative))
                if binary == 'rustc':
                    output = Path(argv[argv.index('--out-dir') + 1])
                    name = ('libplatform_target_check.rmeta' if '--emit=metadata' in argv
                            else 'libcdk_rsx_page_profile.rlib')
                    (output / name).write_text('synthetic compiled output\n')
                    mutate(output)
                    return SimpleNamespace(returncode=0)
                raise AssertionError('Unmocked external tool: ' + binary)

            stack.enter_context(patch.object(run_receipt, 'checkout', side_effect=current))
            stack.enter_context(patch.object(subprocess, 'run', side_effect=backend))
            stack.enter_context(redirect_stdout(io.StringIO()))
            calls = {
                'physical': lambda: physical.run('physical', 1),
                'platform': lambda: platform_providers.run('platform', 1),
                'capacity': lambda: stable_capacity.run('direct', 1),
                'adapter': lambda: stable_capacity.run('adapter', 1),
                'bytes': lambda: stable_bytes.run('positive', 1),
                'iteration': lambda: buddy_induction.run('buddy-iteration', 1),
                'partition': lambda: buddy_partition.run(1),
                'bins': lambda: global_bins.run(1),
                'target': lambda: platform_targets.run(target_compiler, 'wasm32-unknown-unknown'),
            }
            calls[case]()
            self.assertTrue(observed)
            self.assertTrue(all('verification/tools/run_receipt.py' in record['sources'] for record in observed))
            self.assertTrue(all(not Path(name).is_absolute() for record in observed for name in record['staged']))

    def test_every_actual_runner_admits_complete_synthetic_pipeline(self):
        for case in CASES:
            with self.subTest(runner=case):
                self.pipeline(case)

    def test_original_metadata_replacement_and_identical_byte_symlink_rejected(self):
        for case in CASES:
            for mutation in ('metadata', 'metadata-symlink'):
                with self.subTest(runner=case, mutation=mutation), self.assertRaisesRegex(RuntimeError, 'original input receipt'):
                    self.pipeline(case, mutation)

    def test_identical_byte_staged_symlink_rejected(self):
        for case in CASES:
            with self.subTest(runner=case), self.assertRaisesRegex(RuntimeError, 'symlinked staged'):
                self.pipeline(case, 'staged-symlink')

    def test_model_receipts_protect_not_yet_executed_negative_sources(self):
        for case in ('partition', 'bins'):
            with self.subTest(runner=case), self.assertRaisesRegex(RuntimeError, 'symlinked staged'):
                self.pipeline(case, 'future-stage')

    def test_checkout_head_and_dirty_status_rechecked_after_execution(self):
        for case in CASES:
            for mutation in ('factory-head', 'sdk-head', 'factory-dirty', 'sdk-dirty'):
                with self.subTest(runner=case, mutation=mutation), self.assertRaisesRegex(RuntimeError, 'Checkout identity/status changed'):
                    self.pipeline(case, mutation)

    def test_target_compiler_identity_rechecked_after_first_compile(self):
        with self.assertRaisesRegex(RuntimeError, 'Target compiler identity changed'):
            self.pipeline('target', 'compiler')

    def test_entry_checkout_refuses_all_runners_before_any_tool_authentication(self):
        calls = ((physical.run, ('physical', 1)), (platform_providers.run, ('platform', 1)),
                 (stable_capacity.run, ('direct', 1)), (stable_bytes.run, ('positive', 1)),
                 (buddy_induction.run, ('buddy-iteration', 1)), (buddy_partition.run, (1,)),
                 (global_bins.run, (1,)), (platform_targets.run, (Path('unused'), 'wasm32-unknown-unknown')))
        for call, args in calls:
            with self.subTest(runner=call.__module__), \
                 patch.object(run_receipt, 'checkout', side_effect=RuntimeError('dirty checkout refused')), \
                 patch.object(kani.kani_install, 'capture') as native, \
                 patch.object(verus, 'validate_install') as model:
                with self.assertRaisesRegex(RuntimeError, 'dirty checkout refused'):
                    call(*args)
                native.assert_not_called()
                model.assert_not_called()


if __name__ == '__main__':
    unittest.main()
