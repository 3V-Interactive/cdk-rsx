#!/usr/bin/env python3
"""Actual Minima validation and source-selected generation transitions."""
from pathlib import Path
import argparse, datetime, fcntl, hashlib, json, subprocess, sys, tomllib, uuid
import kani, minima_owner, native_witness, run_receipt, stable_authority
from provider_resource import complete_item
ROOT=kani.ROOT
PROOFS=ROOT/'verification/proofs/minima-generations'
MANIFEST=Path(__file__).with_suffix('.toml')
SUITES={
 'validation':('validation.rs',{'proofs::validation::actual_full_width_owner_validation_frames_tables'}),
 'owners':('owners.rs',{'proofs::owners::'+n for n in ('selected_empty_owner_allocation_and_retirement','selected_owner_reuse_and_exhaustion_preserve_neighbor')}),
 'slots':('slots.rs',{'proofs::slots::'+n for n in ('selected_block_retirement_preserves_owned_page_and_neighbor','selected_reuse_reserves_metadata_without_publishing_zeroed_bytes','selected_exhausted_slot_release_selects_fresh_prefix')}),
}
NEGATIVES={
 'owner-stale':('negative_retired_owner_remains_valid','NEGATIVE_CONTROL_MINIMA_STALE_OWNER'),
 'owner-wrap':('negative_exhausted_owner_is_reused','NEGATIVE_CONTROL_MINIMA_OWNER_WRAP'),
 'slot-stale':('negative_old_slot_generation_matches_reservation','NEGATIVE_CONTROL_MINIMA_STALE_SLOT'),
 'slot-wrap':('negative_exhausted_physical_slot_is_linked','NEGATIVE_CONTROL_MINIMA_SLOT_WRAP'),
 'neighbor':('negative_reservation_changes_neighbor','NEGATIVE_CONTROL_MINIMA_GENERATION_NEIGHBOR'),
}
for name,(function,_) in NEGATIVES.items():SUITES[name]=('negative.rs',{'proofs::'+name.replace('-','_')+'::'+function})
SCOPE=('native64; complete actual Root::validate in validation suite; source-selected Root owner/validate/release/retire bodies '
 'over exclusive Authority in other suites; initial Rc/RefCell borrow erased and domain explicitly supplied; '
 'supplied valid two-row tables and whole-page native mutable permissions; Nyxus parameter modeled by Global; '
 'Shared::claim prefix/reused metadata only, NOT clear/growth/Block publication/claim_pages or a physical-world theorem')

def register():
 for name,(_,harnesses) in SUITES.items():kani.EXPECTED_HARNESSES['minima-generations-'+name]=harnesses
 for name,(_,message) in NEGATIVES.items():kani.NEGATIVE_CONTROLS['minima-generations-'+name]=message

def inputs():
 return list(dict.fromkeys([minima_owner.PRODUCT,minima_owner.LIB,kani.PLATFORM/'memory/error.rs',
  Path(__file__),MANIFEST,Path(minima_owner.__file__),Path(stable_authority.__file__),
  ROOT/'verification/tools/provider_resource.py',ROOT/'verification/tools/platform_providers.py',
  Path(kani.__file__),Path(kani.__file__).with_suffix('.toml'),Path(run_receipt.__file__),
  *kani.kani_install.INPUTS,*kani.kani_obligations.INPUTS,*sorted((PROOFS/'kani').glob('*.rs'))]))

