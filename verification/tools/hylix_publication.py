#!/usr/bin/env python3
"""Source-bound Hylix context/dirty-range seed and actual native publication paths."""
from pathlib import Path
import argparse
import datetime
import fcntl
import hashlib
import json
import os
import resource
import subprocess
import sys
import tomllib
import uuid
import kani
import native_witness
import run_receipt
from provider_resource import complete_item

ROOT=kani.ROOT
SDK=ROOT/'cdk-rsx/ver1/crates'
WORKING=SDK/'cdk-rsx-engine-hylix/src/working_set.rs'
CONTEXT=WORKING.with_name('context.rs')
ARENA=WORKING.with_name('arena.rs')
PROOFS=ROOT/'verification/proofs/hylix/kani'
NATIVE=ROOT/'verification/proofs/hylix/native/publication.rs'
MANIFEST=Path(__file__).with_suffix('.toml')
COMPONENTS=[kani.PLATFORM/'memory.rs',*[kani.PLATFORM/('memory/'+n+'.rs') for n in ('error','region','page_pool')]]
STORAGE_ITEMS=('#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]\npub struct Block','impl Block {','pub trait Storage {')
SUITES={
    'context':('context_publication.rs',{'context::proofs::'+n for n in (
        'actual_update_finishes_after_normal_and_returned_error',
        'actual_query_discards_and_cannot_obtain_mutable_storage',
        'actual_constructed_loan_ends_before_finalization_and_next_epoch',
        'actual_epoch_check_and_drop_have_exact_conditional_scalar_effect')}),
    'err-negative':('context_negative.rs',{'context::proofs::negative_returned_error_discards_instead_of_finishing'}),
    'query-negative':('context_negative.rs',{'context::proofs::negative_query_calls_finish'}),
    'epoch-negative':('context_negative.rs',{'context::proofs::negative_stale_guard_can_publish'}),
    'dirty':('dirty_ranges.rs',{'working_set::proofs::actual_segment_dirty_union_empty_and_clear'}),
    'dirty-negative':('dirty_ranges_negative.rs',{'working_set::proofs::negative_later_edit_replaces_prior_dirty_interval'}),
    'cold-research':('publication_probe.rs',{'working_set::proofs::actual_working_set_frontend_probe'}),
}
NEGATIVES={'err-negative':'NEGATIVE_CONTROL_HYLIX_ERR_DISCARDS',
    'query-negative':'NEGATIVE_CONTROL_HYLIX_QUERY_FINISHES',
    'epoch-negative':'NEGATIVE_CONTROL_HYLIX_STALE_GUARD_ACCEPTED',
    'dirty-negative':'NEGATIVE_CONTROL_HYLIX_PRIOR_DIRTY_RANGE_LOST'}


def register():
    for key,(_,harnesses) in SUITES.items():kani.EXPECTED_HARNESSES['hylix-publication-'+key]=harnesses
    for key,text in NEGATIVES.items():kani.NEGATIVE_CONTROLS['hylix-publication-'+key]=text


def inputs():
    helpers=[p for p in (ROOT/'verification/tools').iterdir() if p.is_file() and p.suffix in ('.py','.toml','.nix','.patch')]
    return list(dict.fromkeys([WORKING,CONTEXT,ARENA,*COMPONENTS,*sorted(PROOFS.glob('*.rs')),NATIVE,MANIFEST,
        *helpers,ROOT/'cdk-rsx/ver1/rust-toolchain.toml']))


def snapshot():return {str(p.relative_to(ROOT)):kani.sha(p) for p in inputs()}


def local_manifest(before):
    source=MANIFEST.read_bytes()
    kani.require(hashlib.sha256(source).hexdigest()==before[str(MANIFEST.relative_to(ROOT))],
                 'Hylix manifest changed after source capture')
    return tomllib.loads(source.decode())


