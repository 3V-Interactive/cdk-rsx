#!/usr/bin/env python3
"""Actual Tripwire source windows and initialized publication; no source laws assumed."""
from pathlib import Path
import argparse
import datetime
import fcntl
import hashlib
import json
import subprocess
import sys
import tomllib
import uuid

import kani
import run_receipt

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/tripwire-window'
SDK = ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-tripwire/src'
MANIFEST = Path(__file__).with_suffix('.toml')
SUITES = {'windows': ('window', 'windows.rs', (
    'actual_nested_windows_keep_original_source_and_checked_extents',
    'actual_checked_arithmetic_rejects_overflow_even_for_unadmitted_internal_seed')),
    'reads': ('window', 'reads.rs', ('actual_slice_source_window_reads_have_exact_bytes_origin_and_frames',
        'actual_slice_source_initializes_exact_uninitialized_destination_and_rejoins_owner')),
    'publication': ('view', 'publication.rs', ('actual_read_in_publishes_exact_slice_source_bytes',
        'actual_read_in_rejects_partial_error_without_publishing_an_owner',
        'actual_read_in_rejects_equal_length_foreign_origin',
        'actual_read_in_rejects_same_start_short_initialized_span'))}
NEGATIVES = {}
SCOPE = ('actual complete Tripwire SourceWindow and Source/SliceSource modules; native64 full-domain '
         'checked window arithmetic and source object identity; stable LengthSource arithmetic fixture, '
         'no physical authority or arbitrary Source content laws; internal malformed seed is arithmetic only; '
         'no IC, Wasm ABI, generated message, Wire parser, UTF-8 or allocator theorem')


def require(condition, message):
    kani.require(condition, 'Tripwire window: ' + message)


def register():
    for suite, (module, _, names) in SUITES.items():
        kani.EXPECTED_HARNESSES['tripwire-window-' + suite] = {module + '::proofs::' + name for name in names}
    for suite, (_, marker) in NEGATIVES.items():
        kani.NEGATIVE_CONTROLS['tripwire-window-' + suite] = marker


def files(suite):
    module, proof, _ = SUITES[suite]
    values = {'error.rs': (SDK / 'error/mod.rs').read_bytes(),
        'source.rs': (SDK / 'source/mod.rs').read_bytes(),
        'window.rs': (SDK / 'window/mod.rs').read_bytes(),
        'view.rs': (SDK / 'view/mod.rs').read_bytes()}
    values[module + '.rs'] += ('\n#[cfg(kani)] mod proofs { use super::*; include!('
        + json.dumps(str(PROOFS / 'kani' / proof)) + '); }\n').encode()
    values['main.rs'] = b'#![feature(allocator_api)]\n#![allow(dead_code)]\nextern crate alloc;\nmod error; pub use error::Error;\nmod source; pub use source::{Source,SliceSource};\nmod window; pub use window::SourceWindow;\nmod view; pub use view::BytesView;\nfn main(){}\n'
    return values


def stage(output, suite):
    for name, data in files(suite).items():
        (output / name).write_bytes(data)
    return {name: kani.sha(output / name) for name in files(suite)}


def verify_stage(output, suite):
    require(all(run_receipt.regular(output / name) and (output / name).read_bytes() == data
        for name, data in files(suite).items()), 'exact actual source changed')


def sources():
    helpers = [path for path in (ROOT / 'verification/tools').iterdir()
        if path.is_file() and path.suffix in ('.py', '.toml', '.nix', '.patch')]
    return list(dict.fromkeys([*helpers, *sorted(path for path in PROOFS.rglob('*') if path.is_file()),
        *(SDK / name for name in ('source/mod.rs', 'window/mod.rs', 'view/mod.rs', 'error/mod.rs', 'lib.rs')),
        ROOT / 'cdk-rsx/ver1/rust-toolchain.toml']))


def snapshot(paths):
    return {str(path.relative_to(ROOT)): kani.sha(path) for path in paths}


def directory(label):
    output = kani.TEMP / ('tripwire-window-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
        + '-' + label + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    return output


def validate_report(report, suite, code, manifest):
    key = 'tripwire-window-' + suite
    summary = kani.validate_report(report, key, code, manifest=manifest)
    if suite in NEGATIVES:
        required = kani.kani_obligations.required(key, kani.EXPECTED_HARNESSES[key], manifest=manifest)
        marker = kani.kani_obligations.normalized(json.dumps(NEGATIVES[suite][1]))
        designated = [item for rows in required.values() for item in rows if item.category == 'assertion' and item.description == marker]
        failed = [check for row in report['verification_results']['results'] for check in row['checks'] if check['status'] == 'Failure']
        require(len(designated) == 1 and len(failed) == 1 and kani.kani_obligations.check_identity(failed[0]) == designated[0],
            'negative failed away from designated source assertion')
    return summary


def run(suite):
    register()
    run_receipt.checkout(ROOT)
    paths = sources()
    before = snapshot(paths)
    raw = MANIFEST.read_bytes()
    require(hashlib.sha256(raw).hexdigest() == before[str(MANIFEST.relative_to(ROOT))], 'manifest changed')
    manifest = tomllib.loads(raw.decode())
    key = 'tripwire-window-' + suite
    kani.kani_obligations.required(key, kani.EXPECTED_HARNESSES[key], manifest=manifest)
    identity = kani.kani_install.capture(kani.TEMP)
    output = directory(suite)
    staged = stage(output, suite)
    env = kani.environment()
    env['CARGO_HOME'] = str(kani.TEMP / 'tripwire-window-kani-cargo-home')
    env['RUSTFLAGS'] = '--edition=2024 -A dead_code --check-cfg=cfg(test)'
    command = [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target', '-Z', 'unstable-options',
        '--harness-timeout', '90s', '--exact', '--export-json', output / 'result.json']
    for name in sorted(kani.EXPECTED_HARNESSES[key]):
        command += ['--harness', name]
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': staged, 'toolIdentity': identity,
        'scope': SCOPE, 'suite': suite, 'command': list(map(str, command)), 'manifest_sha256': kani.sha(MANIFEST),
        'environment': {name: env[name] for name in ('CARGO_HOME', 'RUSTFLAGS', 'RUSTUP_HOME', 'RUSTUP_TOOLCHAIN')}})
    print('Tripwire window', suite, output, flush=True)
    with (output / 'run.log').open('w') as log:
        result = subprocess.run(list(map(str, command)), cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
    receipt.verify()
    require(snapshot(paths) == before, 'source input changed')
    verify_stage(output, suite)
    kani.kani_install.verify(identity, kani.TEMP)
    require(run_receipt.regular(output / 'result.json') and run_receipt.regular(output / 'run.log'), 'missing formal output')
    kani.validate_diagnostics((output / 'run.log').read_text())
    summary = validate_report(json.loads((output / 'result.json').read_text()), suite, result.returncode, manifest)
    print(json.dumps({'suite': suite, 'summary': summary, 'output': str(output), 'child_exit_code': result.returncode}), flush=True)
    return output


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('all', *SUITES), nargs='?', default='all')
    args = parser.parse_args()
    with (kani.TEMP / '.tripwire-window.lock').open('w') as lease:
        fcntl.flock(lease, fcntl.LOCK_EX | fcntl.LOCK_NB)
        for suite in SUITES if args.suite == 'all' else (args.suite,):
            run(suite)


if __name__ == '__main__':
    try:
        main()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError, ValueError, KeyError) as error:
        print('Tripwire window refused:', error, file=sys.stderr)
        sys.exit(1)
