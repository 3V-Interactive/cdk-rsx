#!/usr/bin/env python3
"""Check exact platform wrapper bodies under explicit Wasm primitive semantics."""
from pathlib import Path
import argparse
import datetime
import fcntl
import json
import subprocess
import sys
import uuid

import kani

ROOT = kani.ROOT
SOURCES = kani.PLATFORM
PROOFS = ROOT / 'verification/proofs/platform/kani'
EXPECTED = {
    'platform': {'proofs::' + name for name in (
        'wasm32_profile_ensure', 'wasm64_profile_ensure', 'wasm32_profile_backing',
        'wasm64_profile_backing', 'actual_profiles_and_saved_constants_agree',
        'actual_vec_bounds_is_read_only', 'actual_empty_vec_backing_nonallocating_paths',
        'actual_run_byte_geometry')},
    'platform-negative': {'proofs::negative_success_need_not_grow'},
}


def item(text, signature):
    """Select one unique complete braced item, without rewriting its bytes."""
    kani.require(text.count(signature) == 1, 'Item signature not unique: ' + signature)
    start = text.index(signature)
    opening = text.index('{', start)
    depth = 1
    end = opening + 1
    while depth:
        kani.require(end < len(text), 'Unterminated selected source item')
        depth += (text[end] == '{') - (text[end] == '}')
        end += 1
    return text[start:end]