def context():
 source=minima_owner.PRODUCT.read_text();prefix,fragments=minima_owner.source_context(source,minima_owner.LIB.read_text())
 constant='const INLINE_PAGES: usize = 16;'
 kani.require(source.splitlines().count(constant)==1,'Minima directory constant changed')
 selected=[complete_item(source,s) for s in ('#[repr(C)]\nstruct PageDirectory','impl PageDirectory {','impl core::ops::Index<usize> for PageDirectory','pub struct Collection {','impl Drop for Collection {')]
 # Complete declaration/Drop source. Collection::new/Storage allocation is not shadowed.
 prefix+='\n'+constant+'\n'+'\n'.join(selected)+'\n';fragments+=selected
 shared=complete_item(source,'impl<M: Memory> Shared<M>')
 claim=complete_item(shared,'fn claim(&self)')
 a=claim.index('        let reused = authority.free != 0;');b=claim.index('        let mut memory = self.memory.borrow_mut();')
 planning=claim[a:b]
 a=claim.index('            authority.free = authority.slots[(physical - 1) as usize].next_free;')
 b=claim.index('            Self::clear(&mut *memory, physical);')
 update=claim[a:b]
 kani.require('Self::clear' not in update and 'memory' not in planning+update,'Reservation source boundary changed')
 prefix+='fn selected_claim_prefix(authority: &Authority) -> Result<(bool,u64,u64)> {\n'+planning+'\nOk((reused, physical, generation))\n}\n'
 prefix+='fn selected_reuse_metadata(authority: &mut Authority, physical:u64, generation:u64) {\n'+update+'\n}\n'
 # Method-local binding: retain every body statement except the initial Rc/RefCell
 # adapter; replace only the source domain expression with a supplied parameter.
 root_impl=complete_item(source,'impl Root {')
 for method,signature,mutable in (
  ('owner','fn selected_owner(authority: &mut Authority, domain:u64) -> Result<CollectionId>',True),
  ('validate','fn selected_validate(authority: &Authority, domain:u64, id:CollectionId) -> Result<()>',False),
  ('release','fn selected_release(authority: &mut Authority, page:Page)',True),
  ('retire_owner','fn selected_retire_owner(authority: &mut Authority, id:CollectionId)',True)):
  original=complete_item(root_impl,'fn '+method+'(')
  body=original[original.index('{')+1:original.rfind('}')]
  binding='        let '+('mut ' if mutable else '')+'authority = self.inner.authority.borrow'+('_mut' if mutable else '')+'();\n'
  kani.require(body.count(binding)==1,'Minima method borrow seam changed: '+method)
  body=body.replace(binding,'')
  count=1 if method in ('owner','validate') else 0
  kani.require(body.count('self.inner.domain')==count,'Minima method domain seam changed: '+method)
  body=body.replace('self.inner.domain','domain')
  kani.require('self.' not in body,'Unbound method receiver: '+method)
  prefix+='\n'+signature+' {'+body+'}\n';fragments.append(original)
 return prefix,fragments+[planning,update]

def staged(suite):
 prefix,fragments=context();file,_=SUITES[suite]
 tail='\n#[cfg(kani)] mod proofs { use super::*; include!('+json.dumps(str(PROOFS/'kani/support.rs'))+'); mod '+suite.replace('-','_')+' { include!('+json.dumps(str(PROOFS/'kani'/file))+'); }}\nfn main(){}\n'
 return {'main.rs':(prefix+tail).encode(),'error.rs':(kani.PLATFORM/'memory/error.rs').read_bytes()},fragments

def stage(output,suite):
 files,fragments=staged(suite)
 for name,data in files.items():(output/name).write_bytes(data)
 return {name:kani.sha(output/name) for name in files},fragments

def verify_stage(output,suite):
 files,_=staged(suite)
 kani.require(all(run_receipt.regular(output/name) and (output/name).read_bytes()==data for name,data in files.items()),'Minima generation exact selected source changed')

