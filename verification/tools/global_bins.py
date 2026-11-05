#!/usr/bin/env python3
"""Qualify native bin effects/counters and a separate global representation theorem."""
from pathlib import Path
import argparse
import datetime
import fcntl
import json
import re
import subprocess
import sys
import uuid

import bin_live_count
import kani
import verus

ROOT = kani.ROOT
PROOF = ROOT / 'verification/proofs/allocator/verus/global_bins.rs'
PROOFS = (
    'bin_key_encoding','empty_bins','unique_member','linked_is_unique','linked_placement',
    'unlinked_is_unique','unlinked_placement','link_encoded_effects','empty_link_encoded_effects',
    'unlink_encoded_effects','sole_unlink_encoded_effects','reciprocal_neighbors',
    'forward_rank_excludes_cycle','live_count_increment','live_count_decrement',
    'concrete_nonempty_witness','forget_exception','changed_target_exception',
    'rebin_preserves_global','step_preserves_global','arbitrary_finite_histories',
    'concrete_rebin_witness','nonempty_state_transition',
)
# A reviewed contract correspondence, not a theorem exchange between kernels.
# Updating native clauses requires revisiting the model's encoding lemmas.
PRODUCER_SHA = '17b4ac182d20a033cd5c1c1669b3e7af09fa71a4d0c2b04229ce189ce8e44757'
NEGATIVES = {
    'duplicate': ('negative_duplicate_membership', '''
pub proof fn negative_duplicate_membership() {
    let negative_control_duplicate = unique(seq![seq![1int],seq![1int]]);
    assert(negative_control_duplicate);
}
''', '    assert(negative_control_duplicate);'),
    'wrong-bin': ('negative_wrong_bin', '''
pub proof fn negative_wrong_bin() {
    let negative_control_wrong_bin = placement(seq![seq![1int]],map![1int=>1int],None);
    assert(negative_control_wrong_bin);
}
''', '    assert(negative_control_wrong_bin);'),
}


def audit(source):
    kani.require(tuple(re.findall(r'^pub proof fn (\w+)\(',source,re.M)) == PROOFS,
                 'Global bin proof inventory changed')
    kani.require(not re.search(r'\b(?:assume|admit)\s*\(|external_body|\btrusted\b',source),
                 'Unchecked global-bin assumption/body')
    kani.require(source.endswith('\n}\n'), 'Global model macro boundary changed')
    native = ROOT/'verification/proofs/allocator/kani/buddy_bins.rs'
    kani.require(kani.sha(native) == PRODUCER_SHA, 'Native bin postconditions changed; review representation bridge')


def validate_model(report, exit_code, negative=None):
    kani.require(type(exit_code) is int and (negative is None or negative in NEGATIVES), 'Invalid model result mode')
    verus.validate_version(report)
    result = report.get('verification-results',{})
    kani.require(result.get('is-verifying-entire-crate') is True and result.get('encountered-vir-error') is False,
                 'Partial/incomplete global model proof')
    kani.require(type(result.get('verified')) is int and type(result.get('errors')) is int,
                 'Invalid global model counters')
    kani.require(exit_code == (1 if negative else 0) and result.get('success') is (not bool(negative))
        and result.get('encountered-error') is bool(negative)
        and result['verified'] == len(PROOFS) and result['errors'] == (1 if negative else 0),
        'Global model missing proofs or unexpected result')
    details = report.get('func-details')
    expected = set(PROOFS) | ({NEGATIVES[negative][0]} if negative else set())
    kani.require(isinstance(details,dict) and all('global_bins::'+name in details for name in expected),
                 'Missing local global-bin theorem identity')
    for value in details.values():
        kani.require(isinstance(value,dict) and isinstance(value.get('failed_proof_notes'),list),
                     'Malformed global function detail')
        if not negative: kani.require(not value['failed_proof_notes'], 'Failed global proof notes')
    return result


def validate_negative(stderr, source, negative):
    headers = re.findall(r'^error(?:\[[^\]]+\])?: (.+)$',stderr,re.M)
    kani.require(headers == ['assertion failed','aborting due to 1 previous error'],
                 'Unrelated global-bin negative failure')
    assertion = NEGATIVES[negative][2]
    line = str(source.read_text().splitlines().index(assertion)+1)
    locations = re.findall(r'^\s*--> (.+):(\d+):(\d+)\s*$',stderr,re.M)
    kani.require(locations and Path(locations[0][0]).resolve() == source.resolve()
        and locations[0][1] == line and assertion.strip() in stderr,
        'Wrong global-bin negative assertion')


