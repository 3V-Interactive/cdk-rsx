#!/usr/bin/env python3
"""Source-preserving planner transitions and grouped nullable-row deletion cuts."""
from pathlib import Path
import argparse
import fcntl
import hashlib
import json
import re
import stat
import subprocess
import sys
import tomllib
import uuid

import kani
import run_receipt
from provider_resource import complete_item
import ashroot_planner

ROOT=kani.ROOT
PROOFS=ROOT/'verification/proofs/relationship-delete'
MANIFEST=Path(__file__).with_suffix('.toml')
PLANNER=ROOT/'ashroot/src/planner.rs'
SUITES={'null-step':('transition.rs','actual_second_null_intent_preserves_frontier_union'),
 'cascade-step':('transition.rs','actual_later_cascade_filters_nulls_without_refunding_work'),
 'grouped':('grouped.rs','actual_grouped_delete_preserves_simultaneous_final_state')}
NEGATIVES={}
BASE_PATH='/run/current-system/sw/bin:/usr/bin:/bin'
SCOPES={suite:('Native64 exact plan incoming callback body with reversible explicit state binding, '
 'unchanged actual admit/charge bodies and exact final intent filter; supplied coherent frontier, '
 'visited/nullable union, logical byte charge and prior presence premises; actual std Vec/BTreeSet '
 'over two full table-key identities sharing one arbitrary u8 primary byte, at most two null intents; '
 'lawful immutable finite Graph observation; '+suite+' local transition, no complete planner/Graph '
 'enumeration bridge, arbitrary-history/graph induction, grouped commit, owning backend, IC or rollback theorem; unwind4.') for suite in SUITES}

SCOPES['grouped']=('Native64 exact Head prepare_nulls/erase/remove_null_old/apply_nulls and nullable delete suffix; concrete three-row static source specialization, actual Cons preview/clear and Unique prepare_batch/validate/removeold/new. Supplied unique sorted plan identifies one deleted row and two intents on one survivor. Complete pure resource-free nullable hooks and explicit finite backend/ordered/set/map laws (real RefCell borrowing), no actual Store/backend/stdtree/allocator refinement. Source BTreeSet deletion observations projected to unique slice and finite affected membership; validation temporary map has exact four-key law. Reversible read-only phase observations establish prepare before native gate.begin and erase then remove-old then apply-new; no arbitrary graph/history, physical owner, IC/rollback or full public deletion theorem; unwind4.')

def require(ok,message):kani.require(ok,'Relationship deletion: '+message)


def strict_file(path):
 path=Path(path)
 require(stat.S_ISREG(path.lstat().st_mode) and all(not p.is_symlink() for p in path.parents),'nonregular/symlink input '+str(path))


def sources():
 paths=[*sorted((ROOT/'ashroot/src').rglob('*.rs')),
  *[p for p in (ROOT/'verification/tools').iterdir() if p.is_file() and p.suffix in ('.py','.toml','.nix','.patch')],
  *sorted(p for p in PROOFS.rglob('*') if p.is_file()),ROOT/'cdk-rsx/ver1/rust-toolchain.toml',
  *[ROOT/'verification/proofs/page-pool/creusot'/n for n in ('Cargo.toml','Cargo.lock','why3find.json')],
  ROOT/'verification/proofs/ashroot/creusot/stdlib.rs',ROOT/'verification/proofs/ashroot/creusot/charge.attrs']
 for path in paths:strict_file(path)
 return list(dict.fromkeys(paths))


def snapshot(paths):return {str(p.relative_to(ROOT)):kani.sha(p) for p in paths}


def specialize(original,bindings):
 # Simultaneous context-specific bindings, with a position-preserving inverse.
 bindings=dict(bindings);pattern=re.compile('|'.join(re.escape(k) for k in sorted(bindings,key=len,reverse=True)))
 parts=[];edits=[];cursor=0;length=0
 for match in pattern.finditer(original):
  literal=original[cursor:match.start()];parts.append(literal);length+=len(literal)
  old=match[0];new=bindings[old];edits.append((length,length+len(new),old,new));parts.append(new);length+=len(new);cursor=match.end()
 parts.append(original[cursor:]);projected=''.join(parts);restored=projected
 for begin,end,old,new in reversed(edits):
  require(restored[begin:end]==new,'specialization segment changed');restored=restored[:begin]+old+restored[end:]
 require(restored==original,'specialization inverse changed original bytes')
 return projected