def directory(label):
 p=kani.TEMP/('minima-generations-'+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')+'-'+label+'-'+uuid.uuid4().hex[:8]);p.mkdir();return p

def validate_report(report,suite,code,manifest):
 key='minima-generations-'+suite
 summary=kani.validate_report(report,key,code,manifest=manifest)
 if suite in NEGATIVES:
  required=kani.kani_obligations.required(key,SUITES[suite][1],manifest=manifest)
  marker=kani.kani_obligations.normalized(json.dumps(NEGATIVES[suite][1]))
  designated=[item for items in required.values() for item in items if item.category=='assertion' and item.description==marker]
  failures=[check for result in report['verification_results']['results'] for check in result['checks'] if check['status']=='Failure']
  kani.require(len(designated)==1 and kani.kani_obligations.check_identity(failures[0])==designated[0],
   'Generation negative failed away from its designated source assertion')
 return summary

def run(suite):
 register();manifest_bytes=MANIFEST.read_bytes();manifest=tomllib.loads(manifest_bytes.decode());key='minima-generations-'+suite
 kani.kani_obligations.required(key,SUITES[suite][1],manifest=manifest)
 run_receipt.checkout(ROOT);paths=inputs();before=stable_authority.snapshot(paths)
 kani.require(hashlib.sha256(manifest_bytes).hexdigest()==before[str(MANIFEST.relative_to(ROOT))],'Generation parsed manifest differs from captured source')
 tools=kani.kani_install.capture(kani.TEMP)
 output=directory(suite);files,fragments=stage(output,suite)
 env=kani.environment();env['CARGO_HOME']=str(kani.TEMP/'minima-generations-kani-cargo-home');env['RUSTFLAGS']='--edition=2024 -A dead_code --check-cfg=cfg(test)'
 command=[kani.LAUNCHER/'kani',output/'main.rs','--target-dir',output/'target','-Z','unstable-options','--harness-timeout','90s','--exact','--export-json',output/'result.json']
 for name in sorted(SUITES[suite][1]):command+=['--harness',name]
 receipt=run_receipt.write(ROOT,output,{'sources':before,'staged':files,'toolIdentity':tools,'suite':key,
  'sourceFragments':[hashlib.sha256(part.encode()).hexdigest() for part in fragments],'scope':SCOPE,
  'command':list(map(str,command)),
  'environment':{name:env[name] for name in ('CARGO_HOME','RUSTFLAGS','RUSTUP_HOME','RUSTUP_TOOLCHAIN')}})
 print('Minima generations',suite,output,flush=True)
 with (output/'run.log').open('w') as log:result=subprocess.run(list(map(str,command)),cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT)
 receipt.verify();kani.require(stable_authority.snapshot(paths)==before,'Generation source changed');kani.kani_install.verify(tools,kani.TEMP);verify_stage(output,suite)
 for name in ('result.json','run.log'):kani.require(run_receipt.regular(output/name),'Missing or symlinked generation output: '+name)
 kani.validate_diagnostics((output/'run.log').read_text())
 summary=validate_report(json.loads((output/'result.json').read_text()),suite,result.returncode,manifest)
 print(json.dumps({'suite':key,'summary':summary,'output':str(output)}),flush=True)
 return output

def body_control():
 run_receipt.checkout(ROOT);paths=inputs();before=stable_authority.snapshot(paths);output=directory('body-control');files,_=stage(output,'slots')
 p=output/'main.rs';source=p.read_text();anchor='                .checked_add(1)\n                .ok_or(Error::Overflow)?'
 kani.require(source.count(anchor)==1,'Generation body anchor changed')
 p.write_text(source.replace(anchor,anchor.replace('.checked_add(1)','.checked_add(2)')));files['main.rs']=kani.sha(p)
 receipt=run_receipt.write(ROOT,output,{'sources':before,'staged':files,'control':'changed actual physical generation prefix'})
 try:verify_stage(output,'slots')
 except RuntimeError as error:
  kani.require(str(error)=='Minima generation exact selected source changed','Unrelated body rejection');receipt.verify();kani.require(stable_authority.snapshot(paths)==before,'Body source changed');print('EXPECTED_GENERATION_BODY_REJECTION',output,flush=True);return output
 raise RuntimeError('Modified generation source admitted')

def native():
 return stable_authority.native(PROOFS/'native',extra_inputs=inputs(),scope='complete actual SDK finite native owner/slot interleaving; independent generation tables; no exhausted-history/IC/whole-engine theorem')

def main():
 parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('suite',choices=('all','native','body-control',*SUITES),nargs='?',default='all');args=parser.parse_args()
 with (kani.TEMP/'.minima-generations.lock').open('w') as lock:
  fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
  if args.suite in ('all','native'):native()
  if args.suite in ('all','body-control'):body_control()
  for suite in SUITES if args.suite=='all' else (() if args.suite in ('native','body-control') else (args.suite,)):run(suite)
if __name__=='__main__':
 try:main()
 except (RuntimeError,subprocess.CalledProcessError,BlockingIOError,ValueError,KeyError) as error:print('Minima generations refused:',error,file=sys.stderr);sys.exit(1)
