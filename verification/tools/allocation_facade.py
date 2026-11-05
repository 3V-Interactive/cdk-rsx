#!/usr/bin/env python3
"""Check actual fixed-Layout resize failure, reuse and invalid-input paths."""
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
PROOFS = ROOT / 'verification/proofs/allocator/kani'
EXPECTED = {
    **{'allocation-facade-' + scope: {'transient::proofs::' + name for name in names}
       for scope, names in (
        ('growth', ('failed_growth_heap', 'failed_growth_hinted')),
        ('fast', ('direct_resize_heap', 'direct_resize_hinted')),
        ('invalid', ('invalid_resize_heap', 'invalid_resize_hinted')))},
    'allocation-facade-failure-negative': {'transient::proofs::negative_failed_resize_skips_provider'},
    'allocation-facade-fast-negative': {'transient::proofs::negative_fast_resize_loses_pointer'},
}
NEGATIVES = {
    'allocation-facade-failure-negative': 'NEGATIVE_CONTROL_FACADE_FAILED_REPLACEMENT_SKIPPED',
    'allocation-facade-fast-negative': 'NEGATIVE_CONTROL_FACADE_FAST_POINTER_LOST',
}


def inputs():
    return [kani.PLATFORM / 'allocation.rs', kani.PLATFORM / 'transient.rs',
            *[PROOFS / name for name in ('allocation_facade.rs', 'allocation_facade_negative.rs',
                                        'allocation_facade_support.rs')],
            Path(__file__), Path(kani.__file__), Path(kani.__file__).with_suffix('.toml'),
            *kani.kani_obligations.INPUTS, *kani.kani_install.INPUTS]


def stage(output, suite):
    original = (kani.PLATFORM / 'transient.rs').read_bytes()
    proof = PROOFS / ('allocation_facade_negative.rs' if suite in NEGATIVES else 'allocation_facade.rs')
    tail = ('\n#[cfg(kani)] mod proofs { include!(' + json.dumps(str(proof)) + '); }\n').encode()
    (output / 'transient.rs').write_bytes(original + tail)
    kani.require((output / 'transient.rs').read_bytes() == original + tail,
                 'Allocation facade production prefix changed')
    (output / 'main.rs').write_text('#![allow(dead_code,unexpected_cfgs)]\n'
        '#[cfg(not(all(target_pointer_width="64",target_endian="little")))]\n'
        'compile_error!("allocation facade checks require native64 little-endian");\n'
        '#[path=' + json.dumps(str(kani.PLATFORM / 'allocation.rs')) + '] mod allocation;\n'
        'mod transient;\nfn main(){}\n')
    return {name: kani.sha(output / name) for name in ('transient.rs', 'main.rs')}


def verify_inputs(output, paths, before, staged, tool_identity, factory, sdk, metadata):
    kani.require(before == {str(p.relative_to(ROOT)): kani.sha(p) for p in paths},
                 'Allocation facade input changed during verification')
    kani.require(all((output / name).is_file() and not (output / name).is_symlink() for name in staged)
                 and staged == {name: kani.sha(output / name) for name in staged},
                 'Allocation facade staged source changed during verification')
    receipt = output / 'inputs.json'
    kani.require(receipt.is_file() and not receipt.is_symlink() and receipt.read_bytes() == metadata,
                 'Allocation facade input identity changed during verification')
    kani.require(kani.git(ROOT, 'rev-parse', 'HEAD') == factory
                 and not kani.git(ROOT, 'status', '--porcelain'), 'Allocation facade factory changed')
    kani.require(kani.git(ROOT / 'cdk-rsx', 'rev-parse', 'HEAD') == sdk
                 and not kani.git(ROOT / 'cdk-rsx', 'status', '--porcelain'), 'Allocation facade SDK changed')
    kani.kani_install.verify(tool_identity, kani.TEMP)


def run(suite, timeout):
    kani.require(suite in EXPECTED, 'Unexpected allocation facade suite')
    kani.kani_obligations.required(suite, EXPECTED[suite])
    factory, sdk = (kani.git(p, 'rev-parse', 'HEAD') for p in (ROOT, ROOT / 'cdk-rsx'))
    kani.require(not kani.git(ROOT, 'status', '--porcelain'), 'Commit allocation facade source before qualification')
    kani.require(not kani.git(ROOT / 'cdk-rsx', 'status', '--porcelain'), 'SDK must be clean')
    tool_identity = kani.kani_install.capture(kani.TEMP)
    paths = inputs()
    before = {str(p.relative_to(ROOT)): kani.sha(p) for p in paths}
    output = kani.TEMP / 'runs' / (datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
              + '-' + suite + '-' + uuid.uuid4().hex[:8])
    output.mkdir(parents=True)
    staged = stage(output, suite)
    identities = {'factory': factory, 'sdk': sdk, 'sources': before, 'toolIdentity': tool_identity,
        'staged': staged, 'suite': suite, 'harnesses': sorted(EXPECTED[suite]), 'scope': 'native64 direct paths of complete actual heap bodies; both policies; '
        'pre-existing native allocation with standard allocator alignment as a fixture premise; '
        'integer-address checks are native-model sanity only; fixed-Layout resize failure/reuse/guard paths; '
        'selected byte arbitrary in old logical extent; no initial allocation history, successful '
        'move/copy/release/provider or Wasm theorem'}
    metadata = (json.dumps(identities, indent=2) + '\n').encode()
    (output / 'inputs.json').write_bytes(metadata)
    env = kani.environment()
    env['CARGO_HOME'] = str(kani.TEMP / 'allocation-facade-cargo-home')
    env['RUSTFLAGS'] = '--edition=2024 -A dead_code -A unexpected_cfgs'
    control = {'allocation-facade-growth': 'allocation_facade_growth',
               'allocation-facade-fast': 'allocation_facade_fast',
               'allocation-facade-invalid': 'allocation_facade_invalid',
               'allocation-facade-failure-negative': 'allocation_facade_failure',
               'allocation-facade-fast-negative': 'allocation_facade_fast_negative'}[suite]
    if control:
        env['RUSTFLAGS'] += ' --cfg ' + control
    result = output / 'result.json'
    command = [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target',
               '-Z', 'unstable-options', '--harness-timeout', str(timeout) + 's',
               '--export-json', result, '--jobs', '2', '--output-format', 'terse']
    print('Running ' + suite + ': ' + str(output), flush=True)
    with (output / 'run.log').open('w') as log:
        process = subprocess.run([str(x) for x in command], cwd=ROOT, env=env,
                                 stdout=log, stderr=subprocess.STDOUT)
    verify_inputs(output, paths, before, staged, tool_identity, factory, sdk, metadata)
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
        print('Allocation facade verification refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
