#!/usr/bin/env python3
"""Actual Hylix dirty identity/position effects over bounded owning Scoped residents."""
from pathlib import Path
import argparse,datetime,fcntl,hashlib,json,os,subprocess,sys,tomllib,uuid
import kani,hylix_publication as publication,native_witness,run_receipt
ROOT=kani.ROOT
PROOFS=ROOT/'verification/proofs/hylix-coherence'
MANIFEST=Path(__file__).with_suffix('.toml')
SUITES={
 'mark':('mark.rs',{'working_set::proofs::selected_repeated_mark_preserves_unique_resident_dirty_index'}),
 'remove':('remove.rs',{'working_set::proofs::selected_detached_nonlast_remove_frames_pinned_neighbor'}),
 'finish-research':('finish.rs',{'working_set::proofs::actual_finish_writes_each_admitted_interval_once_and_clears_dirty'}),
}
NEGATIVES={
 'identity-negative':('negative_repeated_mark_loses_dirty_identity','NEGATIVE_CONTROL_HYLIX_DIRTY_IDENTITY_LOST'),
 'position-negative':('negative_nonlast_remove_keeps_old_moved_position','NEGATIVE_CONTROL_HYLIX_MOVED_POSITION_STALE'),
 'neighbor-negative':('negative_nonlast_remove_changes_pinned_neighbor','NEGATIVE_CONTROL_HYLIX_PINNED_NEIGHBOR_CHANGED'),
}
for suite,(name,_) in NEGATIVES.items():SUITES[suite]=('negative.rs',{'working_set::proofs::'+name})
SCOPE=('native64; complete unchanged actual WorkingSet module plus selected mark/remove metadata statements; '
 'initial mutable resident and moved-resident map lookups are explicit supplied embeddings; '
 'two initialized Scoped owners, actual Rc and Vec; bounded dirty identity/position/range relation includes '
 'a detached victim; actual HashMap embedding and finish are native-only/open; finish-research is unqualified; '
 'ordinary allocation models; no pool construction, cold-cache history, '
 'physical stable origin, complete load/refill, Arena/Store publication, IC rollback or Wasm refinement theorem')

def register():
 for suite,(_,names) in SUITES.items():kani.EXPECTED_HARNESSES['hylix-coherence-'+suite]=names
 for suite,(_,marker) in NEGATIVES.items():kani.NEGATIVE_CONTROLS['hylix-coherence-'+suite]=marker

def inputs():
 return list(dict.fromkeys([*publication.inputs(),Path(__file__),MANIFEST,*sorted(p for p in PROOFS.rglob('*') if p.is_file())]))

def snapshot(paths):return {str(p.relative_to(ROOT)):kani.sha(p) for p in paths}

def staged(suite):
 support='include!('+json.dumps(str(PROOFS/'support.rs'))+'); '
 if suite=='native':tail='\npub mod coherence_native { use super::*; '+support+' include!('+json.dumps(str(PROOFS/'native/client.rs'))+'); }\n'
 else:tail='\n#[cfg(kani)] mod proofs { use super::*; '+support+' include!('+json.dumps(str(PROOFS/'kani'/SUITES[suite][0]))+'); }\n'
 working=publication.WORKING.read_text()
 state=publication.complete_item(working,'impl State {')
 mark=publication.complete_item(state,'fn mark_dirty(')
 binding='        let segment = Rc::get_mut(\n            self.segments\n                .get_mut(&offset)\n                .expect("resident writable segment"),\n        )\n        .expect("exclusive writable segment");'
 kani.require(mark.count(binding)==1,'Hylix mark lookup seam changed')
 body=mark[mark.index('{')+1:mark.rfind('}')].replace(binding,'        let segment = Rc::get_mut(resident).expect("exclusive writable segment");').replace('self.','index.')
 selected="\nfn selected_mark_dirty<'a>(index:&mut DirtyIndex,resident:&'a mut Rc<Segment>,offset:u64,start:usize,end:usize)->&'a mut Segment {"+body+'}\n'
 remove=publication.complete_item(state,'fn remove_dirty(')
 binding='self.segments\n                .get(&self.dirty[position])\n                .expect("moved dirty segment")'
 kani.require(remove.count(binding)==1,'Hylix moved lookup seam changed')
 body=remove[remove.index('{')+1:remove.rfind('}')].replace(binding,'moved(index.dirty[position])').replace('self.','index.')
 selected+="fn selected_remove_dirty<'a>(index:&mut DirtyIndex,offset:u64,segment:&Segment,moved:impl FnOnce(u64)->&'a Segment) {"+body+'}\n'
 kani.require('index.segments' not in selected,'Unbound selected map operation')
 # These wrappers exist only inside the authored proof/native child, after its
 # explicit DirtyIndex declaration; complete SDK source remains unchanged.
 tail=tail.replace(' include!('+json.dumps(str(PROOFS/'kani'/SUITES[suite][0]))+');',selected+' include!('+json.dumps(str(PROOFS/'kani'/SUITES[suite][0]))+');') if suite!='native' else tail
 storage,fragments=publication.storage_source()
 fragments.update({'State::mark_dirty':hashlib.sha256(mark.encode()).hexdigest(),'State::remove_dirty':hashlib.sha256(remove.encode()).hexdigest()})
 entry='working_set::coherence_native::run();' if suite=='native' else ''
 files={'main.rs':('#![allow(dead_code,unexpected_cfgs)]\nextern crate self as cdk_rsx_platform;\n'
  'pub mod memory;pub use memory::{MemoryError as Error,MemoryResult as Result};\n'
  'mod storage;pub use storage::{Storage,Block};mod context;mod working_set;\nfn main(){'+entry+'}\n').encode(),
  'working_set.rs':publication.WORKING.read_bytes()+tail.encode(),'context.rs':publication.CONTEXT.read_bytes(),
  'storage.rs':storage.encode(),'memory.rs':publication.COMPONENTS[0].read_bytes()}
 for p in publication.COMPONENTS[1:]:files['memory/'+p.name]=p.read_bytes()
 return files,fragments