def storage_source():
    original=ARENA.read_text()
    fragments={marker:complete_item(original,marker) for marker in STORAGE_ITEMS}
    staged='use crate::{Error,Result};\n'+'\n'.join(fragments.values())+'\n'
    staged+='pub(crate) fn fixture_block()->Block { Block { offset:1,generation:1 } }\n'
    return staged,{key:hashlib.sha256(value.encode()).hexdigest() for key,value in fragments.items()}


def stage(output,suite):
    (output/'memory').mkdir()
    (output/'memory.rs').write_bytes(COMPONENTS[0].read_bytes())
    for source in COMPONENTS[1:]:(output/'memory'/source.name).write_bytes(source.read_bytes())
    storage,fragments=storage_source();(output/'storage.rs').write_text(storage)
    working_tail=context_tail=''
    if suite=='native':
        (output/'native_publication.rs').write_bytes(NATIVE.read_bytes())
        working_tail='\n#[path="native_publication.rs"] pub mod native_cases;\n'
    else:
        filename,harnesses=SUITES[suite]
        selected=PROOFS/filename
        support=(PROOFS/'context_support.rs') if next(iter(harnesses)).startswith('context::') else None
        tail='\n#[cfg(kani)] mod proofs { '+('include!('+json.dumps(str(support))+'); ' if support else '')
        tail+='include!('+json.dumps(str(selected))+'); }\n'
        if support:context_tail=tail
        else:working_tail=tail
    (output/'working_set.rs').write_bytes(WORKING.read_bytes()+working_tail.encode())
    (output/'context.rs').write_bytes(CONTEXT.read_bytes()+context_tail.encode())
    entry='working_set::native_cases::run();' if suite=='native' else ''
    (output/'main.rs').write_text('#![allow(dead_code,unexpected_cfgs)]\nextern crate self as cdk_rsx_platform;\n'
        'pub mod memory; pub use memory::{MemoryError as Error,MemoryResult as Result};\n'
        'mod storage;pub use storage::{Storage,Block};mod context;mod working_set;\nfn main(){'+entry+'}\n')
    files={str(p.relative_to(output)):kani.sha(p) for p in output.rglob('*') if p.is_file()}
    return files,fragments


def output_dir(label):
    stamp=datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
    output=kani.TEMP/('hylix-publication-'+label+'-'+stamp+'-'+uuid.uuid4().hex[:8]);output.mkdir();return output


def unchanged(before,receipt,tools=None):
    receipt.verify();kani.require(snapshot()==before,'Hylix input changed')
    if tools is not None:kani.kani_install.verify(tools,kani.TEMP)


def run(suite,timeout):
    run_receipt.checkout(ROOT);key='hylix-publication-'+suite
    before=snapshot();manifest=local_manifest(before)
    kani.kani_obligations.required(key,SUITES[suite][1],manifest=manifest)
    tools=kani.kani_install.capture(kani.TEMP)
    output=output_dir(suite);staged,fragments=stage(output,suite)
    scope=('actual complete context source and actual Block/Storage declarations, one conditional 16-byte '
        'Storage image/trace with read-only discard and exact I/O; method-local epoch scalar premise '
        'separate from reached guard construction' if suite in ('context','err-negative','query-negative','epoch-negative') else
        'actual complete WorkingSet source, actual Segment scalar dirty interval effects with a real 512-byte '
        'scoped word owner; bounded valid edit ranges, no HashMap/Rc/cache-publication theorem')
    if suite=='cold-research':scope='unqualified actual cold WorkingSet 512-byte segment, one-slot cache, 1536-byte provider feasibility'
    receipt=run_receipt.write(ROOT,output,{'sources':before,'staged':staged,'toolIdentity':tools,
        'sourceFragments':fragments,'hostStackBytes':list(resource.getrlimit(resource.RLIMIT_STACK)),
        'scope':'native64; '+scope+'; std/raw/verifier premises explicit; not an IC/world/Arena/Store ownership theorem'})
    env=kani.environment();env['CARGO_HOME']=str(kani.TEMP/'hylix-cargo-home')
    env['RUSTFLAGS']='--edition=2024 -A dead_code --check-cfg=cfg(test)'
    argv=[kani.LAUNCHER/'kani',output/'main.rs','--target-dir',output/'target','-Z','unstable-options',
        '--harness-timeout',str(timeout)+'s','--exact','--export-json',output/'result.json']
    for harness in sorted(SUITES[suite][1]):argv+=['--harness',harness]
    print('Hylix '+suite+': '+str(output),flush=True)
    with (output/'run.log').open('w') as log:
        result=subprocess.run([str(x) for x in argv],cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT)
    unchanged(before,receipt,tools)
    summary=kani.validate_run(output,key,result.returncode,manifest=manifest)
    print(json.dumps({'suite':key,'status':kani.result_status(key),'summary':summary,'output':str(output)},indent=2),flush=True)
    return output


