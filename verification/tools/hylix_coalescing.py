#!/usr/bin/env python3
"""Complete Hylix release/coalescing kernels over an exclusive descriptor table."""
from pathlib import Path
import argparse,datetime,fcntl,hashlib,json,subprocess,sys,tomllib,uuid
import checkpoint_seal,kani,run_receipt,hylix_histories as prior
from provider_resource import complete_item
ROOT=kani.ROOT
SOURCE=prior.ARENA
PROOFS=ROOT/'verification/proofs/hylix-coalescing'
PIN=Path(__file__).with_suffix('.toml')
METHODS=('fn must<T>','fn release_slab(','fn remove_list(','fn insert_list(','fn retire_descriptor(','fn free_bin(','fn link_extent(','fn validate_slab(')
DECLS=('#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]\npub struct Block','impl Block {','#[derive(Clone, Copy, Default)]\nstruct Slab','struct Allocator {')
CONSTANTS=('BINS','FREE_BINS','HEADER_BYTES','COUNTER_BITS','COUNTER_MAX')
SUITES={'rebin':('positive.rs',{'complete_two_sided_release_and_rebin'}),
        'tail':('positive.rs',{'release_left_free_neighbor_and_tail_retreat'}),
        'negative':('negative.rs',{'removed_free_bin_head_does_not_survive_coalescing'})}
NEGATIVE='NEGATIVE_OLD_FREE_HEAD_STAYS_REGISTERED'
SCOPE=('native64 exact whole release_slab/remove_list/insert_list/retire_descriptor/free_bin/link_extent/validate_slab and allocator get_mut; '
       'exclusive executable seven-row metadata-IO projection, not actual descriptor cache/WorkingSet; 512-byte extents and seven protected descriptor IDs; '
       'full valid24-bit counter populations, both-sided non-tail merge and left-neighbor tail retreat, free/extent/descriptor lists and mask/frontier frames; '
       'live canonical-token guard and immediate released-token rejection only; no physical capabilities, arbitrary graph/history, full deallocate/claim/reuse or IC theorem')
def require(ok,message):kani.require(ok,'Hylix coalescing: '+message)
def manifest():
    data=tomllib.loads(PIN.read_text());files={str(p.relative_to(ROOT/'verification/proofs')):kani.sha(p) for p in PROOFS.glob('*.rs')}
    require(data['files']==files,'proof/support pin inventory differs');return data
def selected():
    source=SOURCE.read_text();items={n:complete_item(source,n) for n in (*METHODS,*DECLS)}
    for n in CONSTANTS:items['const '+n]=next(l for l in source.splitlines() if l.startswith('const '+n+':'))
    data=manifest();require(kani.sha(SOURCE)==data['product_sha256'] and {n:hashlib.sha256(s.encode()).hexdigest() for n,s in items.items()}==data['fragments'],'actual source differs')
    return items
def sources(suite):
    require(suite in SUITES,'unknown suite');items=selected()
    text='#![allow(dead_code,unexpected_cfgs)]\n#[cfg(not(all(target_pointer_width="64",target_endian="little")))] compile_error!("native64 scope");\nuse core::cell::RefCell;\n'
    text+='\n'.join(items[n] for n in DECLS)+'\n'+'\n'.join(items['const '+n] for n in CONSTANTS)+'\n'
    text+='include!('+json.dumps(str(PROOFS/'support.rs'))+');\nimpl Graph {\n'+'\n'.join(items[n] for n in METHODS)+'\n}\n'
    text+='include!('+json.dumps(str(PROOFS/SUITES[suite][0]))+');\nfn main(){}\n'
    return {'main.rs':text.encode()}
def stage(out,suite):
    files=sources(suite)
    for n,b in files.items():(out/n).write_bytes(b)
    return {n:kani.sha(out/n) for n in files}
def verify_stage(out,suite):
    require(all(run_receipt.regular(out/n) and (out/n).read_bytes()==b for n,b in sources(suite).items()),'canonical source differs')
