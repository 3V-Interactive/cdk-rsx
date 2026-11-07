#!/usr/bin/env python3
"""Actual WorkingSet load failure/retry protocol with explicit finite lower seams."""
from pathlib import Path
import argparse,datetime,fcntl,hashlib,json,subprocess,sys,tomllib,uuid
import os
import checkpoint_seal,creusot,kani,run_receipt,working_set_coherence as prior
from rust_source import complete_item
ROOT=kani.ROOT
SOURCE=prior.SOURCE
PROOFS=ROOT/'verification/proofs/working-set-load'
PIN=Path(__file__).with_suffix('.toml')
METHODS=('load','finish','abort','discard','view_method')
SUITES={'select':('positive.rs',{'working_set::fifo_produces_the_unpinned_victim_and_preserves_live_neighbor'}),
        'refuse':('positive.rs',{'working_set::all_pinned_fifo_produces_no_victim_and_frames_owners'}),
        'failure':('positive.rs',{'working_set::failed_recycled_refill_preserves_pinned_dirty_neighbor'}),
        'retry':('positive.rs',{'working_set::failed_refill_retry_and_finish_publishes_surviving_dirty_bytes'}),
        'all-pinned':('positive.rs',{'working_set::all_pinned_refill_is_uncached_and_frames_both_live_views'}),
        'all-pinned-retry':('positive.rs',{'working_set::all_pinned_failed_refill_retries_without_cache_admission'}),
        'negative':('negative.rs',{'working_set::returned_error_does_not_undo_victim_publication'}),
        'pin-negative':('negative.rs',{'working_set::pinned_fifo_front_cannot_be_the_evicted_victim'}),
        'admission-negative':('negative.rs',{'working_set::all_pinned_result_has_no_resident_slot'})}
NEGATIVES={'negative':'NEGATIVE_LOAD_ERROR_UNDOES_VICTIM_WRITE',
           'pin-negative':'NEGATIVE_PINNED_FIFO_FRONT_EVICTED',
           'admission-negative':'NEGATIVE_ALL_PINNED_RESULT_IS_RESIDENT'}
CONTROLS={
    'body-control':('self.memory.borrow().read(offset, refill.bytes_mut())?;',
                    'let _ = self.memory.borrow().read(offset, refill.bytes_mut());'),
    'pin-control':('Rc::strong_count(state.segments.get(&candidate).unwrap()) == 1',
                   'Rc::strong_count(state.segments.get(&candidate).unwrap()) >= 1'),
    'rotation-control':('state.fifo.push_back(candidate);','let _ = candidate;'),
}
BASE_ENVIRONMENT={'PATH':'/run/current-system/sw/bin:/usr/bin:/bin','LANG':'C.UTF-8','LC_ALL':'C.UTF-8','TZ':'UTC','RUSTUP_AUTO_INSTALL':'0','GIT_CONFIG_NOSYSTEM':'1','GIT_CONFIG_GLOBAL':'/dev/null'}
SCOPE=('native64 little-endian; exact load FIFO/Rc strong-count selection phase and actual returned-victim/state join through original eviction/refill/publication phases, complete finish/discard/abort/view and State mark/remove; real Segment/Buffer/Rc/Cell/RefCell/Memory/View effects; '
       'external exclusive State receiver boundary; executable two-slot resident-map and Scoped allocator seams; two residents and up to two immutable pins; '
       'eight-byte verification buffers and bounded24-byte backing, successful victim publication before partial refill Err then retry/finish; '
       'not complete load dispatch/outer State RefCell producer, public constructor/production min512 geometry, std HashMap, Pool/physical authority, arbitrary history, Rust-alias permission or IC theorem')

def require(ok,message):kani.require(ok,'WorkingSet load: '+message)
def digest(text):return hashlib.sha256(text.encode()).hexdigest()
def manifest():
    data=tomllib.loads(PIN.read_text())
    files={str(p.relative_to(ROOT/'verification/proofs')):kani.sha(p) for p in PROOFS.glob('*.rs')}
    require(files==data['files'],'proof/support pins differ');return data
