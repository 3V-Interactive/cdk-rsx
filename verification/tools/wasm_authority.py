#!/usr/bin/env python3
"""Check actual Wasm count wrappers across bootstrap and interleaved histories."""
from pathlib import Path
import argparse
import datetime
import fcntl
import json
import subprocess
import sys
import uuid

import kani
import platform_providers

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/platform/kani'
EXPECTED = {
    'wasm-authority': {'proofs::' + name for name in (
        'wasm32_bootstrap_and_interleaved_growth', 'wasm64_bootstrap_and_interleaved_growth')},
    'wasm-authority-stale-negative': {'proofs::negative_receiver_pure_observation'},
    'wasm-authority-failed-negative': {'proofs::negative_failed_growth_committed'},
}
NEGATIVES = {
    'wasm-authority-stale-negative': 'NEGATIVE_CONTROL_WASM_RECEIVER_PURE_COUNT',
    'wasm-authority-failed-negative': 'NEGATIVE_CONTROL_WASM_FAILED_GROW_COMMITTED',
}
ITEMS = ('unsafe impl Backing for WasmBacking', 'fn memory_bytes() -> u64',
         'fn ensure_memory(bytes: u64) -> Result<()>')


def inputs():
    dependency = ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-page-profile'
    return [*[kani.PLATFORM / name for name in (
                'wasm.rs', 'profile.rs', 'memory/page_pool.rs', 'memory/error.rs')],
            dependency / 'src/lib.rs', dependency / 'Cargo.toml',
            ROOT / 'cdk-rsx/ver1/Cargo.toml',
            *[PROOFS / name for name in ('wasm_authority.rs', 'wasm_authority_negative.rs',
                                        'wasm_authority_model.rs')],
            Path(__file__), Path(platform_providers.__file__), Path(kani.__file__),
            Path(kani.__file__).with_suffix('.toml'),
            *kani.kani_obligations.INPUTS, *kani.kani_install.INPUTS]


def stage(output, suite):
    wasm = (kani.PLATFORM / 'wasm.rs').read_text()
    kani.require(wasm.count('struct WasmBacking;') == 1, 'WasmBacking is no longer a unit receiver')
    wrappers = '\n'.join(platform_providers.item(wasm, signature) for signature in ITEMS)
    for name, variant in (('small', 'Wasm32'), ('large', 'Wasm64')):
        (output / (name + '.rs')).write_text(
            'use crate::{page_pool::Backing, primitive as wasm};\n'
            'use crate::error::{MemoryError as Error, MemoryResult as Result};\n'
            'use crate::profile::{CONTROL_BASE,WASM_PAGE};\n'
            'use core::ops::Range;\n'
            'const ARENA_LIMIT:u64=crate::profile::MemoryProfile::' + variant + '.address_limit();\n'
            'struct WasmBacking;\n' + wrappers + '\n'
            'pub(super) fn backing()->impl Backing{WasmBacking}\n'
            'pub(super) fn call_ensure(bytes:u64)->Result<()>{ensure_memory(bytes)}\n')
    proof = 'wasm_authority_negative.rs' if suite in NEGATIVES else 'wasm_authority.rs'
    (output / 'lib.rs').write_text('#![allow(dead_code,unexpected_cfgs)]\n'
        '#[cfg(not(all(target_pointer_width="64",target_endian="little")))]\n'
        'compile_error!("Wasm wrapper model checks require native64 little-endian");\n'
        '#[path=' + json.dumps(str(kani.PLATFORM / 'profile.rs')) + '] mod profile;\n'
        '#[path=' + json.dumps(str(kani.PLATFORM / 'memory/page_pool.rs')) + '] mod page_pool;\n'
        '#[path=' + json.dumps(str(kani.PLATFORM / 'memory/error.rs')) + '] mod error;\n'
        '#[path=' + json.dumps(str(PROOFS / 'wasm_authority_model.rs')) + '] mod primitive;\n'
        'mod small;mod large;\n#[cfg(kani)]mod proofs{include!('
        + json.dumps(str(PROOFS / proof)) + ');}\n')
    dependency = ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-page-profile'
    (output / 'Cargo.toml').write_text('[package]\nname="wasm-authority-proof"\n'
        'version="0.0.0"\nedition="2024"\n[workspace]\n[lib]\npath="lib.rs"\n'
        '[dependencies]\ncdk-rsx-page-profile={path=' + json.dumps(str(dependency)) + '}\n')
    return {p.name: kani.sha(p) for p in output.iterdir() if p.is_file()}