def stage(output,suite):
 files,fragments=staged(suite)
 for name,data in files.items():
  path=output/name;path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(data)
 return {name:kani.sha(output/name) for name in files},fragments

def verify_stage(output,suite):
 files,_=staged(suite)
 kani.require(all(run_receipt.regular(output/name) and (output/name).read_bytes()==data for name,data in files.items()),'Hylix coherence exact source changed')

def directory(label):
 out=kani.TEMP/('hylix-coherence-'+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')+'-'+label+'-'+uuid.uuid4().hex[:8]);out.mkdir();return out

def validate_report(report,suite,code,manifest):
 summary=kani.validate_report(report,'hylix-coherence-'+suite,code,manifest=manifest)
 if suite in NEGATIVES:
  required=kani.kani_obligations.required('hylix-coherence-'+suite,SUITES[suite][1],manifest=manifest)
  marker=kani.kani_obligations.normalized(json.dumps(NEGATIVES[suite][1]))
  designated=[item for items in required.values() for item in items if item.category=='assertion' and item.description==marker]
  failures=[c for r in report['verification_results']['results'] for c in r['checks'] if c['status']=='Failure']
  kani.require(len(designated)==1 and kani.kani_obligations.check_identity(failures[0])==designated[0],'Hylix negative failed away from designated source assertion')
 return summary

def unchanged(paths,before,receipt,suite,output,tools=None):
 receipt.verify();kani.require(snapshot(paths)==before,'Hylix coherence source changed');verify_stage(output,suite)
 if tools is not None:kani.kani_install.verify(tools,kani.TEMP)

def run(suite):
 register();run_receipt.checkout(ROOT);paths=inputs();before=snapshot(paths);manifest=tomllib.loads(MANIFEST.read_text())
 kani.kani_obligations.required('hylix-coherence-'+suite,SUITES[suite][1],manifest=manifest)
 tools=kani.kani_install.capture(kani.TEMP);out=directory(suite);files,fragments=stage(out,suite)
 env=kani.environment();env['CARGO_HOME']=str(kani.TEMP/'hylix-coherence-kani-cargo-home');env['RUSTFLAGS']='--edition=2024 -A dead_code --check-cfg=cfg(test)'
 argv=[kani.LAUNCHER/'kani',out/'main.rs','--target-dir',out/'target','-Z','unstable-options','--harness-timeout','90s','--exact','--export-json',out/'result.json']
 for name in sorted(SUITES[suite][1]):argv+=['--harness',name]
 receipt=run_receipt.write(ROOT,out,{'sources':before,'staged':files,'toolIdentity':tools,'scope':SCOPE,
  'sourceFragments':fragments,'suite':suite,'command':list(map(str,argv)),
  'environment':{name:env[name] for name in ('CARGO_HOME','RUSTFLAGS','RUSTUP_HOME','RUSTUP_TOOLCHAIN')}})
 print('Hylix coherence',suite,out,flush=True)
 with (out/'run.log').open('w') as log:result=subprocess.run(list(map(str,argv)),cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT)
 unchanged(paths,before,receipt,suite,out,tools)
 for name in ('result.json','run.log'):kani.require(run_receipt.regular(out/name),'Missing/symlinked Hylix output: '+name)
 kani.validate_diagnostics((out/'run.log').read_text())
 summary=validate_report(json.loads((out/'result.json').read_text()),suite,result.returncode,manifest)
 print(json.dumps({'suite':suite,'status':'EXPERIMENTAL_UNQUALIFIED' if suite.endswith('-research') else kani.result_status('hylix-coherence-'+suite),'summary':summary,'output':str(out)}),flush=True);return out

def body_control(selected=False):
 label='selected-body-control' if selected else 'body-control'
 run_receipt.checkout(ROOT);paths=inputs();before=snapshot(paths);out=directory(label);files,_=stage(out,'remove')
 p=out/'working_set.rs';source=p.read_text();anchor='                .set(position);'
 original=publication.WORKING.read_text()
 kani.require(source.startswith(original) and original.count(anchor)==1,'Hylix moved-position body anchor changed')
 tail=source[len(original):]
 if selected:
  method=publication.complete_item(tail,'fn selected_remove_dirty')
  kani.require(tail.count(method)==1 and method.count(anchor)==1,'Selected moved-position body anchor changed')
  changed=original+tail.replace(method,method.replace(anchor,anchor.replace('.set(position)','.set(position + 1)')))
  kani.require(changed[:len(original)]==original and changed[len(original):]!=tail,'Selected control changed the original prefix')
 else:changed=original.replace(anchor,anchor.replace('.set(position)','.set(position + 1)'))+tail
 p.write_text(changed);files['working_set.rs']=kani.sha(p)
 receipt=run_receipt.write(ROOT,out,{'sources':before,'staged':files,
  'control':'resealed changed '+('selected adapter' if selected else 'original SDK')+' moved dirty_position assignment'})
 try:verify_stage(out,'remove')
 except RuntimeError as e:
  kani.require(str(e)=='Hylix coherence exact source changed','Unrelated body rejection');receipt.verify();kani.require(snapshot(paths)==before,'Body source changed');print('EXPECTED_HYLIX_SELECTED_BODY_REJECTION' if selected else 'EXPECTED_HYLIX_BODY_REJECTION',out,flush=True);return out
 raise RuntimeError('Changed Hylix body admitted')

def native():
 run_receipt.checkout(ROOT);paths=inputs();before=snapshot(paths);compiler=native_witness.compiler_identity();out=directory('native');files,fragments=stage(out,'native')
 receipt=run_receipt.write(ROOT,out,{'sources':before,'staged':files,'compiler':compiler,'sourceFragments':fragments,
  'scope':SCOPE+'; finite native consumer, complete actual finish and mutation Err abort with earlier writes preserved'})
 env=native_witness.environment(Path(compiler['path']));artifact=out/'witness'
 command=[compiler['path'],'--edition=2024','--target',kani.PIN['target'],'-Cpanic=unwind',out/'main.rs','-o',artifact]
 with (out/'compile.log').open('w') as log:built=subprocess.run(list(map(str,command)),cwd=out,env=env,stdout=log,stderr=subprocess.STDOUT,timeout=120)
 unchanged(paths,before,receipt,'native',out);kani.require(native_witness.compiler_identity()==compiler,'Native compiler changed')
 kani.require(built.returncode==0 and run_receipt.regular(artifact) and os.access(artifact,os.X_OK),'Hylix native compile failed')
 native_witness.creusot.require_no_fatal_diagnostics((out/'compile.log').read_text(),())
 sealed={name:kani.sha(out/name) for name in ('witness','compile.log')}
 with (out/'run.stdout').open('w') as stdout,(out/'run.stderr').open('w') as stderr:ran=subprocess.run([str(artifact)],cwd=out,env=env,stdout=stdout,stderr=stderr,timeout=30)
 unchanged(paths,before,receipt,'native',out);kani.require(native_witness.compiler_identity()==compiler,'Native compiler changed')
 kani.require(all(run_receipt.regular(out/name) and kani.sha(out/name)==sha for name,sha in sealed.items()),'Native artifact changed')
 kani.require(ran.returncode==0 and (out/'run.stdout').read_text()=='HYLIX_COHERENCE_NATIVE_OK\n','Hylix native client failed')
 artifacts={**files,**sealed,**{name:kani.sha(out/name) for name in ('run.stdout','run.stderr')}}
 (out/'native.json').write_text(json.dumps({'sources':before,'compiler':compiler,'artifacts':artifacts,'scope':SCOPE+'; native only'},indent=2)+'\n')
 kani.require(all(run_receipt.regular(out/name) and kani.sha(out/name)==sha for name,sha in artifacts.items()),'Native final inventory changed')
 print('HYLIX_COHERENCE_NATIVE_PASS',out,flush=True);return out

def main():
 parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('suite',choices=('all','native','body-control','selected-body-control',*SUITES),nargs='?',default='all');args=parser.parse_args()
 with (kani.TEMP/'.hylix-coherence.lock').open('w') as lock:
  fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
  if args.suite in ('all','native'):native()
  if args.suite in ('all','body-control'):body_control()
  if args.suite in ('all','selected-body-control'):body_control(True)
  for suite in (s for s in SUITES if not s.endswith('-research')) if args.suite=='all' else (() if args.suite in ('native','body-control','selected-body-control') else (args.suite,)):run(suite)
if __name__=='__main__':
 try:main()
 except (RuntimeError,subprocess.CalledProcessError,BlockingIOError,ValueError,KeyError) as e:print('Hylix coherence refused:',e,file=sys.stderr);sys.exit(1)
