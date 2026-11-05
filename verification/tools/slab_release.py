#!/usr/bin/env python3
"""Check actual nonfinal release paths and separate conditional final dispatch."""
from pathlib import Path
import argparse
import datetime
import fcntl
import json
import subprocess
import sys
import uuid

import kani
import slab_release_fragment

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/allocator/kani'
SUITES = {
    'slab-release': ('slab_release.rs', {
        'transient::proofs::' + name for name in (
            'nonfinal_heap_class0', 'nonfinal_hinted_class0',
            'nonfinal_heap_class15', 'nonfinal_hinted_class15')}),
    'slab-release-negative': ('slab_release_negative.rs', {
        'transient::proofs::negative_released_payload_is_preserved'}),
    'slab-release-boundary': ('slab_release_boundary.rs', {
        'transient::proofs::' + name for name in (
            'final_boundary_heap_class0', 'final_boundary_hinted_class0',
            'final_boundary_heap_class76', 'final_boundary_hinted_class76')}),
    'slab-release-boundary-negative': ('slab_release_boundary_negative.rs', {
        'transient::proofs::negative_final_slab_keeps_partial_membership'}),
}
NEGATIVES = {
    'slab-release-negative': 'NEGATIVE_CONTROL_SLAB_RELEASE_OLD_PAYLOAD',
    'slab-release-boundary-negative': 'NEGATIVE_CONTROL_SLAB_FINAL_STILL_PARTIAL',
}


def stage(output, proof):
    original = (kani.PLATFORM / 'transient.rs').read_bytes()
    if proof.startswith('slab_release_boundary'):
        wrapper, fragment = slab_release_fragment.final_boundary(original)
        tail = ('\n#[cfg(kani)] mod proofs { use super::*; include!('
            + json.dumps(str(PROOFS / 'slab_release_boundary_support.rs')) + ');\n').encode()
        tail += slab_release_fragment.boundary_helpers(original) + wrapper
        tail += ('include!(' + json.dumps(str(PROOFS / proof)) + '); }\n').encode()
    else:
        wrapper, fragment = slab_release_fragment.nonfinal(original)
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
                 'Slab release proof input changed')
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
             *sorted(PROOFS.glob('slab_release*.rs')), Path(__file__),
             Path(slab_release_fragment.__file__), Path(kani.__file__),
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
                  'scope': ('native64 conditional final dispatch-only model; exact prefix/then/list bodies on BoundaryHeap with a checked zero-live guard; recording callee is NOT actual release_span; only pre-call snapshots, no physical/post-release ownership guarantee'
                            if proof.startswith('slab_release_boundary') else
                            'native64 actual nonfinal path; pinned prefix then checked positive-live guard then pinned else tail on the same byte-owned actual Heap/Slab; classes 0 and 15; no final span/provider or complete-release theorem')}
    (output / 'inputs.json').write_text(json.dumps(identities, indent=2) + '\n')
    metadata_sha = kani.sha(output / 'inputs.json')
    env = kani.environment()
    env['CARGO_HOME'] = str(kani.TEMP / 'slab-release-cargo-home')
    env['RUSTFLAGS'] = '--edition=2024 -A dead_code --check-cfg=cfg(test)'
    argv = [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target',
            '-Z', 'unstable-options', '--harness-timeout', str(timeout) + 's',
            '--export-json', output / 'result.json', '--jobs', '1', '--output-format', 'terse']
    print('Running ' + suite + ': ' + str(output), flush=True)
    with (output / 'run.log').open('w') as log:
        proc = subprocess.run([str(x) for x in argv], cwd=ROOT, env=env,
                              stdout=log, stderr=subprocess.STDOUT)
    verify_inputs(output, before, identities, metadata_sha, original, tail, tool)
    kani.EXPECTED_HARNESSES[suite] = expected
    if suite in NEGATIVES:
        kani.NEGATIVE_CONTROLS[suite] = NEGATIVES[suite]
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
        print('Slab release verification refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
