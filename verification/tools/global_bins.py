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
import run_receipt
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
NATIVE_SUITES = ('buddy-bins','buddy-bins-negative','buddy-bins-heap-negative')
COUNTER_SUITES = tuple(bin_live_count.EXPECTED)
STAGED_FILES = ('main.rs','transient.rs')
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
    return [PROOF,Path(__file__),Path(run_receipt.__file__),Path(bin_live_count.__file__),Path(verus.__file__),
        Path(verus.__file__).with_suffix('.toml'),Path(kani.__file__),Path(kani.__file__).with_suffix('.toml'),
        Path(__file__).with_name('buddy_fragments.py'),kani.PLATFORM/'transient.rs',kani.PLATFORM/'allocation.rs',
        *[ROOT/'verification/proofs/allocator/kani'/n for n in ('buddy_bins.rs','buddy_bins_negative.rs','buddy_bins_heap_negative.rs','buddy_bins_negative_support.rs',
            'buddy_live_count.rs','buddy_live_count_negative.rs','buddy_support.rs')],
        *kani.kani_obligations.INPUTS,*kani.kani_install.INPUTS]


def producer_paths(suite):
    """Independent, complete input admission for each native producer."""
    kani.require(suite in (*NATIVE_SUITES,*COUNTER_SUITES), 'Unknown bin producer')
    proofs=ROOT/'verification/proofs/allocator/kani'
    if suite in NATIVE_SUITES:
        paths=[kani.PLATFORM/'allocation.rs',kani.PLATFORM/'transient.rs',proofs/kani.SUITES[suite][0],
               proofs/'buddy_support.rs']
        if suite.endswith('-negative'):paths.append(proofs/'buddy_bins_negative_support.rs')
    else:
        paths=[kani.PLATFORM/'transient.rs',kani.PLATFORM/'allocation.rs',
               proofs/('buddy_live_count_negative.rs' if suite.endswith('-negative') else 'buddy_live_count.rs'),
               proofs/'buddy_support.rs',Path(bin_live_count.__file__),Path(__file__).with_name('buddy_fragments.py')]
    return [*paths,Path(kani.__file__),Path(kani.__file__).with_suffix('.toml'),
            *kani.kani_obligations.INPUTS,*kani.kani_install.INPUTS]


def producer_staging(suite):
    """Reconstruct both compiled files, including exact native/prefix bytes."""
    original=(kani.PLATFORM/'transient.rs').read_bytes()
    proof=(ROOT/'verification/proofs/allocator/kani'/kani.SUITES[suite][0] if suite in NATIVE_SUITES
           else bin_live_count.PROOFS/('buddy_live_count_negative.rs' if suite.endswith('-negative') else 'buddy_live_count.rs'))
    wrapper,fragment=(b'',None) if suite in NATIVE_SUITES else bin_live_count.stage(original)
    tail=wrapper+('\n#[cfg(kani)] mod proofs { include!('+json.dumps(str(proof))+'); }\n').encode()
    main=('extern crate core;\n#[path='+json.dumps(str(kani.PLATFORM/'allocation.rs'))
          +'] mod allocation;\nmod transient;\nfn main() {}\n').encode()
    return {'main.rs':main,'transient.rs':original+tail},len(original),fragment


def producer_files(output):
    """Fresh producer artifacts must be direct, regular files in our run root."""
    output=Path(output)
    runs=kani.TEMP/'runs'
    kani.require(output.parent==runs and output.is_dir() and not output.is_symlink()
        and runs.is_dir() and not runs.is_symlink(),'Wrong source result location')
    files={name:output/name for name in ('inputs.json','result.json','run.log',*STAGED_FILES)}
    kani.require(all(path.is_file() and not path.is_symlink() for path in files.values()),
                 'Missing or symlinked native metadata/staged/result file')
    return files


def is_digest(value):
    return type(value) is str and re.fullmatch(r'[0-9a-f]{64}',value) is not None


def verify_producers(producers, source_before, paths, tool, sdk, factory):
    kani.require(type(producers) is dict and set(producers) == set((*NATIVE_SUITES,*COUNTER_SUITES)),
                 'Missing source bin/counter producer')
    _verify_records(producers, source_before, paths, tool, sdk, factory)


def verify_bins(producers, source_before, paths, tool, sdk, factory):
    """Consume only the fixed complete native link/unlink/rebin family."""
    kani.require(type(producers) is dict and set(producers) == set(NATIVE_SUITES),
                 'Missing or extra source bin producer; duplicate suite collections are refused')
    _verify_records(producers, source_before, paths, tool, sdk, factory)