def verify_inputs(output, paths, before, staged, tool_identity):
    kani.require(before == {str(p.relative_to(ROOT)): kani.sha(p) for p in paths},
                 'Wasm authority input changed during verification')
    kani.require(staged == {name: kani.sha(output / name) for name in staged},
                 'Wasm authority staged source changed during verification')
    kani.require(not kani.git(ROOT / 'cdk-rsx', 'status', '--porcelain'),
                 'Wasm authority requires unchanged clean SDK source')
    kani.kani_install.verify(tool_identity, kani.TEMP)


def run(suite, timeout):
    kani.require(suite in EXPECTED, 'Unexpected Wasm authority suite')
    kani.kani_obligations.required(suite, EXPECTED[suite])
    kani.require(not kani.git(ROOT / 'cdk-rsx', 'status', '--porcelain'), 'SDK must be clean')
    tool_identity = kani.kani_install.capture(kani.TEMP)
    paths = inputs()
    before = {str(p.relative_to(ROOT)): kani.sha(p) for p in paths}
    output = kani.TEMP / 'runs' / (datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
              + '-' + suite + '-' + uuid.uuid4().hex[:8])
    output.mkdir(parents=True)
    staged = stage(output, suite)
    identities = {'factory': kani.git(ROOT, 'rev-parse', 'HEAD'),
        'sdk': kani.git(ROOT / 'cdk-rsx', 'rev-parse', 'HEAD'),
        'sources': before, 'toolIdentity': tool_identity, 'staged': staged,
        'scope': 'native64 exact wrappers; two profile contexts; bootstrap and interleaved mutable counts; '
                 'bootstrap capacity step only, no ensure_pool/raw pointers/VM or physical authority proof'}
    (output / 'inputs.json').write_text(json.dumps(identities, indent=2) + '\n')
    env = kani.environment()
    env['CARGO_TARGET_DIR'] = str(output / 'target')
    env['CARGO_HOME'] = str(kani.TEMP / 'wasm-authority-cargo-home')
    env['CARGO_NET_OFFLINE'] = 'true'
    control = {'wasm-authority-stale-negative': 'wasm_authority_stale',
               'wasm-authority-failed-negative': 'wasm_authority_failed'}.get(suite)
    if control:
        env['RUSTFLAGS'] = '--cfg ' + control
    result = output / 'result.json'
    command = [kani.LAUNCHER / 'cargo-kani', '--manifest-path', output / 'Cargo.toml',
               '-Z', 'unstable-options', '--harness-timeout', str(timeout) + 's',
               '--export-json', result, '--jobs', '2', '--output-format', 'terse']
    print('Running ' + suite + ': ' + str(output), flush=True)
    with (output / 'run.log').open('w') as log:
        process = subprocess.run([str(x) for x in command], cwd=ROOT, env=env,
                                 stdout=log, stderr=subprocess.STDOUT)
    verify_inputs(output, paths, before, staged, tool_identity)
    kani.EXPECTED_HARNESSES.update(EXPECTED)
    kani.NEGATIVE_CONTROLS.update(NEGATIVES)
    summary = kani.validate_run(output, suite, process.returncode)
    print(json.dumps({'suite': suite, 'status': kani.result_status(suite),
                      'summary': summary, 'output': str(output)}, indent=2), flush=True)
    return output


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=(*EXPECTED, 'all'), nargs='?', default='all')
    parser.add_argument('--timeout', type=int, default=90)
    args = parser.parse_args()
    with (kani.TEMP / '.kani-runner.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        for suite in EXPECTED if args.suite == 'all' else (args.suite,):
            run(suite, args.timeout)


if __name__ == '__main__':
    try:
        main()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError) as error:
        print('Wasm authority verification refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
