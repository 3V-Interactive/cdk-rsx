#!/usr/bin/env python3
"""Check actual stable I/O bounds, import operands and an explicit byte window."""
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
NAMES = ('checked_full_domain', 'stable64_scalar_operands', 'actual_read_window',
         'actual_write_window', 'actual_invalid_io_frames', 'actual_empty_zero_capacity')
SUITES = {
    'positive': ('bytes.rs', {'adapter::proofs::' + name for name in NAMES}),
    'negative': ('bytes_negative.rs', {'adapter::proofs::negative_write_changes_neighbor'}),
}


def register():
    for name, (_, harnesses) in SUITES.items():
        kani.EXPECTED_HARNESSES['stable-bytes-' + name] = harnesses
    kani.NEGATIVE_CONTROLS['stable-bytes-negative'] = 'NEGATIVE_CONTROL_STABLE_NEIGHBOR_CHANGED'


def source_parts(source):
    return '\n'.join(item(source, anchor) for anchor in (
        'fn checked(offset: u64, size: usize, limit: u64)',
        'pub struct StableMemory {', 'impl StableMemory {',
        'unsafe impl Memory for StableMemory {'))


def stage(output, suite):
    original = (kani.PLATFORM / 'stable_capacity.rs').read_bytes()
    wasm = (kani.PLATFORM / 'wasm.rs').read_text()
    profile = (kani.PLATFORM / 'profile.rs').read_text()
    constant = 'pub const WASM_PAGE: usize = 65536;'
    kani.require(profile.count(constant) == 1, 'Production stable page constant changed')
    (output / 'stable_capacity.rs').write_bytes(original)
    (output / 'adapter.rs').write_text('include!(' + json.dumps(str(PROOFS / 'byte_support.rs'))
        + ');\n' + source_parts(wasm)
        + '\n#[cfg(kani)] mod proofs { use super::*; include!('
        + json.dumps(str(PROOFS / SUITES[suite][0])) + '); }\n')
    (output / 'main.rs').write_text(constant + '\nmod stable_capacity;\n'
        '#[path=' + json.dumps(str(kani.PLATFORM / 'memory/error.rs')) + '] mod error;\n'
        'mod adapter;\nfn main() {}\n')
    return {name: kani.sha(output / name) for name in ('main.rs', 'stable_capacity.rs', 'adapter.rs')}


def run(suite, timeout):
    register()
    key = 'stable-bytes-' + suite
    kani.kani_obligations.required(key, SUITES[suite][1])
    identity = kani.kani_install.capture(kani.TEMP)
    sources = [kani.PLATFORM / name for name in ('stable_capacity.rs', 'wasm.rs', 'profile.rs', 'memory/error.rs')]
    sources += [PROOFS / name for name in ('byte_support.rs', SUITES[suite][0])]
    sources += [Path(__file__), Path(kani.__file__), Path(kani.__file__).with_suffix('.toml'),
                Path(__file__).with_name('platform_providers.py'),
                *kani.kani_obligations.INPUTS, *kani.kani_install.INPUTS]
    before = {str(path.relative_to(ROOT)): kani.sha(path) for path in sources}
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
    output = kani.TEMP / 'runs' / (stamp + '-' + key + '-' + uuid.uuid4().hex[:8])
    output.mkdir(parents=True)
    staged = stage(output, suite)
    (output / 'inputs.json').write_text(json.dumps({
        'factory': kani.git(ROOT, 'rev-parse', 'HEAD'),
        'sdk': kani.git(ROOT / 'cdk-rsx', 'rev-parse', 'HEAD'),
        'sdkStatus': kani.git(ROOT / 'cdk-rsx', 'status', '--porcelain'),
        'sources': before, 'staged': staged, 'toolIdentity': identity,
        'scope': 'native64 full-domain bounds/scalar casts; exact actual adapter bodies; '
                 'independent symbolic 16-byte stable image/0..8-byte requests under explicit VM semantics; '
                 'not physical authority construction, unbounded byte I/O, Wasm ABI or VM proof',
    }, indent=2) + '\n')
    env = kani.environment()
    env['CARGO_HOME'] = str(kani.TEMP / 'stable-bytes-cargo-home')
    env['RUSTFLAGS'] = '--edition=2024 -A dead_code --check-cfg=cfg(test)'
    result = output / 'result.json'
    command = [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target',
               '-Z', 'unstable-options', '--harness-timeout', str(timeout) + 's', '--export-json', result]
    print('Stable bytes ' + suite + ': ' + str(output), flush=True)
    with (output / 'run.log').open('w') as log:
        process = subprocess.run([str(arg) for arg in command], cwd=ROOT, env=env,
                                 stdout=log, stderr=subprocess.STDOUT)
    kani.require(before == {str(path.relative_to(ROOT)): kani.sha(path) for path in sources},
                 'Stable byte source changed during proof')
    kani.require(staged == {name: kani.sha(output / name) for name in staged},
                 'Stable byte staging changed during proof')
    kani.kani_install.verify(identity, kani.TEMP)
    kani.require(result.is_file(), 'No stable byte report; inspect ' + str(output / 'run.log'))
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
        print('Stable byte proof refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