def grouped_source():
 db=(ROOT/'ashroot/src/database.rs').read_text();index=(ROOT/'ashroot/src/index.rs').read_text();schema=(ROOT/'ashroot/src/schema.rs').read_text();lib=(ROOT/'ashroot/src/lib.rs').read_text();fragments=[]
 def take(text,anchor):
  value=complete_item(text,anchor);fragments.append(value);return value
 def decl(text,anchor):
  value=ashroot_planner.declaration(text,anchor);fragments.append(value);return value
 context=ashroot_planner.context(lib)+'\n'+decl(lib,'pub struct RemoveOutcome {')+'\n'+decl(PLANNER.read_text(),'pub struct Nullify<K> {')+'\n'
 context+=take(db,'pub struct RootData {')+'\nimpl RootData{'+''.join(take(db,m) for m in ('pub(crate) fn healthy(&self)','fn begin(&mut self)','fn finish(&mut self)'))+'}\n'
 plan=take(PLANNER.read_text(),'#[derive(Debug)]\npub struct Plan<K> {')+'\n'+take(PLANNER.read_text(),'impl<K> Plan<K> {')
 context+='mod planner{use super::*;pub use super::Nullify;'+plan+'\npub(crate) fn fixture(rows:Vec<RowId<u8>>,nullifies:Vec<Nullify<u8>>,bytes:usize)->Plan<u8>{Plan{rows,nullifies,bytes}}}\n'
 context+='use core::any::TypeId;\n'+decl(index,'pub struct Target {')+'\n'+decl(index,'pub struct IndexMeta {')+'\n'
 context+='mod schema{use super::*;'+take(schema,'pub(crate) const fn has_null_target(')+'}\n'
 prepared=take(db,'pub struct PreparedChange<S: TableSpec> {')
 protocol=specialize(prepared,[('pub struct PreparedChange<S: TableSpec>','struct PreparedChange'),('S::Key','u8'),('<S::Indexes as Indexes<S>>::Delta','Delta')])+'\n'
 head=take(db,'impl<S: TableSpec> Head<S> {')
 bindings=[('std::collections::BTreeSet<RowId<S::Key>>','[RowId<u8>]'),('std::collections::BTreeSet<S::Key>','Affected'),('TableReference<S>','&Handles'),('PreparedChange<S>','PreparedChange'),('S::Backend::','Backend::'),('S::Indexes::','Indexes::'),('S::Row::','Row::'),('S::Position::INDEX','TABLE'),('S::Key','u8'),('S::validate','validate'),('fn prepare_nulls<A: Access>','fn prepare_nulls'),('access: &A',"access: &Scope<'_>")]
 protocol+='impl Head{'+''.join(specialize(take(head,marker),bindings) for marker in ('fn erase(','fn prepare_nulls<A: Access>(','fn remove_null_old(','fn apply_nulls('))+'}\n'
 deletion=take(db,'    fn delete(');start=deletion.index('let changes = if plan.nullifies().is_empty()');tail=deletion[start:deletion.rfind('}')]
 fragments.append(tail)
 tail=specialize(tail,[('std::collections::BTreeSet<_>','Vec<_>'),('Child::<D>::','Child::')])
 # Read-only phase assertions have exact literal inverses to the source tail.
 observations=[('        gate.begin();','        observe_prepared(&changes,gate,&self.handles);\n        gate.begin();'),
 ('        Child::remove_null_old(','        observe_erased(gate,&self.handles);\n        Child::remove_null_old('),
 ('        let nullified = Child::apply_nulls(','        observe_old_removed(gate,&self.handles);\n        let nullified = Child::apply_nulls(')]
 annotated=tail
 for old,new in observations:require(annotated.count(old)==1,'phase boundary changed');annotated=annotated.replace(old,new)
 erased=annotated
 for old,new in reversed(observations):erased=erased.replace(new,old)
 require(erased==tail,'phase observation inverse changed source')
 protocol+="impl Database{fn selected_delete(&self,scope:&Scope<'_>,plan:planner::Plan<u8>,gate:&mut RootData,mut context:Context<'_>,limits:Limits)->Result<RemoveOutcome>{"+annotated+'}}\n'
 change=decl(index,'pub struct Change<K> {')+take(index,'impl<K: Copy + Eq> Change<K> {')
 project=specialize(take(index,'fn project<S: TableSpec, P: Projection<S>>('),[('fn project<S: TableSpec, P: Projection<S>>','fn project<P: Projection>'),('S::Row','Row'),('P::Key','u8')])
 apply=specialize(take(index,'fn apply<K: Key, I: PrimaryKey>('),[('fn apply<K: Key, I: PrimaryKey>','fn apply'),('impl OrderedStorage<K, I>','Ordered'),('id: I','id: u8'),('Change<K>','Change<u8>')])
 generated=change+'\n'+project+'\n'+apply+'\n'
 macro=take(index,'macro_rules! ordered {');foreign=take(index,'unsafe impl<S, P, T, R> Definition<S> for Foreign<P, T, R>');definition=take(index,'pub unsafe trait Definition<S: TableSpec>:')
 common=[('Self::Storage','Ordered'),('S::Key','u8'),('S::Row','Row'),('Self::Delta','Change<u8>')]
 unique_methods=''
 for marker in ('fn prepare(','fn prepare_batch(','fn validate_batch(','fn remove_batch_old(','fn commit_batch_new(','fn commit('):
  unique_methods+=specialize(take(macro,marker),common+[('project::<S, P>','project::<Score>'),('$unique','true'),('P::Position::INDEX','Position::<2>::INDEX'),('std::collections::BTreeSet<u8>','Affected'),('std::collections::BTreeSet<S::Key>','Affected'),('std::collections::BTreeMap::new()','KeyOwners::new()')])
 for marker in ('fn preview_null<R>(','fn clear_reference('):unique_methods+=specialize(take(definition,marker),[('S::Row','Row')])
 generated+='impl Unique{'+unique_methods+'}\n'
 foreign_methods=''
 for marker in ('fn prepare(','fn remove_batch_old(','fn commit_batch_new(','fn commit(','fn preview_null<V>(','fn clear_reference('):
  foreign_methods+=specialize(take(foreign,marker),common+[('project::<S, P>','project::<Nullable<I>>'),('T::Position::INDEX','TABLE'),('R::','Action::<I>::')])
 for marker in ('fn prepare_batch(','fn validate_batch('):foreign_methods+=specialize(take(definition,marker),common+[('std::collections::BTreeSet<S::Key>','Affected')])
 generated+='impl<const I:usize> Foreign<I>{'+foreign_methods+'}\n'
 action=take(index,'impl<S: TableSpec, P: NullableProjection<S>> DeleteAction<S, P> for SetNull {')
 generated+='impl<const I:usize> Action<I>{'+''.join(specialize(take(action,m),[('S::Row','Row'),('P::','Nullable::<I>::')]) for m in ('fn preview<R>(','fn clear('))+'}\n'
 cons=take(index,'impl<S, H, T> IndexChain<S> for Cons<H, T>');nil=take(index,'impl<S: TableSpec> IndexChain<S> for Nil {')
 methods=('fn prepare(','fn prepare_batch(','fn validate_batch(','fn preview_nulls<R>(','fn clear_nulls(','fn remove_batch_old(','fn commit_batch_new(','fn commit(')
 for name,head_type,tail_type,state_type,delta_type,position in [('Indexes','Foreign::<0>','BTail','IndexState','Delta',0),('BTail','Foreign::<1>','UniqueTail','(Ordered,(Ordered,()))','(Change<u8>,(Change<u8>,()))',1),('UniqueTail','Unique','Nil','(Ordered,())','(Change<u8>,())',2)]:
  mapping=[('Self::State',state_type),('Self::Delta',delta_type),('S::Key','u8'),('S::Row','Row'),('H::Position::INDEX','Position::<'+str(position)+'>::INDEX'),('H::',head_type+'::'),('T::',tail_type+'::'),('std::collections::BTreeSet<S::Key>','Affected')]
  generated+='impl '+name+'{'+''.join(specialize(take(cons,m),mapping) for m in methods)+'}\n'
 generated+='impl Nil{'+''.join(specialize(take(nil,m),[('Self::State','()'),('Self::Delta','()'),('S::Key','u8'),('S::Row','Row'),('std::collections::BTreeSet<S::Key>','Affected')]) for m in methods)+'}\n'
 generated+='impl Indexes{const METADATA:&\'static[IndexMeta]=&[IndexMeta{position:0,target:Some(Target{type_id:TypeId::of::<Schema>(),position:TABLE,rule:DeleteRule::SetNull})},IndexMeta{position:1,target:Some(Target{type_id:TypeId::of::<Schema>(),position:TABLE,rule:DeleteRule::SetNull})},IndexMeta{position:2,target:None}];}\n'
 source='#![allow(dead_code,unexpected_cfgs,unused_imports)]\n'+context+'\ninclude!('+json.dumps(str(PROOFS/'kani/grouped_contracts.rs'))+');\n'+generated+'\n'+protocol+'\ninclude!('+json.dumps(str(PROOFS/'kani/grouped_observations.rs'))+');\n'
 return source,fragments