def inputs():return [SOURCE,*[p for p in (ROOT/'verification/tools').iterdir() if p.is_file() and p.suffix in ('.py','.toml','.nix','.patch')],*sorted(PROOFS.glob('*.rs'))]
def snapshot():return {str(p.relative_to(ROOT)):kani.sha(p) for p in inputs()}
def directory(label):
    out=kani.TEMP/('hylix-coalescing-'+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')+'-'+label+'-'+uuid.uuid4().hex[:8]);out.mkdir();(out/'temp').mkdir();return out
def register():
    for suite,(_,hs) in SUITES.items():kani.EXPECTED_HARNESSES['hylix-coalescing-'+suite]=hs
    kani.NEGATIVE_CONTROLS['hylix-coalescing-negative']=NEGATIVE
def command(out,suite):
    argv=list(map(str,[kani.LAUNCHER/'kani',out/'main.rs','--target-dir',out/'target','-Z','unstable-options','--harness-timeout','90s','--exact','--export-json',out/'result.json']))
    for h in sorted(SUITES[suite][1]):argv+=['--harness',h]
    return argv
def validate(out,suite,code):
    data=manifest();summary=kani.validate_run(out,'hylix-coalescing-'+suite,code,manifest=data)
    if suite=='negative':
        report=json.loads((out/'result.json').read_text());failures=[c for r in report['verification_results']['results'] for c in r['checks'] if c['status']=='Failure']
        inventory=kani.kani_obligations.required('hylix-coalescing-'+suite,SUITES[suite][1],manifest=data)
        expected=[o for rows in inventory.values() for o in rows if o.category=='assertion' and o.description==kani.kani_obligations.normalized(json.dumps(NEGATIVE))]
        require(len(expected)==len(failures)==1 and kani.kani_obligations.check_identity(failures[0])==expected[0],'negative failed outside designated claim')
    return summary
def run(suite):
    register();original=run_receipt.checkout(ROOT);before=snapshot();data=manifest()
    inventory=kani.kani_obligations.required('hylix-coalescing-'+suite,SUITES[suite][1],manifest=data)
    tools=kani.kani_install.capture(kani.TEMP);out=directory(suite);files=stage(out,suite);env,settings=prior.proof_environment(out);argv=command(out,suite)
    receipt=run_receipt.write(ROOT,out,{**original,'sources':before,'staged':files,'binaries':tools,'scope':SCOPE,'suite':suite,'command':argv,'cwd':str(ROOT),'environment':settings,'manifest_sha256':kani.sha(PIN),'inventory':{h:[o.check() for o in rows] for h,rows in inventory.items()}})
    print('HYLIX_COALESCING_RUN',suite,out,flush=True)
    with (out/'run.log').open('w') as log:result=subprocess.run(argv,cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT)
    (out/'run.exit').write_text(str(result.returncode)+'\n')
    receipt.verify();require(snapshot()==before,'producer sources changed');verify_stage(out,suite);kani.kani_install.verify(tools,kani.TEMP)
    summary=validate(out,suite,result.returncode);seal=checkpoint_seal.capture(out,kind='hylix-coalescing-kani',qualification={'suite':suite,'summary':summary})
    print('HYLIX_COALESCING_PASS',suite,out,seal,flush=True);return out,seal
def body_control():
    original=run_receipt.checkout(ROOT);before=snapshot();out=directory('body-control');files=stage(out,'tail')
    path=out/'main.rs';text=path.read_text();anchor='allocator.tail = slab.before;';require(text.count(anchor)==1,'tail-repair source anchor differs')
    path.write_text(text.replace(anchor,'allocator.tail = at;'));files['main.rs']=kani.sha(path)
    receipt=run_receipt.write(ROOT,out,{**original,'sources':before,'staged':files,'binaries':{},'control':'wrong actual tail descriptor after retreat'})
    try:verify_stage(out,'tail')
    except RuntimeError as error:
        require(str(error)=='Hylix coalescing: canonical source differs','unrelated body rejection');receipt.verify();require(snapshot()==before,'control source differs')
        seal=checkpoint_seal.capture(out,kind='hylix-coalescing-source-control',qualification={'status':'EXPECTED_REJECTION'});return out,seal
    raise RuntimeError('Wrong actual tail repair admitted')
def audit(out,seal):
    out=Path(out).resolve();metadata=json.loads((out/'inputs.json').read_text())
    if 'tests' in metadata:prior.audit(out,seal);return
    original=run_receipt.checkout(ROOT);register();require(metadata['sources']==snapshot(),'audited source differs')
    if metadata.get('control'):
        record=checkpoint_seal.verify(out,seal,factory=original['factory'],sdk=original['sdk'],tools={})
        require((out/'main.rs').read_bytes()==sources('tail')['main.rs'].replace(b'allocator.tail = slab.before;',b'allocator.tail = at;') and record['kind']=='hylix-coalescing-source-control','source control differs')
    else:
        suite=metadata['suite'];tools=kani.kani_install.capture(kani.TEMP)
        record=checkpoint_seal.verify(out,seal,factory=original['factory'],sdk=original['sdk'],tools=tools)
        require(metadata['command']==command(out,suite) and metadata['cwd']==str(ROOT) and metadata['environment']==prior.proof_environment(out)[1] and metadata['manifest_sha256']==kani.sha(PIN),'proof declaration differs')
        verify_stage(out,suite);summary=validate(out,suite,int((out/'run.exit').read_text()))
        require(record['kind']=='hylix-coalescing-kani' and record['qualification']=={'suite':suite,'summary':summary},'proof qualification differs')
    require(snapshot()==metadata['sources'] and run_receipt.checkout(ROOT)==original,'audit inputs changed');print('HYLIX_COALESCING_AUDIT_PASS',out,seal,flush=True)
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('suite',choices=('all','audit','native','body-control',*SUITES),nargs='?',default='all');p.add_argument('--output',type=Path);p.add_argument('--seal-sha256');a=p.parse_args()
    with (kani.TEMP/'.hylix-coalescing.lock').open('w') as lock:
        fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
        if a.suite=='audit':require(a.output is not None and a.seal_sha256 is not None,'audit needs output/seal');audit(a.output,a.seal_sha256);return
        outputs=[]
        if a.suite in ('all','body-control'):outputs.append(body_control())
        if a.suite in ('all','native'):outputs.append(prior.native())
        for suite in SUITES if a.suite=='all' else (() if a.suite in ('native','body-control') else (a.suite,)):outputs.append(run(suite))
        if a.suite=='all':
            out=directory('cohort');path=out/'map.json';path.write_text(json.dumps({'checkout':run_receipt.checkout(ROOT),'artifacts':[{'output':str(p),'seal_sha256':s} for p,s in outputs]},indent=2)+'\n');print('HYLIX_COALESCING_COHORT',path,kani.sha(path),flush=True)
if __name__=='__main__':
    try:main()
    except (RuntimeError,subprocess.CalledProcessError,BlockingIOError,ValueError,KeyError) as error:print('Hylix coalescing refused:',error,file=sys.stderr);sys.exit(1)
