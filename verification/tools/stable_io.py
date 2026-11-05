#!/usr/bin/env python3
"""Check actual stable I/O with symbolic-length real native copy objects."""
from pathlib import Path
import argparse
import datetime
import fcntl
import json
import subprocess
import sys
import uuid

import kani
from platform_providers import item

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/stable/kani'
SUITES = {
    'positive': ('stable_io.rs', {'adapter::proofs::' + name for name in (
        'symbolic_native_copy_qualification', 'actual_read_symbolic_length',
        'actual_write_symbolic_length', 'actual_symbolic_write_then_read',
        'actual_rejected_symbolic_io_has_no_effect', 'actual_empty_symbolic_io_frames_objects')}),
    'frame-negative': ('stable_io_negative.rs', {
        'adapter::proofs::negative_write_changes_excluded_neighbor'}),
    'bounds-negative': ('stable_io_negative.rs', {
        'adapter::proofs::negative_capacity_endpoint_accepts_nonempty_write'}),
}
NEGATIVES = {
    'frame-negative': 'NEGATIVE_CONTROL_SYMBOLIC_IO_NEIGHBOR_CHANGED',
    'bounds-negative': 'NEGATIVE_CONTROL_SYMBOLIC_IO_ENDPOINT_ACCEPTED',
}


def register():
    for name, (_, harnesses) in SUITES.items():
        kani.EXPECTED_HARNESSES['stable-io-' + name] = harnesses
    for name, description in NEGATIVES.items():
        kani.NEGATIVE_CONTROLS['stable-io-' + name] = description


def source_parts(source):
    return '\n'.join(item(source, anchor) for anchor in (
        'fn checked(offset: u64, size: usize, limit: u64)',
        'pub struct StableMemory {', 'impl StableMemory {',
        'unsafe impl Memory for StableMemory {'))


def stage(output, suite):
    capacity = (kani.PLATFORM / 'stable_capacity.rs').read_bytes()
    source = (kani.PLATFORM / 'wasm.rs').read_text()
    profile = (kani.PLATFORM / 'profile.rs').read_text()
    constant = 'pub const WASM_PAGE: usize = 65536;'
    kani.require(profile.count(constant) == 1, 'Production stable page constant changed')
    (output / 'stable_capacity.rs').write_bytes(capacity)
    (output / 'adapter.rs').write_text('include!(' + json.dumps(str(PROOFS / 'stable_io_support.rs'))
        + ');\n' + source_parts(source)
        + '\n#[cfg(kani)] mod proofs { use super::*; include!('
        + json.dumps(str(PROOFS / SUITES[suite][0])) + '); }\n')
    (output / 'main.rs').write_text(constant + '\nmod stable_capacity;\n'
        '#[path=' + json.dumps(str(kani.PLATFORM / 'memory/error.rs')) + '] mod error;\n'
        'mod adapter;\nfn main() {}\n')
    return {name: kani.sha(output / name) for name in ('main.rs', 'stable_capacity.rs', 'adapter.rs')}


def run(suite, timeout):
    register()
    key = 'stable-io-' + suite
    kani.kani_obligations.required(key, SUITES[suite][1])
    sdk = kani.git(ROOT / 'cdk-rsx', 'rev-parse', 'HEAD')
    kani.require(not kani.git(ROOT / 'cdk-rsx', 'status', '--porcelain'), 'Stable symbolic I/O proof requires a clean SDK')
    factory = kani.git(ROOT, 'rev-parse', 'HEAD')
    kani.require(not kani.git(ROOT, 'status', '--porcelain'), 'Commit stable symbolic I/O proof source before qualification')
    identity = kani.kani_install.capture(kani.TEMP)
    sources = [kani.PLATFORM / name for name in ('stable_capacity.rs', 'wasm.rs', 'profile.rs', 'memory/error.rs')]
    sources += [PROOFS / name for name in ('stable_io_support.rs', 'stable_io.rs', 'stable_io_negative.rs')]
    sources += [Path(__file__), Path(kani.__file__), Path(kani.__file__).with_suffix('.toml'),
                Path(__file__).with_name('platform_providers.py'),
                *kani.kani_obligations.INPUTS, *kani.kani_install.INPUTS]
    before = {str(path.relative_to(ROOT)): kani.sha(path) for path in sources}
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
    output = kani.TEMP / 'runs' / (stamp + '-' + key + '-' + uuid.uuid4().hex[:8])
    output.mkdir(parents=True)
    staged = stage(output, suite)
    (output / 'inputs.json').write_text(json.dumps({
        'factory': factory, 'sdk': sdk, 'sources': before, 'staged': staged, 'toolIdentity': identity,
        'scope': 'native64; authenticated Kani symbolic-length native u8 slices bounded to u32::MAX bytes per object; '
                 'arbitrary selected-byte effects for the same real disjoint native copy execution; '
                 'exact actual checked/acquire/Memory implementation under explicit scalar/copy System API models; '
                 'allocation success and Kani native memory semantics remain premises; '
                 'not physical stable authority construction, actual IC VM, Wasm ABI or growth proof',
    }, indent=2) + '\n')
    env = kani.environment()
    env['CARGO_HOME'] = str(kani.TEMP / 'stable-io-cargo-home')
    env['RUSTFLAGS'] = '--edition=2024 -A dead_code --check-cfg=cfg(test)'
    command = [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target',
               '-Z', 'unstable-options', '--harness-timeout', str(timeout) + 's',
               '--export-json', output / 'result.json']
    if suite in NEGATIVES:
        command += ['--harness', next(iter(SUITES[suite][1]))]
    print('Stable symbolic I/O ' + suite + ': ' + str(output), flush=True)
    with (output / 'run.log').open('w') as log:
        process = subprocess.run([str(arg) for arg in command], cwd=ROOT, env=env,
                                 stdout=log, stderr=subprocess.STDOUT)
    kani.require(before == {str(path.relative_to(ROOT)): kani.sha(path) for path in sources},
                 'Stable symbolic I/O source changed during proof')
    kani.require(staged == {name: kani.sha(output / name) for name in staged},
                 'Stable symbolic I/O staging changed during proof')
    kani.require(kani.git(ROOT, 'rev-parse', 'HEAD') == factory
                 and not kani.git(ROOT, 'status', '--porcelain'), 'Stable symbolic I/O factory changed during proof')
    kani.require(kani.git(ROOT / 'cdk-rsx', 'rev-parse', 'HEAD') == sdk
                 and not kani.git(ROOT / 'cdk-rsx', 'status', '--porcelain'), 'Stable symbolic I/O SDK changed during proof')
    kani.kani_install.verify(identity, kani.TEMP)
    summary = kani.validate_run(output, key, process.returncode)
    print(json.dumps({'suite': key, 'status': kani.result_status(key), 'summary': summary,
                      'output': str(output)}, indent=2), flush=True)
    return output


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('all', *SUITES), nargs='?', default='all')
    parser.add_argument('--timeout', type=int, default=90)
    args = parser.parse_args()
    kani.TEMP.mkdir(exist_ok=True)
    with (kani.TEMP / '.kani-runner.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        for suite in SUITES if args.suite == 'all' else (args.suite,):
            run(suite, args.timeout)


if __name__ == '__main__':
    try:
        main()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError) as error:
        print('Stable symbolic I/O proof refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
