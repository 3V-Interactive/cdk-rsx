#!/usr/bin/env python3
"""Check the exact release live-counter prefix, excluding its later branches."""
from pathlib import Path
import datetime
import hashlib
import json
import subprocess
import uuid

import kani
from buddy_fragments import unique_between

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/allocator/kani'
EXPECTED = {
    'buddy-live-count': {'transient::proofs::actual_release_live_count_prefix', 'transient::proofs::actual_three_page_bin_history', 'transient::proofs::actual_three_page_heap_history'},
    'buddy-live-count-negative': {'transient::proofs::negative_release_decrements_twice'},
}


def stage(source):
    release = unique_between(source, b'    unsafe fn release_span(', b'    unsafe fn rebin_page(')
    fragment = unique_between(release,
        b'            let previous_bin = largest_order((*page).available);',
        b'            if (*page).live_spans == 0 {')
    kani.require(fragment.endswith(b'            (*page).live_spans -= 1;\n'),
                 'Release count prefix no longer ends at exact decrement')
    kani.require(fragment.count(b'live_spans') == 1, 'Release accounting prefix changed')
    wrapper = (b'\n#[cfg(kani)] unsafe fn proof_release_live_count(page: *mut PageHeader) -> usize {\n'
               b'    unsafe {\n' + fragment + b'            previous_bin\n    }\n}\n')
    kani.require(wrapper.count(fragment) == 1, 'Release counter bytes were rewritten')
    return wrapper, {'bytes': len(fragment), 'sha256': hashlib.sha256(fragment).hexdigest(),
        'scope': 'exact release previous-bin observation and live-counter decrement only'}


def run(negative=False, timeout=30):
    suite = 'buddy-live-count' + ('-negative' if negative else '')
    tool = kani.kani_install.capture(kani.TEMP)
    output = kani.TEMP / 'runs' / (datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
        + '-' + suite + '-' + uuid.uuid4().hex[:8])
    output.mkdir(parents=True)
    proof = PROOFS / ('buddy_live_count_negative.rs' if negative else 'buddy_live_count.rs')
    paths = [kani.PLATFORM / 'transient.rs', kani.PLATFORM / 'allocation.rs', proof,
        PROOFS / 'buddy_support.rs', Path(__file__), Path(__file__).with_name('buddy_fragments.py'),
        Path(kani.__file__), Path(kani.__file__).with_suffix('.toml'),
        *kani.kani_obligations.INPUTS, *kani.kani_install.INPUTS]
    before = {str(p.relative_to(ROOT)): kani.sha(p) for p in paths}
    original = paths[0].read_bytes()
    wrapper, fragment = stage(original)
    tail = wrapper + ('\n#[cfg(kani)] mod proofs { include!(' + json.dumps(str(proof)) + '); }\n').encode()
    (output / 'transient.rs').write_bytes(original + tail)
    (output / 'main.rs').write_text('extern crate core;\n#[path=' + json.dumps(str(paths[1]))
        + '] mod allocation;\nmod transient;\nfn main() {}\n')
    staged = {p.name: kani.sha(p) for p in output.iterdir() if p.is_file()}
    sdk = kani.git(ROOT / 'cdk-rsx', 'rev-parse', 'HEAD')
    status = kani.git(ROOT / 'cdk-rsx', 'status', '--porcelain')
    kani.require(not status, 'SDK must be clean')
    (output / 'inputs.json').write_text(json.dumps({'factory': kani.git(ROOT, 'rev-parse', 'HEAD'),
        'sdk': sdk, 'sdkStatus': status, 'sources': before, 'toolIdentity': tool,
        'staged': staged, 'sourceFragment': fragment}, indent=2)+'\n')
    metadata_sha = kani.sha(output/'inputs.json')
    env = kani.environment()
    env['RUSTFLAGS'] = '--edition=2024 -A dead_code --check-cfg=cfg(test)'
    argv = [kani.LAUNCHER/'kani', output/'main.rs', '--target-dir', output/'target',
        '-Z','unstable-options','--harness-timeout',str(timeout)+'s','--export-json',output/'result.json']
    print('Running '+suite+': '+str(output), flush=True)
    with (output/'run.log').open('w') as log:
        process = subprocess.run([str(x) for x in argv], cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT)
    kani.require(before == {str(p.relative_to(ROOT)): kani.sha(p) for p in paths}, 'Counter inputs changed')
    kani.require(all((output/name).is_file() and not (output/name).is_symlink()
                     for name in ('inputs.json',*staged)), 'Missing or symlinked counter metadata/staged file')
    kani.require(kani.sha(output/'inputs.json') == metadata_sha, 'Counter metadata changed')
    kani.require(staged == {name: kani.sha(output/name) for name in staged}, 'Counter staging changed')
    kani.require((output/'transient.rs').read_bytes() == original+tail, 'Actual counter prefix changed')
    kani.require(sdk == kani.git(ROOT/'cdk-rsx','rev-parse','HEAD') and not kani.git(ROOT/'cdk-rsx','status','--porcelain'),
                 'SDK identity changed')
    kani.EXPECTED_HARNESSES.update(EXPECTED)
    kani.NEGATIVE_CONTROLS['buddy-live-count-negative'] = 'NEGATIVE_CONTROL_LIVE_DOUBLE_DECREMENT'
    kani.kani_install.verify(tool,kani.TEMP)
    summary = kani.validate_run(output,suite,process.returncode)
    print(json.dumps({'suite':suite,'status':kani.result_status(suite),'summary':summary,'output':str(output)}),flush=True)
    return {'output':str(output),'exit_code':process.returncode,
        'result_sha256':kani.sha(output/'result.json'),'log_sha256':kani.sha(output/'run.log'),
        'inputs_sha256':metadata_sha,'staged_sha256':staged}