def selected():
 source=PLANNER.read_text();plan=complete_item(source,'pub fn plan<K: Copy + Ord>(')
 callback=complete_item(plan,'graph.incoming(row, |dependent| {')
 original=callback[callback.index('{'):]
 # Only lexical bindings move to explicit state fields. The inverse must
 # recover the complete original callback bytes, including all error paths.
 names=('rows','visited','null_rows','nullifies','affected','bytes','edges','refusal')
 tokens=kani.kani_obligations.tokens(original)
 edits=[(t.offset,t.offset+len(t.text),'state.'+t.text) for i,t in enumerate(tokens)
  if t.text in names and (i==0 or tokens[i-1].text!='.')]
 projected=original
 for begin,end,replacement in reversed(edits):projected=projected[:begin]+replacement+projected[end:]
 projected=projected.replace('<K>','<u8>')
 restored=projected.replace('<u8>','<K>')
 for name in names:restored=restored.replace('state.'+name,name)
 require(restored==original,'callback state projection changed original bytes')
 start=plan.index('let nullifies = nullifies\n');end=plan.index(';\n    Ok(Plan',start)+1
 filtering=plan[start:end]
 fragments=[callback,filtering,*[complete_item(source,'fn '+name+'(' if name=='charge' else 'fn admit<K: Copy + Ord>(') for name in ('charge','admit')]]
 context=ashroot_planner.context((ROOT/'ashroot/src/lib.rs').read_text())
 declarations='\n'.join(ashroot_planner.declaration(source,marker) for marker in ('pub struct Dependent<K> {','pub struct Nullify<K> {'))
 graph=complete_item(source,'pub trait Graph<K: Copy + Ord> {')
 state='struct StepState {rows:Vec<RowId<u8>>,visited:BTreeSet<RowId<u8>>,null_rows:BTreeSet<RowId<u8>>,nullifies:BTreeSet<Nullify<u8>>,affected:usize,bytes:usize,edges:usize,refusal:Option<Error>}'
 step='fn selected_incoming(graph:&impl Graph<u8>,dependent:Dependent<u8>,state:&mut StepState,limits:Limits)->Result<()>'+projected
 final='fn selected_filter(nullifies:BTreeSet<Nullify<u8>>,visited:&BTreeSet<RowId<u8>>)->Vec<Nullify<u8>>{'+filtering+'\nnullifies\n}'
 program='#![allow(dead_code,unexpected_cfgs)]\nuse std::collections::BTreeSet;\n'+context+declarations+'\n'+graph+'\n'+state+'\n'+step+'\n'+final+'\n'+'\n'.join(fragments[2:])
 return program,fragments


