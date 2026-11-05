#!/usr/bin/env python3
"""Check a byte-identical production coalescing iteration and initial partition."""
from pathlib import Path
import argparse
import datetime
import fcntl
import hashlib
import json
import subprocess
import uuid

import kani
from buddy_fragments import unique_between

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/allocator/kani'
EXPECTED = {
    'buddy-iteration': {'transient::proofs::' + name for name in (
        'coalesce_iteration_exact_effect', 'coalesce_iteration_free_pending_conservation',
        'initial_reserved_free_partition', 'final_free_insertion_conservation')},
    'buddy-iteration-negative': {'transient::proofs::negative_consumed_buddy_remains_free'},
}
COVERS = {
    'coalesce_iteration_exact_effect': {
        'minimum left child merges', 'minimum right child merges',
        'largest merging iteration', 'missing buddy exits without mutation'},
    'coalesce_iteration_free_pending_conservation': {
        'pending cell stays exclusively pending', 'free buddy cell transfers to pending',
        'unrelated cell stays framed', 'no-merge conservation is reachable'},
    'initial_reserved_free_partition': {
        'first reserved cell', 'second reserved cell', 'first free cell', 'last free cell'},
    'final_free_insertion_conservation': {
        'minimum pending cell becomes free', 'maximum pending cell becomes free',
        'unrelated free cell stays free'},
    'negative_consumed_buddy_remains_free': {'negative reaches a real merge'},
}


def stage(source):
    release = unique_between(source, b'    unsafe fn release_span(', b'    unsafe fn rebin_page(')
    loop = unique_between(release, b'            while order + 1 < ORDERS {',
                          b'            set_free(page, offset, order);')
    opening = b'            while order + 1 < ORDERS {\n'
    closing = b'            }\n'
    kani.require(loop.startswith(opening) and loop.endswith(closing), 'Coalescing loop boundary changed')
    body = loop[len(opening):-len(closing)]
    kani.require(body.endswith(b'                order += 1;\n'), 'Iteration accounting boundary changed')
    kani.require(body.count(b'break;') == 1, 'Iteration break decision changed')
    wrapper = (b'\n#[cfg(kani)] unsafe fn proof_coalesce_iteration('
               b'page: *mut PageHeader, mut offset: usize, mut order: usize) -> Option<(usize, usize)> {\n'
               b'    unsafe {\n        loop {\n' + body
               + b'            return Some((offset, order));\n        }\n        None\n    }\n}\n')
    kani.require(wrapper.count(body) == 1, 'Iteration bytes were not preserved')
    return wrapper, {'bytes': len(body), 'sha256': hashlib.sha256(body).hexdigest(),
        'scope': 'one loop-body iteration; order+1<8 is a caller premise; no final free insertion'}


def check_covers(report, suite):
    for result in report['verification_results']['results']:
        name = result['harness_id'].split('::')[-1]
        actual = [c['description'].strip('"') for c in result['checks'] if c['category'] == 'cover']
        kani.require(len(actual) == len(set(actual)) and set(actual) == COVERS[name],
                     'Missing, duplicate or unexpected iteration reachability check: ' + name)


def run(suite, timeout):
    suffix = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
    output = kani.TEMP / 'runs' / (suffix + '-' + suite + '-' + uuid.uuid4().hex[:8])
    output.mkdir(parents=True)
    proof = PROOFS / ('buddy_iteration_negative.rs' if suite.endswith('negative') else 'buddy_iteration.rs')
    sources = [kani.PLATFORM / 'transient.rs', kani.PLATFORM / 'allocation.rs',
               proof, PROOFS / 'buddy_support.rs', Path(__file__), Path(kani.__file__),
               Path(kani.__file__).with_suffix('.toml'), Path(__file__).with_name('buddy_fragments.py')]
    before = {str(p.relative_to(ROOT)): kani.sha(p) for p in sources}
    original = sources[0].read_bytes()
    wrapper, fragment = stage(original)
    tail = wrapper + ('\n#[cfg(kani)] mod proofs { include!(' + json.dumps(str(proof)) + '); }\n').encode()
    (output / 'transient.rs').write_bytes(original + tail)
    (output / 'main.rs').write_text('extern crate core;\n#[path=' + json.dumps(str(sources[1]))
                                  + '] mod allocation;\nmod transient;\nfn main() {}\n')
    staged = {p.name: kani.sha(p) for p in output.iterdir() if p.is_file()}
    inputs = {'factory': kani.git(ROOT, 'rev-parse', 'HEAD'),
              'sdk': kani.git(ROOT / 'cdk-rsx', 'rev-parse', 'HEAD'),
              'sdkStatus': kani.git(ROOT / 'cdk-rsx', 'status', '--porcelain'),
              'sources': before, 'staged': staged, 'fragment': fragment,
              'scope': 'native64, actual iteration in one-iteration loop receiver context; no whole-method claim'}
    (output / 'inputs.json').write_text(json.dumps(inputs, indent=2) + '\n')
    env = kani.environment()
    env['RUSTFLAGS'] = '--edition=2024 -A dead_code --check-cfg=cfg(test)'
    result = output / 'result.json'
    argv = [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target',
            '-Z', 'unstable-options', '--harness-timeout', str(timeout) + 's', '--export-json', result]
    print('Running ' + suite + ': ' + str(output), flush=True)
    with (output / 'run.log').open('w') as log:
        process = subprocess.run([str(x) for x in argv], cwd=ROOT, env=env,
                                 stdout=log, stderr=subprocess.STDOUT)
    kani.require(before == {str(p.relative_to(ROOT)): kani.sha(p) for p in sources}, 'Iteration inputs changed')
    kani.require(staged == {name: kani.sha(output / name) for name in staged}, 'Iteration staging changed')
    kani.require((output / 'transient.rs').read_bytes() == original + tail, 'Production prefix/iteration changed')
    kani.require('not enough arguments, inserting non-deterministic value' not in (output / 'run.log').read_text(),
                 'Unsupported backend argument warning')
    kani.require(result.is_file(), 'No complete iteration report: inspect run.log')
    report = json.loads(result.read_text())
    kani.EXPECTED_HARNESSES.update(EXPECTED)
    kani.NEGATIVE_CONTROLS['buddy-iteration-negative'] = 'NEGATIVE_CONTROL_COALESCE_BUDDY_REMAINS_FREE'
    summary = kani.validate_report(report, suite, process.returncode)
    check_covers(report, suite)
    print(json.dumps({'suite': suite, 'summary': summary, 'output': str(output)}, indent=2))
    return output


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--timeout', type=int, default=90)
    args = parser.parse_args()
    with (kani.TEMP / '.buddy-induction.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        run('buddy-iteration', args.timeout)
        run('buddy-iteration-negative', args.timeout)


if __name__ == '__main__':
    main()
