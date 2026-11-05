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
        'initial_reserved_free_partition', 'final_free_insertion_conservation',
        'coalesce_geometry_for_all_coordinates')},
    'buddy-iteration-negative': {'transient::proofs::negative_consumed_buddy_remains_free'},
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




def run(suite, timeout):
    tool_identity = kani.kani_install.capture(kani.TEMP)
    suffix = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
    output = kani.TEMP / 'runs' / (suffix + '-' + suite + '-' + uuid.uuid4().hex[:8])
    output.mkdir(parents=True)
    proof = PROOFS / ('buddy_iteration_negative.rs' if suite.endswith('negative') else 'buddy_iteration.rs')
    sources = [kani.PLATFORM / 'transient.rs', kani.PLATFORM / 'allocation.rs',
               proof, PROOFS / 'buddy_support.rs', PROOFS.parent / 'shared/coverage.rs', Path(__file__), Path(kani.__file__),
               Path(kani.__file__).with_suffix('.toml'), Path(__file__).with_name('buddy_fragments.py'),
               *kani.kani_obligations.INPUTS, *kani.kani_install.INPUTS]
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
              'sources': before, 'toolIdentity': tool_identity, 'staged': staged, 'fragment': fragment,
              'scope': 'native64, actual iteration in one-iteration loop receiver context; no whole-method claim'}
    kani.require(not inputs['sdkStatus'], 'SDK must be clean')
    (output / 'inputs.json').write_text(json.dumps(inputs, indent=2) + '\n')
    metadata_sha = kani.sha(output / 'inputs.json')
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
    kani.require(all((output / name).is_file() and not (output / name).is_symlink()
                     for name in ('inputs.json', *staged)), 'Missing or symlinked iteration metadata/staged file')
    kani.require(kani.sha(output / 'inputs.json') == metadata_sha, 'Iteration metadata changed')
    kani.require(staged == {name: kani.sha(output / name) for name in staged}, 'Iteration staging changed')
    kani.require((output / 'transient.rs').read_bytes() == original + tail, 'Production prefix/iteration changed')
    kani.require(inputs['factory'] == kani.git(ROOT, 'rev-parse', 'HEAD')
        and inputs['sdk'] == kani.git(ROOT / 'cdk-rsx', 'rev-parse', 'HEAD')
        and not kani.git(ROOT / 'cdk-rsx', 'status', '--porcelain'), 'Iteration checkout identity changed')
    kani.require(result.is_file(), 'No complete iteration report: inspect run.log')
    kani.EXPECTED_HARNESSES.update(EXPECTED)
    kani.NEGATIVE_CONTROLS['buddy-iteration-negative'] = 'NEGATIVE_CONTROL_COALESCE_BUDDY_REMAINS_FREE'
    kani.kani_install.verify(tool_identity, kani.TEMP)
    summary = kani.validate_run(output, suite, process.returncode)
    print(json.dumps({'suite': suite, 'status': kani.result_status(suite),
                      'summary': summary, 'output': str(output)}, indent=2))
    return {'output': str(output), 'exit_code': process.returncode,
            'result_sha256': kani.sha(result), 'log_sha256': kani.sha(output / 'run.log'),
            'inputs_sha256': metadata_sha, 'staged_sha256': staged}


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