def selected():
    source=SOURCE.read_text();prefix=source[:source.index('pub(crate) struct WorkingSet<M: Memory> {')]
    raw_buffer=complete_item(prefix,'fn buffer(')
    map_type='HashMap<u64, Rc<Segment>, BuildHasherDefault<OffsetHash>>'
    imports=('use crate::{Error, Result};\n','use cdk_rsx_platform::memory::Memory;\n')
    projected=prefix.replace(raw_buffer,'/* supplied initialized Buffer allocator */').replace(map_type,'ResidentMap')
    for value in imports:projected=projected.replace(value,'')
    restored=projected.replace('/* supplied initialized Buffer allocator */',raw_buffer).replace('ResidentMap',map_type)
    # Both original imports appear directly before core imports in the source.
    anchor='use core::{'
    restored=restored.replace(anchor,''.join(imports)+anchor,1)
    require(restored==prefix,'source projection is not reversible')
    impl_source=complete_item(source,'impl<M: Memory> WorkingSet<M> {')
    items={n:complete_item(impl_source,'fn '+n.removesuffix('_method')+'(') for n in METHODS}
    items['working_set']=complete_item(source,'pub(crate) struct WorkingSet<M: Memory> {')
    items['view']=next(line for line in source.splitlines() if line.startswith("struct View<'a>"))
    items['view_drop']=complete_item(source,"impl Drop for View<'_>")
    items['prefix']=prefix
    load=items['load'];start=load.index('            let mut victim = None;')
    end=load.index('            if let Some(victim) = victim {',start)
    items['selection_phase']=load[start:end]
    start=load.index('                let segment = state.segments.remove(&victim)')
    end=load.index('\n            } else {',start)
    items['evict_phase']=load[start:end]
    start=load.index('        let mut segment = recycled.unwrap_or_else')
    items['refill_phase']=load[start:load.rfind('}')]
    data=manifest();require(kani.sha(SOURCE)==data['product_sha256'] and {n:digest(v) for n,v in items.items()}==data['fragments'],'actual source differs')
    return projected,items
def sources(suite):
    require(suite in SUITES,'unknown suite');prefix,items=selected()
    body=prefix+'\ninclude!('+json.dumps(str(PROOFS/'support.rs'))+');\n'+items['working_set']+'\n'+items['view']+'\n'+items['view_drop']+'\nfn select_victim(state:&mut State)->Option<u64> {\n'+items['selection_phase']+'\nvictim\n}\nimpl<M:Memory> WorkingSet<M>{\n'+'\n'.join(items[n] for n in METHODS if n!='load')+'\nfn evict_selected(&self,state:&mut State,victim:u64)->Result<Rc<Segment>> {let mut recycled=None;\n'+items['evict_phase']+'\nOk(recycled.unwrap())}\nfn refill_selected(&self,offset:u64,state:&mut State,recycled:Option<Rc<Segment>>,cacheable:bool)->Result<Rc<Segment>> {\n'+items['refill_phase']+'\n}\n}\ninclude!('+json.dumps(str(PROOFS/SUITES[suite][0]))+');\n'
    return {'main.rs':b'#![allow(dead_code,unexpected_cfgs)]\n#[cfg(not(all(target_pointer_width="64",target_endian="little")))] compile_error!("native64 scope");\nmod working_set;fn main(){}\n','working_set.rs':body.encode()}
def stage(out,suite):
    files=sources(suite)
    for n,data in files.items():(out/n).write_bytes(data)
    return {n:kani.sha(out/n) for n in files}
def verify_stage(out,suite):
    require(all(run_receipt.regular(out/n) and (out/n).read_bytes()==data for n,data in sources(suite).items()),'canonical source differs')