def staged(suite):
 if suite=='grouped':
  source,fragments=grouped_source()
  source+='#[cfg(kani)] mod proofs {use super::*;include!('+json.dumps(str(PROOFS/'kani/grouped.rs'))+');}\nfn main(){}\n'
  return {'main.rs':source.encode()},fragments
 source,fragments=selected()
 source+='\ninclude!('+json.dumps(str(PROOFS/'kani/support.rs'))+');\n'
 source+='#[cfg(kani)] mod proofs {use super::*;include!('+json.dumps(str(PROOFS/'kani'/SUITES[suite][0]))+');}\nfn main(){}\n'
 return {'main.rs':source.encode()},fragments


def stage(output,suite):
 files,fragments=staged(suite)
 for name,data in files.items():(output/name).write_bytes(data)
 return {n:kani.sha(output/n) for n in files},fragments


def verify_stage(output,suite):
 files,_=staged(suite)
 require({p.name for p in output.glob('*.rs')}==set(files) and all(run_receipt.regular(output/n) and (output/n).read_bytes()==data for n,data in files.items()),'exact source specialization changed')


def environment(output):
 kani.environment() # readiness only; no ambient values are passed to children
 tool=kani.KANI/'toolchain/bin'
 return {'PATH':str(tool)+':'+BASE_PATH,'LANG':'C','LC_ALL':'C','TZ':'UTC','RUSTUP_AUTO_INSTALL':'0','PYTHONDONTWRITEBYTECODE':'1',
  'RUSTUP_HOME':str(kani.TEMP/'rustup'),'RUSTUP_TOOLCHAIN':kani.PIN['rust_toolchain'],'KANI_HOME':str(kani.TEMP/kani.PIN['home_dir']),
  'RUSTC':str(tool/'rustc'),'CARGO':str(tool/'cargo'),'CARGO_HOME':str(kani.TEMP/'relationship-delete-kani-cargo-home'),
  'CARGO_TARGET_DIR':str(output/'target'),'TMPDIR':str(output/'temp'),'CARGO_NET_OFFLINE':'true','CARGO_BUILD_JOBS':'1',
  'RUSTFLAGS':'--edition=2024 -A dead_code --check-cfg=cfg(test)'}


def command(output,suite):return list(map(str,[kani.LAUNCHER/'kani',output/'main.rs','--target-dir',output/'target','-Z','unstable-options','--harness-timeout','90s','--exact','--export-json',output/'result.json','--harness','proofs::'+SUITES[suite][1]]))


def profile(suite):return {'target':kani.PIN['target'],'harness_timeout':'90s','global_unwind':4}


def register():
 for suite,(_,name) in SUITES.items():kani.EXPECTED_HARNESSES['relationship-delete-'+suite]={'proofs::'+name}
 for suite,marker in NEGATIVES.items():kani.NEGATIVE_CONTROLS['relationship-delete-'+suite]=marker