def _verify_records(producers, source_before, paths, tool, sdk, factory):
    kani.require(source_before == {str(p.relative_to(ROOT)):kani.sha(p) for p in paths},
                 'Global/native inputs changed')
    kani.require(sdk==kani.git(ROOT/'cdk-rsx','rev-parse','HEAD')
        and not kani.git(ROOT/'cdk-rsx','status','--porcelain')
        and factory==kani.git(ROOT,'rev-parse','HEAD')
        and not kani.git(ROOT,'status','--porcelain'),'Global/native checkout identity changed')
    kani.kani_install.verify(tool,kani.TEMP)
    for suite,record in producers.items():
        kani.require(type(record) is dict and set(record)=={'output','exit_code','result_sha256','log_sha256',
            'inputs_sha256','staged_sha256'} and type(record['output']) is str
            and type(record['exit_code']) is int and record['exit_code']==int(suite.endswith('-negative'))
            and all(is_digest(record[key]) for key in ('result_sha256','log_sha256','inputs_sha256'))
            and type(record['staged_sha256']) is dict and set(record['staged_sha256'])==set(STAGED_FILES)
            and all(is_digest(value) for value in record['staged_sha256'].values()),'Incomplete source qualification')
        output=Path(record['output']);files=producer_files(output)
        kani.require(kani.sha(files['inputs.json'])==record['inputs_sha256'],'Native producer metadata changed')
        kani.require(all(kani.sha(files[name])==record['staged_sha256'][name] for name in STAGED_FILES),
                     'Native producer staged files changed')
        staged,prefix,fragment=producer_staging(suite)
        kani.require(all(files[name].read_bytes()==staged[name] for name in STAGED_FILES),
                     'Native staged files differ from exact source/configuration')
        sources={str(p.relative_to(ROOT)):kani.sha(p) for p in producer_paths(suite)}
        kani.require(all(is_digest(digest) and source_before.get(name)==digest for name,digest in sources.items()),
                     'Native producer source differs from global consumer')
        expected={'factory':factory,'sdk':sdk,'sdkStatus':'','sources':sources,'toolIdentity':tool}
        if suite in NATIVE_SUITES:
            expected.update(staged=record['staged_sha256'],exactProductionPrefixBytes=prefix)
        else:
            expected.update(staged=record['staged_sha256'],sourceFragment=fragment)
        kani.require(verus.parse_report(files['inputs.json'].read_text())==expected,
                     'Native producer metadata/source/configuration differs')
        kani.validate_run(output,suite,record['exit_code'],expected_report_sha256=record['result_sha256'],
            expected_log_sha256=record['log_sha256'])


def run(timeout):
    checkout=run_receipt.checkout(ROOT)
    source=PROOF.read_text();audit(source);verus.validate_install()
    paths=producer_inputs();before={str(p.relative_to(ROOT)):kani.sha(p) for p in paths}
    sdk=checkout['sdk'];factory=checkout['factory']
    tool=kani.kani_install.capture(kani.TEMP)
    with (kani.TEMP/'.kani-runner.lock').open('w') as lock:
        fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
        producers={suite:kani.run(suite,90) for suite in NATIVE_SUITES}
        producers['buddy-live-count']=bin_live_count.run(False)
        producers['buddy-live-count-negative']=bin_live_count.run(True)
    verify_producers(producers,before,paths,tool,sdk,factory)
    output=kani.TEMP/'runs'/(datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
        +'-global-bins-'+uuid.uuid4().hex[:8]);output.mkdir(parents=True)
    staged_inputs={}
    for negative in (None,*NEGATIVES):
        directory=output/(negative or 'positive');directory.mkdir()
        staged=directory/'global_bins.rs'
        staged.write_text(source if negative is None else source[:-3]+NEGATIVES[negative][1]+'\n}\n')
        staged_inputs[str(staged.relative_to(output))]=kani.sha(staged)
    receipt=run_receipt.write(ROOT,output,{**checkout,'staged':staged_inputs,
        'sources':before,'nativeProducers':producers,'toolIdentity':tool,'requiredProofs':PROOFS,
        'scope':'separate canonical list representation/induction theorem; native/model correspondence is reviewed, not shared-kernel proof'})
    for negative in (None,*NEGATIVES):
        directory=output/(negative or 'positive')
        staged=directory/'global_bins.rs'
        argv=[verus.TOOL/'verus',staged,'--crate-type','lib','--crate-name','global_bins',
            '--output-json','--no-cheating','--num-threads','4','--log-dir',directory/'solver-logs']
        with (directory/'result.json').open('w') as out,(directory/'stderr.log').open('w') as err:
            result=subprocess.run([str(x) for x in argv],cwd=ROOT,env=verus.environment(),stdout=out,stderr=err,timeout=timeout)
        receipt.verify()
        verify_producers(producers,before,paths,tool,sdk,factory)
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