def native():
    run_receipt.checkout(ROOT);before,compiler=snapshot(),native_witness.compiler_identity()
    output=output_dir('native');staged,fragments=stage(output,'native')
    receipt=run_receipt.write(ROOT,output,{'sources':before,'staged':staged,'compiler':compiler,'sourceFragments':fragments,
        'scope':'native-only complete actual WorkingSet/context source; finite event/byte integration over '
                'exclusive owned 1536-byte provider and forwarding Storage fixture, no decoded Arena metadata; not formal engine ownership or IC rollback'})
    env=native_witness.environment(Path(compiler['path']));artifact=output/'witness'
    argv=[compiler['path'],'--edition=2024','--target',kani.PIN['target'],'-Cpanic=unwind',output/'main.rs','-o',artifact]
    with (output/'compile.log').open('wb') as log:
        compiled=subprocess.run([str(x) for x in argv],cwd=output,env=env,stdout=log,stderr=subprocess.STDOUT,timeout=120)
    unchanged(before,receipt);kani.require(native_witness.compiler_identity()==compiler,'Native compiler changed')
    kani.require(compiled.returncode==0 and native_witness.regular(artifact) and os.access(artifact,os.X_OK),'Hylix native fixture compilation failed')
    sealed={name:kani.sha(output/name) for name in ('compile.log','witness')}
    with (output/'run.stdout').open('wb') as stdout,(output/'run.stderr').open('wb') as stderr:
        ran=subprocess.run([str(artifact)],cwd=output,env=env,stdout=stdout,stderr=stderr,timeout=30)
    unchanged(before,receipt);kani.require(native_witness.compiler_identity()==compiler,'Native compiler changed')
    kani.require(all(native_witness.regular(output/name) and kani.sha(output/name)==digest for name,digest in sealed.items()),'Native artifact changed')
    kani.require(ran.returncode==0 and (output/'run.stdout').read_bytes()==b'hylix_actual_publication_context_ok\n','Hylix native context failed')
    files={**staged,**sealed,**{name:kani.sha(output/name) for name in ('run.stdout','run.stderr')}}
    record={'compiler':compiler,'sources':before,'files':files,'scope':'native finite integration only'}
    (output/'native.json').write_text(json.dumps(record,indent=2)+'\n')
    kani.require(all(native_witness.regular(output/name) and kani.sha(output/name)==digest for name,digest in files.items()),'Native context output changed')
    print(json.dumps({'suite':'hylix-publication-native','status':'PASS','output':str(output)},indent=2),flush=True)
    return output


def main():
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('suite',nargs='?',default='all',choices=('all','native',*SUITES));parser.add_argument('--timeout',type=int,default=90)
    args=parser.parse_args();register()
    with (kani.TEMP/'.kani-runner.lock').open('w') as lock:
        fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
        if args.suite in ('all','native'):native()
        for suite in [s for s in SUITES if not s.endswith('-research')] if args.suite=='all' else (() if args.suite=='native' else (args.suite,)):run(suite,args.timeout)


if __name__=='__main__':
    try:main()
    except (RuntimeError,subprocess.CalledProcessError,BlockingIOError) as error:
        print('Verification refused: '+str(error),file=sys.stderr);sys.exit(1)