def validate(report,suite,code):
 manifest=tomllib.loads(MANIFEST.read_text());summary=kani.validate_report(report,'relationship-delete-'+suite,code,manifest=manifest)
 if suite in NEGATIVES:
  required=kani.kani_obligations.required('relationship-delete-'+suite,kani.EXPECTED_HARNESSES['relationship-delete-'+suite],manifest=manifest)
  designated=[o for items in required.values() for o in items if o.description==kani.kani_obligations.normalized(json.dumps(NEGATIVES[suite]))]
  failed=[c for r in report['verification_results']['results'] for c in r['checks'] if c['status']=='Failure']
  require(len(designated)==len(failed)==1 and kani.kani_obligations.check_identity(failed[0])==designated[0],'negative failed away from designated assertion')
 return summary


def directory(label):
 out=kani.TEMP/('relationship-delete-'+label+'-'+uuid.uuid4().hex[:8]);out.mkdir();return out


def seal(output,record):
 require(not (output/'completed.json').exists(),'completion already exists')
 files={p.name:kani.sha(p) for p in output.iterdir() if p.is_file()}
 (output/'completed.json').write_text(json.dumps({**record,'artifacts':files},indent=2)+'\n')
 return kani.sha(output/'completed.json')


def run(suite):
 register();checkout=run_receipt.checkout(ROOT);paths=sources();before=snapshot(paths)
 kani.kani_obligations.required('relationship-delete-'+suite,kani.EXPECTED_HARNESSES['relationship-delete-'+suite],manifest=tomllib.loads(MANIFEST.read_text()))
 tools=kani.kani_install.capture(kani.TEMP)
 require(run_receipt.checkout(ROOT)==checkout,'checkout changed during authentication')
 out=directory(suite);files,fragments=stage(out,suite);(out/'temp').mkdir();env=environment(out);argv=command(out,suite)
 receipt=run_receipt.write(ROOT,out,{**checkout,'sources':before,'staged':files,'tools':tools,'scope':SCOPES[suite],'suite':suite,
  'fragments':[hashlib.sha256(f.encode()).hexdigest() for f in fragments],'manifest_sha256':kani.sha(MANIFEST),
  'command':argv,'environment':env,'cwd':str(ROOT),'execution_profile':profile(suite)})
 print('Relationship deletion',suite,out,flush=True)
 with (out/'run.log').open('w') as log:child=subprocess.run(argv,cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT)
 (out/'process.json').write_text(json.dumps({'command':argv,'cwd':str(ROOT),'child_exit_code':child.returncode})+'\n')
 receipt.verify();require(snapshot(paths)==before,'source changed');verify_stage(out,suite);kani.kani_install.verify(tools,kani.TEMP)
 kani.validate_diagnostics((out/'run.log').read_text());summary=validate(json.loads((out/'result.json').read_text()),suite,child.returncode)
 digest=seal(out,{'kind':'kani','suite':suite,'status':kani.result_status('relationship-delete-'+suite),'child_exit_code':child.returncode,'summary':summary})
 print(json.dumps({'output':str(out),'seal_sha256':digest,'child_exit_code':child.returncode,'summary':summary}),flush=True)
 return out,digest


def audit(output,digest):
 output=Path(output);require(run_receipt.regular(output/'completed.json') and kani.sha(output/'completed.json')==digest,'completion seal changed')
 record=json.loads((output/'completed.json').read_text());data=json.loads((output/'inputs.json').read_text());suite=data['suite'];register()
 require(set(record['artifacts'])=={'inputs.json','main.rs','run.log','result.json','process.json'} and all(run_receipt.regular(output/n) and kani.sha(output/n)==h for n,h in record['artifacts'].items()),'artifact population changed')
 require(run_receipt.checkout(ROOT)=={k:data[k] for k in ('factory','sdk','factory_status','sdk_status')} and snapshot(sources())==data['sources'],'source/checkout changed')
 _,fragments=staged(suite)
 require(data['scope']==SCOPES[suite] and data['fragments']==[hashlib.sha256(f.encode()).hexdigest() for f in fragments] and data['manifest_sha256']==kani.sha(MANIFEST),'scope/fragment/inventory changed')
 require(data['command']==command(output,suite) and data['cwd']==str(ROOT) and data['execution_profile']==profile(suite) and data['environment']==environment(output),'canonical invocation changed')
 verify_stage(output,suite);kani.kani_install.verify(data['tools'],kani.TEMP)
 require(json.loads((output/'process.json').read_text())=={'command':data['command'],'cwd':str(ROOT),'child_exit_code':record['child_exit_code']},'actual process changed')
 kani.validate_diagnostics((output/'run.log').read_text());summary=validate(json.loads((output/'result.json').read_text()),suite,record['child_exit_code'])
 require(record['kind']=='kani' and record['suite']==suite and record['status']==kani.result_status('relationship-delete-'+suite) and record['summary']==summary,'result metadata changed')
 return summary


# Component-local deductive runner. Ordinary Why3 5s/depth6 budgets are unchanged.
import creusot
import creusot_report

KEY_BOUNDS='K: Copy + Ord + DeepModel<DeepModelTy: OrdLogic>'
CARGO_BASE=ROOT/'verification/proofs/page-pool/creusot'
B9=ROOT/'verification/proofs/ashroot/creusot'


