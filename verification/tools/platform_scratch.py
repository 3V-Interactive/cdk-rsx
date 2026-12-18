#!/usr/bin/env python3
"""Check Platform scratch grants and restoration against the actual native module."""
import argparse
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import tomllib

import kani
import run_receipt

ROOT = kani.ROOT
SDK = kani.PLATFORM
MANIFEST = Path(__file__).with_suffix('.toml')
PROOF = ROOT / 'verification/proofs/platform-scratch/kani/ranges.rs'
PAGE = 'pub const WASM_PAGE: usize = 65536;'
PREFIX = 'platform-scratch-'
SUITES = {
    'ranges': 'exact_grant_and_restoration',
    'bridge': 'island_then_bridge',
    'negative': 'negative_island_closes_gap',
}
MARKER = 'NEGATIVE_CONTROL_SCRATCH_ISLAND_CLOSES_GAP'
SCOPE = ('Native64 scratch, one pre-reserved Page with four initialized fixture bytes. '
         'Range suite specializes page size and alignment to eight bytes. Bridge and '
         'negative suites use the full SDK module and 65536-byte page. '
         'Symbolic native usize endpoints, initial zero prefix 0..4 and arbitrary remaining bytes. '
         'One grant or concrete island/prefix/bridge history, normal callback returns. '
         'Kani allocator, RefCell, Vec and pointer models trusted. No allocation failure, '
         'unwind, Wasm SIMD, IC rollback, compiler or secure erasure claim.')


def register():
    for suite, name in SUITES.items():
        kani.EXPECTED_HARNESSES[PREFIX + suite] = {'scratch::proofs::' + name}
    kani.NEGATIVE_CONTROLS[PREFIX + 'negative'] = MARKER


def inputs():
    return list(dict.fromkeys([
        Path(__file__), MANIFEST, PROOF, SDK / 'scratch.rs', SDK / 'profile.rs', SDK / 'lib.rs',
        Path(kani.__file__), Path(kani.buddy_fragments.__file__), *kani.kani_install.INPUTS,
        *kani.kani_obligations.INPUTS, *run_receipt.INPUTS,
    ]))


def snapshot():
    return {str(path.relative_to(ROOT)): kani.sha(path) for path in inputs()}


def audit_source():
    register()
    manifest = tomllib.loads(MANIFEST.read_text())
    for module in ('scratch', 'profile'):
        source = SDK / (module + '.rs')
        kani.require(run_receipt.regular(source) and kani.sha(source) == manifest['sdk'][module],
                     'Review changed Platform source: ' + module)
    kani.require((SDK / 'profile.rs').read_text().splitlines().count(PAGE) == 1,
                 'Platform WASM_PAGE declaration changed')
    lib = (SDK / 'lib.rs').read_text().splitlines()
    kani.require('pub mod scratch;' in lib and
                 'pub use profile::{ANCHOR_SIZE, ARENA_LIMIT, CONTROL_BASE, STATIC_LIMIT, WASM_PAGE};' in lib,
                 'Platform scratch or page export changed')
    filename = PROOF.relative_to(kani.kani_obligations.PROOFS).as_posix()
    expected = {PREFIX + suite: {'scratch::proofs::' + name: [filename + '::' + name]}
                for suite, name in SUITES.items()}
    kani.require(set(manifest['files']) == {filename} and manifest['suites'] == expected,
                 'Unexpected scratch file or suite inventory')
    for suite in SUITES:
        key = PREFIX + suite
        obligations = kani.kani_obligations.required(key, kani.EXPECTED_HARNESSES[key], manifest=manifest)
        checks = next(iter(obligations.values()))
        kani.require(any(item.category == 'cover' for item in checks),
                     'Missing scratch reachability witness')
        if suite == 'negative':
            marker = kani.kani_obligations.normalized(json.dumps(MARKER))
            kani.require(sum(item.category == 'assertion' and item.description == marker
                             for item in checks) == 1, 'Expected one scratch negative assertion')
    return manifest


def staged(suite):
    # CBMC expands symbolic writes over the whole allocation. Reduce just
    # the Page carrier for the symbolic suite. No executable item is edited.
    kani.require(suite in SUITES, 'Unknown scratch suite')
    scratch = (SDK / 'scratch.rs').read_bytes()
    page = PAGE
    if suite == 'ranges':
        alignment = b'#[repr(C, align(65536))]'
        kani.require(scratch.count(alignment) == 1, 'Expected one page alignment')
        scratch = scratch.replace(alignment, b'#[repr(C, align(8))]')
        page = PAGE.replace('65536', '8')
    return {
        'scratch.rs': scratch +
            ('\n#[cfg(kani)] mod proofs { include!(' + json.dumps(str(PROOF)) + '); }\n').encode(),
        'main.rs': (page + '\nmod scratch;\nfn main() {}\n').encode(),
    }


def verify_stage(output, suite):
    for name, value in staged(suite).items():
        path = output / name
        kani.require(run_receipt.regular(path) and path.read_bytes() == value,
                     'Noncanonical scratch stage: ' + name)


def run(suite):
    run_receipt.checkout(ROOT)
    before = snapshot()
    manifest = audit_source()
    key = PREFIX + suite
    identity = kani.kani_install.capture(kani.TEMP)
    output = Path(tempfile.mkdtemp(prefix=key + '-', dir=kani.TEMP))
    files = staged(suite)
    for name, value in files.items():
        (output / name).write_bytes(value)
    verify_stage(output, suite)
    env = kani.environment()
    env.update(CARGO_HOME=str(output / 'cargo-home'), CARGO_NET_OFFLINE='true',
               TMPDIR=str(output), RUSTFLAGS='--edition=2024 -A dead_code --check-cfg=cfg(test)')
    command = list(map(str, [
        kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target',
        '-Z', 'unstable-options', '--harness-timeout', '90s', '--exact',
        '--harness', 'scratch::proofs::' + SUITES[suite], '--export-json', output / 'result.json',
    ]))
    receipt = run_receipt.write(ROOT, output, {
        'sources': before, 'staged': {name: kani.sha(output / name) for name in files},
        'suite': key, 'scope': SCOPE, 'toolIdentity': identity, 'command': command,
        'environment': {k: env[k] for k in ('CARGO_HOME', 'CARGO_NET_OFFLINE', 'RUSTUP_HOME',
                                            'RUSTUP_TOOLCHAIN', 'RUSTFLAGS', 'TMPDIR')},
    })
    print(key, output, flush=True)
    with (output / 'run.log').open('w') as log:
        outcome = subprocess.run(command, cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
    receipt.verify()
    kani.require(snapshot() == before, 'Scratch input changed')
    verify_stage(output, suite)
    kani.kani_install.verify(identity, kani.TEMP)
    summary = kani.validate_run(output, key, outcome.returncode, manifest=manifest)
    print(json.dumps({'suite': key, 'status': kani.result_status(key), 'summary': summary,
                      'child_exit_code': outcome.returncode, 'output': str(output)}), flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=('all', 'audit', *SUITES), nargs='?', default='all')
    action = parser.parse_args().action
    if action == 'audit':
        audit_source()
        print('Platform scratch source and obligation inventory verified')
    else:
        for suite in SUITES if action == 'all' else (action,):
            run(suite)


if __name__ == '__main__':
    try:
        main()
    except (OSError, ValueError, KeyError, RuntimeError, subprocess.CalledProcessError) as error:
        print('Platform scratch refused:', error, file=sys.stderr)
        sys.exit(1)
