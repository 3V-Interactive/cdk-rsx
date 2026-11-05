#!/usr/bin/env python3
"""Qualify partial allocation and matched local-unlink correspondence controls."""
from pathlib import Path
import argparse
import datetime
import fcntl
import json
import subprocess
import sys
import uuid

import kani
import slab_allocation_fragment

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/allocator/kani'
UNLINK_PROOF = 'slab_unlink_correspondence.rs'
UNLINK_CASES = ('unlink_heap_class0', 'unlink_hinted_class0', 'unlink_heap_class15', 'unlink_hinted_class15',
                'partial_heap_class0', 'partial_hinted_class0', 'partial_heap_class15', 'partial_hinted_class15',
                'complete_heap_span256')
SUITES = {
    'slab-allocation': ('slab_allocation.rs', {
        'transient::proofs::' + name for name in (
            'partial_bump_heap_class0', 'partial_reuse_heap_class0',
            'partial_bump_hinted_class0', 'partial_reuse_hinted_class0',
            'partial_bump_heap_class15', 'partial_reuse_heap_class15',
            'partial_bump_hinted_class15', 'partial_reuse_hinted_class15',
            'chain_heap', 'chain_hinted')}),
    'slab-allocation-negative': ('slab_allocation_negative.rs', {
        'transient::proofs::negative_reuse_drops_chain_tail'}),
}
SUITES['slab-unlink-correspondence'] = (UNLINK_PROOF, {'transient::proofs::' + name for name in UNLINK_CASES})
for name in UNLINK_CASES:
    SUITES['slab-unlink-' + name.replace('_', '-') + '-negative'] = (
        UNLINK_PROOF, {'transient::proofs::negative_' + name})


def stage(output, proof):
    original = (kani.PLATFORM / 'transient.rs').read_bytes()
    wrapper, fragment = slab_allocation_fragment.stage(original)
    tail = wrapper + ('\n#[cfg(kani)] mod proofs { include!('
        + json.dumps(str(PROOFS / proof)) + '); }\n').encode()
    staged = output / 'transient.rs'
    staged.write_bytes(original + tail)
    main = output / 'main.rs'
    main.write_text('extern crate core;\n#[path='
        + json.dumps(str(kani.PLATFORM / 'allocation.rs'))
        + '] mod allocation;\nmod transient;\nfn main() {}\n')
    return original, tail, fragment, {p.name: kani.sha(p) for p in (main, staged)}


def verify_inputs(output, before, identities, metadata_sha, original, tail, tool):
    kani.require(before == {name: kani.sha(ROOT / name) for name in before},
                 'Slab allocation proof input changed')
    files = ('inputs.json', *identities['staged'])
    kani.require(all((output / name).is_file() and not (output / name).is_symlink()
                     for name in files), 'Missing or symlinked slab proof input')
    kani.require(kani.sha(output / 'inputs.json') == metadata_sha, 'Slab proof metadata changed')
    kani.require(identities['staged'] == {name: kani.sha(output / name)
                                        for name in identities['staged']}, 'Slab staged input changed')
    kani.require((output / 'transient.rs').read_bytes() == original + tail,
                 'Slab exact production prefix/fragment changed')
    kani.require(identities['factory'] == kani.git(ROOT, 'rev-parse', 'HEAD')
                 and identities['sdk'] == kani.git(ROOT / 'cdk-rsx', 'rev-parse', 'HEAD')
                 and not kani.git(ROOT, 'status', '--porcelain')
                 and not kani.git(ROOT / 'cdk-rsx', 'status', '--porcelain'),
                 'Slab checkout identity changed')
    kani.kani_install.verify(tool, kani.TEMP)


def run(suite, timeout):
    checkout = {name: kani.git(where, 'rev-parse', 'HEAD') for name, where in
                (('factory', ROOT), ('sdk', ROOT / 'cdk-rsx'))}
    kani.require(not kani.git(ROOT, 'status', '--porcelain'), 'Slab proof requires a clean factory')
    proof, expected = SUITES[suite]
    kani.kani_obligations.required(suite, expected)
    kani.require(not kani.git(ROOT / 'cdk-rsx', 'status', '--porcelain'), 'Slab proof requires clean SDK')
    tool = kani.kani_install.capture(kani.TEMP)
    paths = [kani.PLATFORM / 'transient.rs', kani.PLATFORM / 'allocation.rs',
             PROOFS / proof, PROOFS / 'slab_allocation_support.rs', PROOFS / UNLINK_PROOF, Path(__file__),
             Path(slab_allocation_fragment.__file__), Path(kani.__file__),
             Path(kani.__file__).with_suffix('.toml'),
             *kani.kani_obligations.INPUTS, *kani.kani_install.INPUTS]
    before = {str(p.relative_to(ROOT)): kani.sha(p) for p in paths}
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
    output = kani.TEMP / 'runs' / (stamp + '-' + suite + '-' + uuid.uuid4().hex[:8])
    output.mkdir(parents=True)
    original, tail, fragment, staged = stage(output, proof)
    kani.require(kani.sha(kani.PLATFORM / 'transient.rs') == before[str((kani.PLATFORM / 'transient.rs').relative_to(ROOT))],
                 'Slab production source changed while staging')
    identities = {**checkout,
                  'sources': before, 'toolIdentity': tool, 'staged': staged,
                  'exactProductionPrefixBytes': len(original), 'sourceFragment': fragment,
                  'scope': ('native64 byte-owned Slab and typed heap; partial allocation classes 0/15; '
                            'matched local unlink and ordinary class-zero Span256 existing-partial allocate; '
                            'caller-supplied valid local head/chain; no fresh-span/provider or whole-history theorem')}
    (output / 'inputs.json').write_text(json.dumps(identities, indent=2) + '\n')
    metadata_sha = kani.sha(output / 'inputs.json')
    env = kani.environment()
    env['CARGO_HOME'] = str(kani.TEMP / 'slab-allocation-cargo-home')
    env['RUSTFLAGS'] = '--edition=2024 -A dead_code --check-cfg=cfg(test)'
    argv = [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target',
            '-Z', 'unstable-options', '--harness-timeout', str(timeout) + 's',
            '--export-json', output / 'result.json', '--jobs', '1', '--output-format', 'terse']
    if proof == UNLINK_PROOF:
        argv.append('--exact')
        for harness in sorted(expected):
            argv += ['--harness', harness]
    print('Running ' + suite + ': ' + str(output), flush=True)
    with (output / 'run.log').open('w') as log:
        proc = subprocess.run([str(x) for x in argv], cwd=ROOT, env=env,
                              stdout=log, stderr=subprocess.STDOUT)
    verify_inputs(output, before, identities, metadata_sha, original, tail, tool)
    kani.EXPECTED_HARNESSES[suite] = expected
    if suite.endswith('-negative'):
        kani.NEGATIVE_CONTROLS[suite] = ('NEGATIVE_CONTROL_SLAB_UNLINK_RETAINED_HEAD' if proof == UNLINK_PROOF
                                         else 'NEGATIVE_CONTROL_SLAB_CHAIN_TAIL_DROPPED')
    summary = kani.validate_run(output, suite, proc.returncode)
    print(json.dumps({'suite': suite, 'status': kani.result_status(suite),
                      'summary': summary, 'output': str(output)}, indent=2), flush=True)
    return output


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('all', *SUITES), default='all', nargs='?')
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
        print('Slab allocation verification refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