def creusot_staged(control=None):
 source=PLANNER.read_text();plan=complete_item(source,'pub fn plan<K: Copy + Ord>(')
 arm=complete_item(plan,'DeleteRule::SetNull => {');original=arm[arm.index('{'):]
 names=('null_rows','nullifies','affected','bytes');tokens=kani.kani_obligations.tokens(original)
 edits=[(t.offset,t.offset+len(t.text),'state.'+t.text) for i,t in enumerate(tokens) if t.text in names and (i==0 or tokens[i-1].text!='.')]
 body=original
 for begin,end,value in reversed(edits):body=body[:begin]+value+body[end:]
 restored=body
 for name in names:restored=restored.replace('state.'+name,name)
 require(restored==original,'SetNull source projection changed')
 context=ashroot_planner.context((ROOT/'ashroot/src/lib.rs').read_text()).replace('pub enum Error {}','pub struct Error;')
 context=context.replace('#[derive(','#[derive(creusot_std::prelude::DeepModel)]\n#[derive(')
 context=context.replace('#[derive(creusot_std::prelude::DeepModel)]\n#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]\npub struct RowId<K>','#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]\npub struct RowId<K>')
 context=context.replace('#[derive(creusot_std::prelude::DeepModel)]\n#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]\npub enum DeleteRule','#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]\npub enum DeleteRule')
 context=context.replace('pub struct RowId<K>','pub struct RowId<K: DeepModel<DeepModelTy: OrdLogic>>')
 declarations='\n'.join(ashroot_planner.declaration(source,m).replace('<K>','<K: DeepModel<DeepModelTy: OrdLogic>>',1) for m in ('pub struct Nullify<K> {','pub struct Dependent<K> {'))
 charge=complete_item(source,'fn charge(')
 signature='fn null_step<'+KEY_BOUNDS+'>(dependent:Dependent<K>,state:&mut NullState<K>,visited:&BTreeSet<RowId<K>>,limits:Limits)->Result<()>'
 target=signature+body
 attrs=(PROOFS/'creusot/null_step.attrs').read_text()
 checked=attrs+target.replace('fn null_step<','fn null_step_checked<',1).replace('charge(','charge_checked(')
 if control=='erasure':checked=checked.replace('state.nullifies.insert(edit);','state.nullifies.insert(edit); state.affected += 1;')
 if control=='semantic':checked=checked.replace('fn null_step_checked<','#[ensures(result == Ok(()) ==> (^state).bytes == (*state).bytes)]\nfn null_step_checked<',1)
 proof='use super::*;use creusot_std::prelude::*;\n#[path="stdlib.rs"] mod stdlib;\n'+(PROOFS/'creusot/spec.rs').read_text()+'\n'+(B9/'charge.attrs').read_text()+charge.replace('fn charge(','fn charge_checked(',1)+'\n'+checked+'\n'+(PROOFS/'creusot/client.rs').read_text()
 require(not re.search(r'\b(?:assume|conjure|external_body)\b',proof),'unchecked proof assumption')
 main='#![allow(dead_code,unused_imports)]\n#![recursion_limit="256"]\n#![feature(allocator_api)]\nuse creusot_std::prelude::{trusted,DeepModel,OrdLogic,Int,logic,pearlite};\nuse std::collections::BTreeSet;\n'+context+'\n'+declarations+'\n'+(PROOFS/'creusot/models.rs').read_text()+'\n#[trusted]\n'+charge+'\n#[trusted]\n'+target+'\nmod proof;\n'
 files={'src/lib.rs':main.encode(),'src/proof.rs':proof.encode(),'src/stdlib.rs':(B9/'stdlib.rs').read_bytes()}
 for name in ('Cargo.toml','Cargo.lock','why3find.json'):files[name]=(CARGO_BASE/name).read_bytes()
 return files,[arm,charge]


def creusot_environment(output):
 return {'PATH':str(creusot.TOOL/'bin')+':'+BASE_PATH,'LANG':'C','LC_ALL':'C','TZ':'UTC','RUSTUP_AUTO_INSTALL':'0','PYTHONDONTWRITEBYTECODE':'1',
  'RUSTUP_HOME':str(kani.TEMP/'rustup'),'CARGO_HOME':str(creusot.INSTALL/'cargo-home'),'CARGO_TARGET_DIR':str(output/'target'),
  'TMPDIR':str(output/'temp'),'XDG_CACHE_HOME':str(output/'cache'),'XDG_CONFIG_HOME':str(creusot.INSTALL/'config'),
  'CARGO_NET_OFFLINE':'true','CARGO_BUILD_JOBS':'1'}


