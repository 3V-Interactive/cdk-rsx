#!/usr/bin/env python3
"""Check actual stable adapter sequencing and its conditional exclusivity boundary."""
from pathlib import Path
import argparse
import datetime
import fcntl
import json
import subprocess
import sys
import uuid

import kani
import run_receipt
from platform_providers import item

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/stable/kani'
SUITES = {
    'positive': ('stable_leases.rs', {'adapter::proofs::' + name for name in (
        'sole_owner_failure_then_retry', 'two_handle_interference_full_domain',
        'stale_retries_repeat_physical_growth', 'orderly_reacquisition_observes_current_capacity')}),
    'noop-negative': ('stable_leases_negative.rs', {
        'adapter::proofs::negative_stale_noop_renews_capacity'}),
    'retry-negative': ('stable_leases_negative.rs', {
        'adapter::proofs::negative_stale_retry_reuses_previous_growth'}),
}
NEGATIVES = {
    'noop-negative': 'NEGATIVE_CONTROL_STABLE_NOOP_RENEWS_CAPACITY',
    'retry-negative': 'NEGATIVE_CONTROL_STABLE_RETRY_REUSES_GROWTH',
}


def register():
    for name, (_, harnesses) in SUITES.items():
        kani.EXPECTED_HARNESSES['stable-leases-' + name] = harnesses
    for name, description in NEGATIVES.items():
        kani.NEGATIVE_CONTROLS['stable-leases-' + name] = description


def source_parts(source):
    return '\n'.join(item(source, anchor) for anchor in (
        'pub struct StableMemory {', 'impl StableMemory {',
        'unsafe impl Memory for StableMemory {'))


def stage(output, suite):
    capacity = (kani.PLATFORM / 'stable_capacity.rs').read_bytes()
    source = (kani.PLATFORM / 'wasm.rs').read_text()
    profile = (kani.PLATFORM / 'profile.rs').read_text()
    constant = 'pub const WASM_PAGE: usize = 65536;'
    kani.require(profile.count(constant) == 1, 'Production stable page constant changed')
    (output / 'stable_capacity.rs').write_bytes(capacity)
    (output / 'adapter.rs').write_text('include!(' + json.dumps(str(PROOFS / 'stable_lease_support.rs'))
        + ');\n' + source_parts(source)
        + '\n#[cfg(kani)] mod proofs { use super::*; include!('
        + json.dumps(str(PROOFS / SUITES[suite][0])) + '); }\n')
    (output / 'main.rs').write_text(constant + '\nmod stable_capacity;\n'
        '#[path=' + json.dumps(str(kani.PLATFORM / 'memory/error.rs')) + '] mod error;\n'
        'mod adapter;\nfn main() {}\n')
    return {name: kani.sha(output / name) for name in ('main.rs', 'stable_capacity.rs', 'adapter.rs')}


def run(suite, timeout):
    register()
    key = 'stable-leases-' + suite
    kani.kani_obligations.required(key, SUITES[suite][1])
    sdk = kani.git(ROOT / 'cdk-rsx', 'rev-parse', 'HEAD')
    kani.require(not kani.git(ROOT / 'cdk-rsx', 'status', '--porcelain'), 'Stable lease proof requires a clean SDK')
    factory = kani.git(ROOT, 'rev-parse', 'HEAD')
    kani.require(not kani.git(ROOT, 'status', '--porcelain'), 'Commit stable lease proof source before qualification')
    identity = kani.kani_install.capture(kani.TEMP)
    sources = [kani.PLATFORM / name for name in ('stable_capacity.rs', 'wasm.rs', 'profile.rs', 'memory/error.rs')]
    sources += [PROOFS / name for name in ('stable_lease_support.rs', 'stable_leases.rs', 'stable_leases_negative.rs')]
    sources += [Path(__file__), Path(run_receipt.__file__), Path(kani.__file__), Path(kani.__file__).with_suffix('.toml'),
                Path(__file__).with_name('platform_providers.py'),
                *kani.kani_obligations.INPUTS, *kani.kani_install.INPUTS]
    before = {str(path.relative_to(ROOT)): kani.sha(path) for path in sources}
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
    output = kani.TEMP / 'runs' / (stamp + '-' + key + '-' + uuid.uuid4().hex[:8])
    output.mkdir(parents=True)
    staged = stage(output, suite)
    receipt = run_receipt.write(ROOT, output, {
        'factory': factory, 'sdk': sdk, 'sources': before, 'staged': staged, 'toolIdentity': identity,
        'scope': 'native64; full scalar domains subject to explicit range premises; finite adapter traces; '
                 'exact actual capacity/acquire/Memory implementation; scalar System API model; '
                 'two simultaneous handles deliberately violate the unsafe acquire contract; '
                 'not constructed exclusive byte authority, arbitrary histories, Wasm ABI or VM proof',
    })
    env = kani.environment()
    env['CARGO_HOME'] = str(kani.TEMP / 'stable-leases-cargo-home')
    env['RUSTFLAGS'] = '--edition=2024 -A dead_code --check-cfg=cfg(test)'
    command = [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target',
               '-Z', 'unstable-options', '--harness-timeout', str(timeout) + 's',
               '--export-json', output / 'result.json']
    if suite in NEGATIVES:
        command += ['--harness', next(iter(SUITES[suite][1]))]
    print('Stable leases ' + suite + ': ' + str(output), flush=True)
    with (output / 'run.log').open('w') as log:
        process = subprocess.run([str(arg) for arg in command], cwd=ROOT, env=env,
                                 stdout=log, stderr=subprocess.STDOUT)
    receipt.verify()
    kani.require(before == {str(path.relative_to(ROOT)): kani.sha(path) for path in sources},
                 'Stable lease source changed during proof')
    kani.require(staged == {name: kani.sha(output / name) for name in staged},
                 'Stable lease staging changed during proof')
    kani.require(kani.git(ROOT, 'rev-parse', 'HEAD') == factory
                 and not kani.git(ROOT, 'status', '--porcelain'), 'Stable lease factory changed during proof')
    kani.require(kani.git(ROOT / 'cdk-rsx', 'rev-parse', 'HEAD') == sdk
                 and not kani.git(ROOT / 'cdk-rsx', 'status', '--porcelain'), 'Stable lease SDK changed during proof')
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
        print('Stable lease proof refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