def run(suite, timeout):
    tool_identity = kani.kani_install.capture(kani.TEMP)
    kani.kani_obligations.required(suite, EXPECTED[suite])
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
    output = kani.TEMP / 'runs' / (stamp + '-' + suite + '-' + uuid.uuid4().hex[:8])
    output.mkdir(parents=True)
    proof = PROOFS / ('negative.rs' if suite.endswith('negative') else 'positive.rs')
    dependency = ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-page-profile'
    inputs = [SOURCES / 'wasm.rs', SOURCES / 'profile.rs', SOURCES / 'memory.rs',
              SOURCES / 'memory/page_pool.rs', SOURCES / 'memory/error.rs',
              dependency / 'src/lib.rs', dependency / 'Cargo.toml',
              ROOT / 'cdk-rsx/ver1/Cargo.toml', proof, PROOFS / 'primitive.rs', Path(__file__),
              Path(kani.__file__), Path(kani.__file__).with_suffix('.toml'),
              *kani.kani_obligations.INPUTS, *kani.kani_install.INPUTS]
    before = {str(p.relative_to(ROOT)): kani.sha(p) for p in inputs}
    wasm = inputs[0].read_bytes().decode()
    bodies = [item(wasm, signature) for signature in (
        'unsafe impl Backing for WasmBacking', 'fn memory_bytes() -> u64',
        'fn ensure_memory(bytes: u64) -> Result<()>')]
    wrappers = '\n'.join(bodies)
    # Profile context is explicit: native64 checks both actual profile values.
    # This does not masquerade as a wasm32/wasm64 ABI execution proof.
    for name, variant in (('small', 'Wasm32'), ('large', 'Wasm64')):
        text = ('use crate::{page_pool::Backing, primitive as wasm};\n'
                'use crate::error::{MemoryError as Error, MemoryResult as Result};\n'
                'use crate::profile::{CONTROL_BASE, WASM_PAGE};\n'
                'use core::ops::Range;\n'
                'const ARENA_LIMIT: u64 = crate::profile::MemoryProfile::' + variant + '.address_limit();\n'
                'struct WasmBacking;\n' + wrappers + '\n'
                'pub(super) fn backing() -> impl Backing { WasmBacking }\n'
                'pub(super) fn call_bytes() -> u64 { memory_bytes() }\n'
                'pub(super) fn call_ensure(bytes: u64) -> Result<()> { ensure_memory(bytes) }\n')
        (output / (name + '.rs')).write_text(text)
    kani.require('struct WasmBacking;' in wasm, 'WasmBacking declaration changed')
    memory = (SOURCES / 'memory.rs').read_bytes().decode()
    vec = '\n'.join((
        "struct VecBacking<'a>(&'a mut Vec<u8>);",
        item(memory, "unsafe impl page_pool::Backing for VecBacking<'_>"),
        item(memory, 'struct VecBounds {'),
        item(memory, 'unsafe impl page_pool::Backing for VecBounds')))
    kani.require(vec.splitlines()[0] in memory, 'VecBacking declaration changed')
    main = ('#![allow(dead_code, unexpected_cfgs)]\n'
            '#[path=' + json.dumps(str(SOURCES / 'profile.rs')) + '] mod profile;\n'
            '#[path=' + json.dumps(str(SOURCES / 'memory/page_pool.rs')) + '] mod page_pool;\n'
            '#[path=' + json.dumps(str(SOURCES / 'memory/error.rs')) + '] mod error;\n'
            '#[path=' + json.dumps(str(PROOFS / 'primitive.rs')) + '] mod primitive;\n'
            'mod small; mod large;\n' + vec + '\n'
            '#[cfg(kani)] mod proofs { include!(' + json.dumps(str(proof)) + '); }\n')
    (output / 'lib.rs').write_text(main)
    manifest = ('[package]\nname="platform-proof"\nversion="0.0.0"\nedition="2024"\n'
                '[workspace]\n[lib]\npath="lib.rs"\n[dependencies]\n'
                'cdk-rsx-page-profile={path=' + json.dumps(str(dependency)) + '}\n')
    (output / 'Cargo.toml').write_text(manifest)
    staged = {p.name: kani.sha(p) for p in output.iterdir() if p.is_file()}
    identities = {'factory': kani.git(ROOT, 'rev-parse', 'HEAD'),
                  'sdk': kani.git(ROOT / 'cdk-rsx', 'rev-parse', 'HEAD'),
                  'sdkStatus': kani.git(ROOT / 'cdk-rsx', 'status', '--porcelain'),
                  'sources': before, 'toolIdentity': tool_identity, 'staged': staged,
                  'scope': 'native64 actual bodies, two profile contexts, explicit primitive model'}
    (output / 'inputs.json').write_text(json.dumps(identities, indent=2) + '\n')
    env = kani.environment()
    env['CARGO_TARGET_DIR'] = str(output / 'target')
    env['CARGO_HOME'] = str(kani.TEMP / 'platform-cargo-home')
    result = output / 'result.json'
    argv = [kani.LAUNCHER / 'cargo-kani', '--manifest-path', output / 'Cargo.toml',
            '-Z', 'unstable-options', '--harness-timeout', str(timeout) + 's',
            '--export-json', result, '--jobs', '4', '--output-format', 'terse']
    print('Running ' + suite + ': ' + str(output), flush=True)
    with (output / 'run.log').open('w') as log:
        process = subprocess.run([str(x) for x in argv], cwd=ROOT, env=env,
                                 stdout=log, stderr=subprocess.STDOUT)
    kani.require(before == {str(p.relative_to(ROOT)): kani.sha(p) for p in inputs},
                 'Source changed during platform verification')
    kani.require(staged == {name: kani.sha(output / name) for name in staged},
                 'Staged proof changed during verification')
    kani.require(result.is_file(), 'No complete result: inspect ' + str(output / 'run.log'))
    kani.EXPECTED_HARNESSES.update(EXPECTED)
    kani.NEGATIVE_CONTROLS['platform-negative'] = 'NEGATIVE_CONTROL_GROWTH_STRICTLY_INCREASES'
    kani.kani_install.verify(tool_identity, kani.TEMP)
    summary = kani.validate_run(output, suite, process.returncode)
    print(json.dumps({'suite': suite, 'status': kani.result_status(suite),
                      'summary': summary, 'output': str(output)}, indent=2))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--timeout', type=int, default=180)
    args = parser.parse_args()
    kani.TEMP.mkdir(exist_ok=True)
    with (kani.TEMP / '.kani-runner.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        run('platform', args.timeout)
        run('platform-negative', args.timeout)


if __name__ == '__main__':
    try:
        main()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError) as error:
        print('Platform verification refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