def creusot_configuration(output):
 paths=[p/rel for p in (output,*output.parents) for rel in ('.cargo/config','.cargo/config.toml')]
 paths += [creusot.INSTALL/'cargo-home'/n for n in ('config','config.toml')]
 result={}
 for path in paths:
  require(all(not p.is_symlink() for p in path.parents),'symlink Cargo configuration parent')
  require(not path.exists() and not path.is_symlink(),'unlisted effective Cargo configuration '+str(path));result[str(path)]=None
 config=creusot.INSTALL/'config/creusot/why3.conf';strict_file(config);result[str(config)]=kani.sha(config)
 require(json.loads((output/'why3find.json').read_text())==json.loads((CARGO_BASE/'why3find.json').read_text()),'Why3 5s/depth6 profile changed')
 creusot.effective_why3_configuration()
 return result


def creusot_physical(output,control=None):
 expected=creusot_staged(control)[0];actual=set()
 require(output.is_dir() and all(not p.is_symlink() for p in (output,*output.parents)),'symlink proof project')
 for path in output.iterdir():
  require(not path.is_symlink(),'symlink proof project member')
  if path.name=='.why3find':
   require(path.is_dir() and {p.name for p in path.iterdir()}=={'version'},'unexpected Why3find cache population')
   strict_file(path/'version');require(kani.sha(path/'version')=='580526beb5e81e6ab04dfe926e79d13ababb97d8fa9e5eea680a1cfdfc01bb7b','unexpected Why3find cache version');continue
  if path.name in ('target','temp','cache','verif','goal-inventory'):continue
  if path.is_dir():
   require(path.name=='src','unlisted Cargo-discoverable source directory')
   for p in path.rglob('*'):
    require(not p.is_symlink(),'symlink proof source')
    if p.is_file():strict_file(p);actual.add(str(p.relative_to(output)))
  elif path.name in expected:strict_file(path);actual.add(path.name)
  else:require(not path.name.endswith(('.rs','.toml','.lock')) and path.name!='rust-toolchain','unlisted Cargo-discoverable source')
 require(actual==set(expected) and all((output/n).read_bytes()==data for n,data in expected.items()),'physical proof authored inputs changed')
 return {n:kani.sha(output/n) for n in sorted(expected)}


def creusot_dependencies(graph,output):
 result={}
 registry=(creusot.INSTALL/'cargo-home/registry/src').resolve();tool_share=(creusot.TOOL/'share').resolve()
 for package in graph['packages']:
  manifest=Path(package['manifest_path']);directory=manifest.parent.resolve()
  if directory==output.resolve():continue
  require(directory.is_relative_to(registry) or str(directory).startswith('/nix/store/'),'proof dependency leaves pinned source roots')
  # Immutable Nix tool source links are recorded as tool imports. Private
  # authored/registry inputs must instead be regular through every parent.
  if directory.is_relative_to(registry):strict_file(manifest)
  for path in sorted(directory.rglob('*')):
   if directory.is_relative_to(registry):require(not path.is_symlink(),'symlink private proof dependency')
   if path.is_file():
    resolved=path.resolve();require(resolved.is_file(),'missing tool source');result[str(path)]={'resolved':str(resolved),'sha256':kani.sha(resolved)}
 return result