def producer_inputs():
    return [PROOF,Path(__file__),Path(bin_live_count.__file__),Path(verus.__file__),
        Path(verus.__file__).with_suffix('.toml'),Path(kani.__file__),Path(kani.__file__).with_suffix('.toml'),
        Path(__file__).with_name('buddy_fragments.py'),kani.PLATFORM/'transient.rs',kani.PLATFORM/'allocation.rs',
        *[ROOT/'verification/proofs/allocator/kani'/n for n in ('buddy_bins.rs','buddy_bins_negative.rs','buddy_bins_heap_negative.rs','buddy_bins_negative_support.rs',
            'buddy_live_count.rs','buddy_live_count_negative.rs','buddy_support.rs')],
        *kani.kani_obligations.INPUTS,*kani.kani_install.INPUTS]


def verify_producers(producers, source_before, paths, tool):
    kani.require(set(producers) == {'buddy-bins','buddy-bins-negative','buddy-bins-heap-negative','buddy-live-count','buddy-live-count-negative'},
                 'Missing source bin/counter producer')
    kani.require(source_before == {str(p.relative_to(ROOT)):kani.sha(p) for p in paths},
                 'Global/native inputs changed')
    kani.kani_install.verify(tool,kani.TEMP)
    for suite,record in producers.items():
        kani.require(set(record)=={'output','exit_code','result_sha256','log_sha256'},'Incomplete source qualification')
        output=Path(record['output'])
        kani.require(output.is_relative_to(kani.TEMP/'runs') and output.is_dir(),'Wrong source result location')
        kani.validate_run(output,suite,record['exit_code'],expected_report_sha256=record['result_sha256'],
            expected_log_sha256=record['log_sha256'])
        inputs=json.loads((output/'inputs.json').read_text())
        kani.require(inputs['toolIdentity']==tool,'Source tool differs from global consumer')
        kani.require(all(source_before.get(name)==digest for name,digest in inputs['sources'].items()),
                     'Native producer source differs from global consumer')


def run(timeout):
    source=PROOF.read_text();audit(source);verus.validate_install()
    paths=producer_inputs();before={str(p.relative_to(ROOT)):kani.sha(p) for p in paths}
    sdk=kani.git(ROOT/'cdk-rsx','rev-parse','HEAD');kani.require(not kani.git(ROOT/'cdk-rsx','status','--porcelain'),'SDK must be clean')
    tool=kani.kani_install.capture(kani.TEMP)
    with (kani.TEMP/'.kani-runner.lock').open('w') as lock:
        fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
        producers={suite:kani.run(suite,90) for suite in ('buddy-bins','buddy-bins-negative','buddy-bins-heap-negative')}
        producers['buddy-live-count']=bin_live_count.run(False)
        producers['buddy-live-count-negative']=bin_live_count.run(True)
    verify_producers(producers,before,paths,tool)
    output=kani.TEMP/'runs'/(datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
        +'-global-bins-'+uuid.uuid4().hex[:8]);output.mkdir(parents=True)
    (output/'inputs.json').write_text(json.dumps({'factory':kani.git(ROOT,'rev-parse','HEAD'),'sdk':sdk,
        'sources':before,'nativeProducers':producers,'toolIdentity':tool,'requiredProofs':PROOFS,
        'scope':'separate canonical list representation/induction theorem; native/model correspondence is reviewed, not shared-kernel proof'},indent=2)+'\n')
    for negative in (None,*NEGATIVES):
        directory=output/(negative or 'positive');directory.mkdir()
        staged=directory/'global_bins.rs';text=source if negative is None else source[:-3]+NEGATIVES[negative][1]+'\n}\n'
        staged.write_text(text);digest=kani.sha(staged)
        argv=[verus.TOOL/'verus',staged,'--crate-type','lib','--crate-name','global_bins',
            '--output-json','--no-cheating','--num-threads','4','--log-dir',directory/'solver-logs']
        with (directory/'result.json').open('w') as out,(directory/'stderr.log').open('w') as err:
            result=subprocess.run([str(x) for x in argv],cwd=ROOT,env=verus.environment(),stdout=out,stderr=err,timeout=timeout)
        kani.require(kani.sha(staged)==digest,'Global model staged source changed')
        verify_producers(producers,before,paths,tool)
        kani.require(sdk==kani.git(ROOT/'cdk-rsx','rev-parse','HEAD') and not kani.git(ROOT/'cdk-rsx','status','--porcelain'),'SDK changed')
        verus.validate_install()
        summary=validate_model(verus.parse_report((directory/'result.json').read_text()),result.returncode,negative)
        if negative:validate_negative((directory/'stderr.log').read_text(),staged,negative)
        print(('EXPECTED_'+negative.upper().replace('-','_')+'_REJECTION' if negative else 'GLOBAL_MODEL_PASS')+': '+json.dumps(summary),flush=True)
    return output


def main():
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('--timeout',type=int,default=90)
    options=parser.parse_args()
    with (kani.TEMP/'.global-bins.lock').open('w') as lock:
        fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB);run(options.timeout)


if __name__=='__main__':
    try:main()
    except (RuntimeError,subprocess.CalledProcessError,subprocess.TimeoutExpired,BlockingIOError) as error:
        print('Global bin qualification refused: '+str(error),file=sys.stderr);sys.exit(1)
