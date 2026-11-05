#!/usr/bin/env python3
"""Compile exact provider bodies with real Wasm intrinsics; this is not a proof."""
from pathlib import Path
import argparse
import datetime
import json
import os
import subprocess
import sys
import uuid

import kani
import run_receipt
from platform_providers import item


def compiler_identity(rustc, env):
    path = Path(rustc).resolve(strict=True)
    kani.require(path.is_file(), 'Missing target compiler')
    version = subprocess.check_output([str(path), '--version'], env=env, text=True).strip()
    kani.require(version == 'rustc 1.101.0-nightly (7df81381d 2026-10-14)',
                 'Unexpected production compiler: ' + version)
    return {'rustcPath': str(path), 'rustc': version, 'rustcSha256': kani.sha(path)}


def run(rustc, target):
    root = kani.ROOT
    checkout = run_receipt.checkout(root)
    source = kani.PLATFORM
    dependency = root / 'cdk-rsx/ver1/crates/cdk-rsx-page-profile/src/lib.rs'
    inputs = [source / 'wasm.rs', source / 'profile.rs', source / 'memory/page_pool.rs',
              source / 'memory/error.rs', dependency, Path(__file__), Path(run_receipt.__file__),
              Path(__file__).with_name('platform_providers.py'), Path(kani.__file__),
              Path(kani.__file__).with_suffix('.toml')]
    before = {str(p.relative_to(root)): kani.sha(p) for p in inputs}
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
    output = kani.TEMP / 'runs' / (stamp + '-' + target + '-compile-' + uuid.uuid4().hex[:8])
    output.mkdir(parents=True)
    original = (source / 'wasm.rs').read_bytes().decode()
    bodies = '\n'.join(item(original, signature) for signature in (
        'unsafe impl Backing for WasmBacking', 'fn memory_bytes() -> u64',
        'fn ensure_memory(bytes: u64) -> Result<()>'))
    small = target == 'wasm32-unknown-unknown'
    width, limit, pages = (32, 4_294_901_760, 65_279) if small else (64, 6_442_450_944, 98_048)
    kani.require('struct WasmBacking;' in original, 'WasmBacking declaration changed')
    text = '#![allow(dead_code, unexpected_cfgs)]\n'
    for name, path in (('profile', source / 'profile.rs'),
                       ('page_pool', source / 'memory/page_pool.rs'),
                       ('error', source / 'memory/error.rs')):
        text += '#[path=' + json.dumps(str(path)) + '] mod ' + name + ';\n'
    text += ('use page_pool::Backing;\n'
             'use error::{MemoryError as Error, MemoryResult as Result};\n'
             'use profile::{CONTROL_BASE, WASM_PAGE, ARENA_LIMIT};\n'
             'use core::ops::Range;\nuse core::arch::' + ('wasm32' if small else 'wasm64') + ' as wasm;\n'
             'struct WasmBacking;\n' + bodies + '\n'
             'const _: () = { assert!(usize::BITS == ' + str(width) + '); '
             'assert!(ARENA_LIMIT == ' + str(limit) + '); '
             'assert!(profile::POOL_MAX_PAGES == ' + str(pages) + '); '
             'assert!(profile::COMPILED_PROFILE.pointer_width() == ' + str(width) + '); };\n')
    (output / 'lib.rs').write_text(text)
    staged_hash = kani.sha(output / 'lib.rs')
    # Direct pinned compiler invocation: no rustup launcher and no tool setup.
    env = dict(os.environ)
    for name in ('RUSTFLAGS', 'CARGO_ENCODED_RUSTFLAGS', 'RUSTC_WRAPPER',
                 'RUSTC_WORKSPACE_WRAPPER'):
        env.pop(name, None)
    compiler = compiler_identity(rustc, env)
    identities = {**checkout, **compiler,
                  'sources': before, 'target': target, 'staged': {'lib.rs': staged_hash},
                  'scope': 'target compilation and const assertions only; no formal target proof'}
    receipt = run_receipt.write(root, output, identities)
    commands = [
        [rustc, '--edition=2024', '--crate-name', 'cdk_rsx_page_profile',
         '--crate-type', 'rlib', '--target', target, dependency, '--out-dir', output],
        [rustc, '--edition=2024', '--crate-name', 'platform_target_check', '--crate-type',
         'lib', '--target', target, '--emit=metadata', output / 'lib.rs', '--extern',
         'cdk_rsx_page_profile=' + str(output / 'libcdk_rsx_page_profile.rlib'), '--out-dir', output],
    ]
    with (output / 'run.log').open('w') as log:
        for command in commands:
            subprocess.run([str(x) for x in command], env=env, check=True,
                           stdout=log, stderr=subprocess.STDOUT)
            receipt.verify()
            kani.require(before == {str(p.relative_to(root)): kani.sha(p) for p in inputs},
                         'Source changed during target compilation')
            kani.require(compiler_identity(rustc, env) == compiler,
                         'Target compiler identity changed during compilation')
    kani.require((output / 'libplatform_target_check.rmeta').is_file(), 'No target metadata')
    print(json.dumps({'target': target, 'status': 'COMPILED_NOT_FORMALLY_PROVED',
                      'output': str(output)}, indent=2))
    return output


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--rustc', type=Path, default=os.environ.get('RUSTC'))
    parser.add_argument('--target', default='wasm32-unknown-unknown',
                        choices=('wasm32-unknown-unknown', 'wasm64-unknown-unknown'))
    args = parser.parse_args()
    kani.require(args.rustc is not None and args.rustc.is_file(),
                 'Source tools/env.sh first, or pass the existing pinned --rustc path')
    run(args.rustc, args.target)


if __name__ == '__main__':
    try:
        main()
    except (RuntimeError, subprocess.CalledProcessError) as error:
        print('Platform target compilation refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