def creusot_run(only_translate=False,control=None):
 checkout=run_receipt.checkout(ROOT);before=snapshot(sources());creusot.validate_source();tools=creusot.validate_binaries()
 require(run_receipt.checkout(ROOT)==checkout,'checkout changed during proof authentication')
 out=directory('nullable-'+('translate' if only_translate else control or 'positive'));files,fragments=creusot_staged(control)
 for name,data in files.items():p=out/name;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(data)
 for name in ('temp','cache'):(out/name).mkdir()
 env=creusot_environment(out);staged_inputs=creusot_physical(out,control);configuration=creusot_configuration(out)
 metadata=[str(creusot.TOOL/'bin/cargo'),'metadata','--locked','--offline','--format-version=1']
 translation=[str(creusot.TOOL/'bin/cargo-creusot'),'creusot','--erasure-check=error','proof','--only=coma','--','--locked','--offline']
 proving=[str(creusot.TOOL/'bin/cargo-creusot'),'creusot','--only=prove','-j','4','proof','--','--locked','--offline']
 def unchanged():
  require(run_receipt.checkout(ROOT)==checkout and snapshot(sources())==before,'proof producer source changed')
  require(creusot_physical(out,control)==staged_inputs and creusot_configuration(out)==configuration,'proof physical/configuration inputs changed')
  creusot.validate_source();require(creusot.validate_binaries()==tools,'proof tools changed')
 print('Relationship nullable deductive',out,flush=True)
 unchanged()
 with (out/'metadata.stdout').open('w') as stdout,(out/'metadata.stderr').open('w') as stderr:child=subprocess.run(metadata,cwd=out,env=env,stdout=stdout,stderr=stderr,timeout=90)
 (out/'metadata.process.json').write_text(json.dumps({'command':metadata,'cwd':str(out),'environment':env,'timeout_seconds':90,'child_exit_code':child.returncode})+'\n')
 unchanged();require(child.returncode==0,'proof offline metadata failed')
 graph=json.loads((out/'metadata.stdout').read_text());dependencies=creusot_dependencies(graph,out)
 receipt=run_receipt.write(ROOT,out,{**checkout,'sources':before,'staged':staged_inputs,'tools':tools,'scope':'Actual SetNull branch partial-correctness under explicit std/order/deep-model laws; no whole graph, std internals or grouped commit theorem.',
  'control':control,'only_translate':only_translate,'fragments':[hashlib.sha256(f.encode()).hexdigest() for f in fragments],
  'environment':env,'configuration':configuration,'dependencies':dependencies,'commands':{'metadata':metadata,'translation':translation,'proving':proving},'cwd':str(out),
  'execution_profile':{'target':creusot.PIN['target'],'why3_time_seconds':5,'why3_depth':6,'translation_timeout_seconds':300}})
 unchanged()
 with (out/'translation.log').open('w') as log:child=subprocess.run(translation,cwd=out,env=env,stdout=log,stderr=subprocess.STDOUT,timeout=300)
 (out/'translation.process.json').write_text(json.dumps({'command':translation,'cwd':str(out),'environment':env,'timeout_seconds':300,'child_exit_code':child.returncode})+'\n')
 receipt.verify();unchanged();require(creusot_dependencies(graph,out)==dependencies,'proof dependency source changed')
 print('TRANSLATION_EXIT',child.returncode,out,flush=True)
 if only_translate:return out,None
 require(child.returncode==0,'deductive translation failed')
 creusot.require_no_fatal_diagnostics((out/'translation.log').read_text(),[])
 translation_root=out/'verif/page_pool_creusot_rlib';root=translation_root/'proof'
 expected={'charge_checked/proof.json':'vc_charge_checked','null_step_checked/proof.json':'vc_null_step_checked_K','construct_two_fields/proof.json':'vc_construct_two_fields'}
 originals=tomllib.loads((PROOFS/'creusot/original_goals.toml').read_text())['original_source_goals']
 for path in root.rglob('*.coma'):
  helpers=re.findall(r'^let\s+([A-Za-z_][A-Za-z0-9_\x27]*)',path.read_text(),re.M)
  require(not any(re.match(r'(?:clone|eq|cmp|partial_cmp|fmt)_(?:RowId|Nullify|Dependent|DeleteRule|Error|Limits)',name) for name in helpers),'unchecked derived helper imported')
 inventory=creusot_report.goal_inventory(root,expected,creusot.TOOL/'bin/why3',load_paths=[creusot.TOOL/'share/why3find/packages/creusot'],config=creusot.TOOL/'creusot_why3.conf',cwd=out,env=env,output_dir=out/'goal-inventory',translation_root=translation_root,original_source_goals=originals)
 (out/'goal-inventory.json').write_text(json.dumps({'checked':{k:sorted(v) for k,v in inventory.goals.items()},'unproved_originals':originals,'inputs':inventory.hashes},indent=2)+'\n')
 unchanged();receipt.verify()
 with (out/'prove.log').open('w') as log:child=subprocess.run(proving,cwd=out,env=env,stdout=log,stderr=subprocess.STDOUT,timeout=300)
 (out/'prove.process.json').write_text(json.dumps({'command':proving,'cwd':str(out),'environment':env,'timeout_seconds':300,'child_exit_code':child.returncode})+'\n')
 receipt.verify();unchanged();inventory.verify()
 print('PROVER_EXIT',child.returncode,out,flush=True)
 if child.returncode!=0:
  print((out/'prove.log').read_text()[-12000:],flush=True);return out,None
 summary=creusot_report.validate_directory(root,inventory,expected)
 print('DEDUCTIVE_PILOT_PASS',summary,out,flush=True)
 return out,None

def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('suite',choices=('all','audit','nullable-translate','nullable',*SUITES),nargs='?',default='all');p.add_argument('--output',type=Path);p.add_argument('--seal-sha256');a=p.parse_args()
 with (kani.TEMP/'.relationship-delete.lock').open('w') as lease:
  fcntl.flock(lease,fcntl.LOCK_EX|fcntl.LOCK_NB)
  if a.suite in ('nullable','nullable-translate'):creusot_run(a.suite=='nullable-translate');return
  if a.suite=='audit':require(a.output is not None and a.seal_sha256 is not None,'audit requires output+seal');print(audit(a.output,a.seal_sha256));return
  results=[run(s) for s in SUITES] if a.suite=='all' else [run(a.suite)]
  print(json.dumps([{'output':str(o),'seal_sha256':h} for o,h in results],indent=2))

if __name__=='__main__':
 try:main()
 except (RuntimeError,ValueError,KeyError,subprocess.SubprocessError,BlockingIOError) as error:print('Relationship deletion refused:',error,file=sys.stderr);sys.exit(1)