def inputs():
    return list(dict.fromkeys([*prior.inputs(),SOURCE,*[p for p in (ROOT/'verification/tools').iterdir() if p.is_file() and p.suffix in ('.py','.toml','.nix','.patch')],*sorted(PROOFS.glob('*.rs'))]))
def snapshot():return {str(p.relative_to(ROOT)):kani.sha(p) for p in inputs()}
def directory(label):
    out=kani.TEMP/('working-set-load-'+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')+'-'+label+'-'+uuid.uuid4().hex[:8]);out.mkdir();return out
def register():
    for s,(_,hs) in SUITES.items():kani.EXPECTED_HARNESSES['working-set-load-'+s]=hs
    for suite,marker in NEGATIVES.items():kani.NEGATIVE_CONTROLS['working-set-load-'+suite]=marker
def command(out,suite):
    argv=list(map(str,[kani.LAUNCHER/'kani',out/'main.rs','--target-dir',out/'target','-Z','unstable-options','--harness-timeout','90s','--exact','--export-json',out/'result.json']))
    for h in sorted(SUITES[suite][1]):argv+=['--harness',h]
    return argv+['--cbmc-args','--unwindset','memcmp.0:9']
def validate(out,suite,code):
    data=manifest();summary=kani.validate_run(out,'working-set-load-'+suite,code,manifest=data)
    if suite in NEGATIVES:
        report=json.loads((out/'result.json').read_text());failures=[c for row in report['verification_results']['results'] for c in row['checks'] if c['status']=='Failure']
        inventory=kani.kani_obligations.required('working-set-load-'+suite,SUITES[suite][1],manifest=data)
        expected=[o for rows in inventory.values() for o in rows if o.category=='assertion' and o.description==kani.kani_obligations.normalized(json.dumps(NEGATIVES[suite]))]
        require(len(failures)==len(expected)==1 and kani.kani_obligations.check_identity(failures[0])==expected[0],'negative failed outside designated claim')
    return summary
def run(suite):
    register();original=run_receipt.checkout(ROOT);before=snapshot();data=manifest()
    inventory=kani.kani_obligations.required('working-set-load-'+suite,SUITES[suite][1],manifest=data)
    tools=kani.kani_install.capture(kani.TEMP);out=directory(suite);files=stage(out,suite)
    env,settings=prior.proof_environment();argv=command(out,suite)
    receipt=run_receipt.write(ROOT,out,{**original,'sources':before,'staged':files,'binaries':tools,'scope':SCOPE,'suite':suite,'command':argv,'cwd':str(ROOT),'environment':settings,'manifest_sha256':kani.sha(PIN),'inventory':{h:[o.check() for o in rows] for h,rows in inventory.items()}})
    print('WORKING_SET_LOAD_RUN',suite,out,flush=True)
    with (out/'run.log').open('w') as log:result=subprocess.run(argv,cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT)
    (out/'run.exit').write_text(str(result.returncode)+'\n')
    receipt.verify();require(snapshot()==before,'producer source changed');verify_stage(out,suite);kani.kani_install.verify(tools,kani.TEMP)
    summary=validate(out,suite,result.returncode)
    seal=checkpoint_seal.capture(out,kind='working-set-load-kani',qualification={'suite':suite,'summary':summary})
    print('WORKING_SET_LOAD_PASS',suite,out,seal,flush=True);return out,seal
def mutated_source(label):
    text=sources('failure')['working_set.rs'].decode();anchor,replacement=CONTROLS[label]
    require(text.count(anchor)==1,'source control anchor changed: '+label)
    return text.replace(anchor,replacement).encode()
def body_control(label):
    original=run_receipt.checkout(ROOT);before=snapshot();out=directory(label);files=stage(out,'failure')
    path=out/'working_set.rs';path.write_bytes(mutated_source(label));files['working_set.rs']=kani.sha(path)
    receipt=run_receipt.write(ROOT,out,{**original,'sources':before,'staged':files,'binaries':{},'control':label})
    try:verify_stage(out,'failure')
    except RuntimeError as error:
        require(str(error)=='WorkingSet load: canonical source differs','unrelated source-control rejection');receipt.verify();require(snapshot()==before,'control inputs changed')
        seal=checkpoint_seal.capture(out,kind='working-set-load-source-control',qualification={'control':label,'status':'EXPECTED_REJECTION'});return out,seal
    raise RuntimeError('Changed actual source admitted: '+label)
def audit(out,seal):
    out=Path(out).resolve();metadata=json.loads((out/'inputs.json').read_text())
    if metadata.get('native'):prior.audit(out,seal);return
    original=run_receipt.checkout(ROOT);register()
    require(metadata['sources']==snapshot(),'audit source differs')
    if metadata.get('control'):
        record=checkpoint_seal.verify(out,seal,factory=original['factory'],sdk=original['sdk'],tools={})
        label=metadata['control'];require(label in CONTROLS,'unknown source control')
        expected=mutated_source(label)
        require((out/'working_set.rs').read_bytes()==expected and record['kind']=='working-set-load-source-control'
                and record['qualification']=={'control':label,'status':'EXPECTED_REJECTION'},'audited source control differs')
    else:
        suite=metadata['suite'];tools=kani.kani_install.capture(kani.TEMP)
        record=checkpoint_seal.verify(out,seal,factory=original['factory'],sdk=original['sdk'],tools=tools)
        inventory=kani.kani_obligations.required('working-set-load-'+suite,SUITES[suite][1],manifest=manifest())
        require(metadata['command']==command(out,suite) and metadata['cwd']==str(ROOT) and metadata['environment']==prior.proof_environment()[1] and metadata['manifest_sha256']==kani.sha(PIN)
                and metadata['scope']==SCOPE and metadata['inventory']=={h:[o.check() for o in rows] for h,rows in inventory.items()},'audited declaration differs')
        verify_stage(out,suite);code=int((out/'run.exit').read_text());summary=validate(out,suite,code)
        require(record['kind']=='working-set-load-kani' and record['qualification']=={'suite':suite,'summary':summary},'audited qualification differs')
    require(snapshot()==metadata['sources'] and run_receipt.checkout(ROOT)==original,'audit inputs changed')
    print('WORKING_SET_LOAD_AUDIT_PASS',out,seal,flush=True)
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('suite',choices=('all','audit','native',*CONTROLS,*SUITES),nargs='?',default='all');p.add_argument('--output',type=Path);p.add_argument('--seal-sha256');a=p.parse_args()
    with (kani.TEMP/'.working-set-load.lock').open('w') as lock:
        fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
        if a.suite=='audit':require(a.output is not None and a.seal_sha256 is not None,'audit needs original output/seal');audit(a.output,a.seal_sha256);return
        outputs=[]
        for label in CONTROLS if a.suite=='all' else ((a.suite,) if a.suite in CONTROLS else ()):outputs.append(body_control(label))
        if a.suite in ('all','native'):outputs.append(prior.native())
        for suite in SUITES if a.suite=='all' else (() if a.suite in (*CONTROLS,'native') else (a.suite,)):outputs.append(run(suite))
        if a.suite=='all':
            out=directory('cohort');path=out/'map.json';path.write_text(json.dumps({'checkout':run_receipt.checkout(ROOT),'artifacts':[{'output':str(p),'seal_sha256':s} for p,s in outputs]},indent=2)+'\n');print('WORKING_SET_LOAD_COHORT',path,kani.sha(path),flush=True)
if __name__=='__main__':
    os.environ.clear();os.environ.update(BASE_ENVIRONMENT)
    try:
        with creusot.cache_lease():
            main()
    except (RuntimeError,subprocess.CalledProcessError,BlockingIOError,ValueError,KeyError) as error:print('WorkingSet load refused:',error,file=sys.stderr);sys.exit(1)
