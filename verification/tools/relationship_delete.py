#!/usr/bin/env python3
"""Source-preserving planner transitions and grouped nullable-row deletion cuts."""
import native_sdk
from pathlib import Path
import argparse
import fcntl
import hashlib
import math
import json
import re
import stat
import subprocess
import sys
import tomllib
import uuid

import kani
import run_receipt
from rust_source import complete_item
import ashroot_planner

ROOT=kani.ROOT
PROOFS=ROOT/'verification/proofs/relationship-delete'
MANIFEST=Path(__file__).with_suffix('.toml')
PLANNER=ROOT/'cdk-rsx/ver1/crates/cdk-rsx-ashroot/src/planner.rs'
SUITES={'null-step-research':('transition.rs','actual_second_null_intent_preserves_frontier_union'),
 'grouped':('grouped.rs','actual_grouped_delete_preserves_simultaneous_final_state'),
 'grouped-negative':('grouped_negative.rs','negative_intent_count_equals_nullified_rows'),
 'grouped-unaffected':('grouped_refusal.rs','actual_unaffected_unique_refuses_before_group_commit'),
 'grouped-collision':('grouped_refusal.rs','actual_cross_candidate_unique_refuses_before_group_commit')}
NEGATIVES={'grouped-negative':'NEGATIVE_GROUPED_INTENTS_COUNT_AS_NULLIFIED_ROWS'}
BASE_PATH='/run/current-system/sw/bin:/usr/bin:/bin'
SCOPES={suite:('Native64 exact plan incoming callback body with reversible explicit state binding, '
 'unchanged actual admit/charge bodies and exact final intent filter; supplied coherent frontier, '
 'visited/nullable union, logical byte charge and prior presence premises; actual std Vec/BTreeSet '
 'over two full table-key identities sharing one arbitrary u8 primary byte, at most two null intents; '
 'lawful immutable finite Graph observation; '+suite+' local transition, unused foreign Store error payload is an inert context, no error ABI/layout claim; no complete planner/Graph '
 'enumeration bridge, arbitrary-history/graph induction, grouped commit, owning backend, IC or rollback theorem; unwind4.') for suite in SUITES}

GROUPED_SCOPE=('Native64 exact Head prepare_nulls/erase/remove_null_old/apply_nulls and nullable delete suffix; concrete three-row static source specialization, actual Cons preview/clear and Unique prepare_batch/validate/removeold/new. Pure resource-free nullable hooks and explicit finite backend/ordered/set/map laws with actual RefCell borrowing; no actual Store/backend/stdtree/allocator refinement. Source BTreeSet deletion observations project to a supplied unique sorted sequence and finite affected membership; validation temporary map has an exact four-key law. Existing native RootData gate is supplied healthy; reversible read-only phase-call insertion byte-erases to the selected suffix. Actual gate acquisition/planning prefix, arbitrary graph/history, physical owner, IC rollback and postcommit failure remain open; unwind4.')
SCOPES['grouped']=GROUPED_SCOPE+' Successful supplied plan deletes one row and groups two sorted intents on one survivor; phase observations establish complete simultaneous preview and preparation before gate.begin, then erase, all remove-old and apply-new. Exact final primary/index state and complete neighbor are preserved.'
SCOPES['grouped-negative']=SCOPES['grouped']+' Deliberate final false claim counts two intents as two nullified rows; exactly that assertion fails.'
SCOPES['grouped-unaffected']=GROUPED_SCOPE+' Preflight-refusal fixture deletes one row and groups two intents on one survivor whose final unique key belongs to the unaffected third row; actual prepare_batch refuses before primary/index/gate mutation. Successful phase observers/commit paths are not reached or claimed; private planning budget need not be unchanged.'
SCOPES['grouped-collision']=GROUPED_SCOPE+' Preflight-refusal fixture deletes one row and edits two distinct survivors, one sorted intent each; individual preparation accepts a free unique key but actual global validate_batch refuses their duplicate proposed key before primary/index/gate mutation. Successful phase observers/commit paths are not reached or claimed; private planning budget need not be unchanged.'


def require(ok,message):kani.require(ok,'Relationship deletion: '+message)


def actual_process(row,expected):
 return (type(row) is dict and set(row)==set(expected)
  and type(row.get('child_exit_code')) is int
  and ('timeout_seconds' not in row or type(row['timeout_seconds']) is int)
  and ('capped' not in row or type(row['capped']) is bool)
  and row==expected)


def strict_file(path):
 path=Path(path)
 require(stat.S_ISREG(path.lstat().st_mode) and all(not p.is_symlink() for p in path.parents),'nonregular/symlink input '+str(path))


def sources():
 paths=[*sorted((ROOT/'cdk-rsx/ver1/crates/cdk-rsx-ashroot/src').rglob('*.rs')),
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
 db=(ROOT/'cdk-rsx/ver1/crates/cdk-rsx-ashroot/src/database.rs').read_text();index=(ROOT/'cdk-rsx/ver1/crates/cdk-rsx-ashroot/src/index.rs').read_text();schema=(ROOT/'cdk-rsx/ver1/crates/cdk-rsx-ashroot/src/schema.rs').read_text();lib=(ROOT/'cdk-rsx/ver1/crates/cdk-rsx-ashroot/src/lib.rs').read_text();fragments=[]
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
 context=ashroot_planner.context((ROOT/'cdk-rsx/ver1/crates/cdk-rsx-ashroot/src/lib.rs').read_text())
 declarations='\n'.join(ashroot_planner.declaration(source,marker) for marker in ('pub struct Dependent<K> {','pub struct Nullify<K> {'))
 graph=complete_item(source,'pub trait Graph<K: Copy + Ord> {')
 state='struct StepState {rows:Vec<RowId<u8>>,visited:BTreeSet<RowId<u8>>,null_rows:BTreeSet<RowId<u8>>,nullifies:BTreeSet<Nullify<u8>>,affected:usize,bytes:usize,edges:usize,refusal:Option<Error>}'
 step='fn selected_incoming(graph:&impl Graph<u8>,dependent:Dependent<u8>,state:&mut StepState,limits:Limits)->Result<()>'+projected
 final='fn selected_filter(nullifies:BTreeSet<Nullify<u8>>,visited:&BTreeSet<RowId<u8>>)->Vec<Nullify<u8>>{'+filtering+'\nnullifies\n}'
 program='#![allow(dead_code,unexpected_cfgs)]\nuse std::collections::BTreeSet;\n'+context+declarations+'\n'+graph+'\n'+state+'\n'+step+'\n'+final+'\n'+'\n'.join(fragments[2:])
 return program,fragments


def staged(suite):
 if suite.startswith('grouped'):
  source,fragments=grouped_source()
  source+='#[cfg(kani)] mod proofs {use super::*;include!('+json.dumps(str(PROOFS/'kani'/SUITES[suite][0]))+');}\nfn main(){}\n'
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
 require(output.is_dir() and all(not p.is_symlink() for p in (output,*output.parents)),'symlink raw proof stage')
 files,_=staged(suite)
 for n in files:strict_file(output/n)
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
 require(type(code) is int,'actual Kani exit must be an integer')
 require(all(type(report['verification_results']['summary'][k]) is int for k in ('executed','total_harnesses','successful','failed')),'Kani summary counters must be integers')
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
 record=json.loads((output/'completed.json').read_text());data=json.loads((output/'inputs.json').read_text())
 if record['kind']=='native':
  require(all(run_receipt.regular(output/n) and kani.sha(output/n)==h for n,h in record['artifacts'].items()),'sealed native artifact changed');return audit_native(output,record,data)
 if record['kind']=='creusot':return audit_creusot(output,record,data)
 if record['kind']=='source':
  require(record['status']=='EXPECTED_SOURCE_REJECTION' and record['mode']==data['mode'] and record['mode'] in ('group-body','phase-erasure'),'source control metadata changed')
  require(run_receipt.checkout(ROOT)=={k:data[k] for k in ('factory','sdk','factory_status','sdk_status')} and snapshot(sources())==data['sources'],'source control identity changed')
  canonical,_=staged('grouped');expected=source_mutation(canonical,record['mode'])
  require(set(record['artifacts'])=={'main.rs','inputs.json'} and all(run_receipt.regular(output/n) and kani.sha(output/n)==h for n,h in record['artifacts'].items()),'source control artifact population changed')
  require(data['scope']=='Canonical grouped source admission; no compiler-erasure theorem.' and all((output/n).read_bytes()==v for n,v in expected.items()) and data['staged']=={n:kani.sha(output/n) for n in expected},'source control mutation changed')
  try:verify_stage(output,'grouped')
  except RuntimeError as e:require(str(e)=='Relationship deletion: exact source specialization changed','wrong source rejection');return {'status':record['status']}
  raise RuntimeError('changed source control admitted')
 suite=data['suite'];register()
 require(set(record['artifacts'])=={'inputs.json','main.rs','run.log','result.json','process.json'} and all(run_receipt.regular(output/n) and kani.sha(output/n)==h for n,h in record['artifacts'].items()),'artifact population changed')
 require(run_receipt.checkout(ROOT)=={k:data[k] for k in ('factory','sdk','factory_status','sdk_status')} and snapshot(sources())==data['sources'],'source/checkout changed')
 _,fragments=staged(suite)
 require(data['scope']==SCOPES[suite] and data['fragments']==[hashlib.sha256(f.encode()).hexdigest() for f in fragments] and data['manifest_sha256']==kani.sha(MANIFEST),'scope/fragment/inventory changed')
 require(data['command']==command(output,suite) and data['cwd']==str(ROOT) and data['execution_profile']==profile(suite) and data['environment']==environment(output),'canonical invocation changed')
 verify_stage(output,suite);kani.kani_install.verify(data['tools'],kani.TEMP)
 require(type(record['child_exit_code']) is int and actual_process(json.loads((output/'process.json').read_text()),{'command':data['command'],'cwd':str(ROOT),'child_exit_code':record['child_exit_code']}),'actual process changed')
 kani.validate_diagnostics((output/'run.log').read_text());summary=validate(json.loads((output/'result.json').read_text()),suite,record['child_exit_code'])
 require(record['kind']=='kani' and record['suite']==suite and record['status']==kani.result_status('relationship-delete-'+suite) and record['summary']==summary,'result metadata changed')
 return summary


# Component-local deductive runner. Ordinary Why3 5s/depth6 budgets are unchanged.
import creusot
import creusot_report

KEY_BOUNDS='K: Copy + Ord + DeepModel<DeepModelTy: OrdLogic>'
CARGO_BASE=ROOT/'verification/proofs/page-pool/creusot'
B9=ROOT/'verification/proofs/ashroot/creusot'


def audit_checked_source(proof):
 ordinary=re.sub(r'//[^\n]*','',proof)
 ordinary=re.sub(r'#\[erasure\(super::(?:null_step|charge)\)\]','',ordinary)
 require(not re.search(r'\b(?:trusted|assume|conjure|external_body|null_step|charge)\b',ordinary),'unchecked target/assumption in checked proof')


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
 context=ashroot_planner.context((ROOT/'cdk-rsx/ver1/crates/cdk-rsx-ashroot/src/lib.rs').read_text()).replace('pub enum Error {}','pub struct Error;')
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
 if control=='semantic':checked=checked.replace('fn null_step_checked<','#[ensures(result == Ok(()) && stdlib::contents((*state).null_rows).contains(dependent.row.deep_model()) && !stdlib::contents((*state).nullifies).contains(intent(dependent)) ==> (^state).bytes == (*state).bytes)]\nfn null_step_checked<',1)
 client=(PROOFS/'creusot/client.rs').read_text()
 if control=='client-negative':client=client.replace('pub fn construct_two_fields(', '#[ensures(result.0.affected == 1usize)]\npub fn construct_two_fields(',1)
 proof='use super::*;use creusot_std::prelude::*;\n#[path="stdlib.rs"] mod stdlib;\n'+(PROOFS/'creusot/spec.rs').read_text()+'\n'+(B9/'charge.attrs').read_text()+charge.replace('fn charge(','fn charge_checked(',1)+'\n'+checked+'\n'+client
 audit_checked_source(proof)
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


def creusot_cache_population(output):
 cache=output/'.why3find'
 if not cache.exists():return {}
 require(cache.is_dir() and all(not p.is_symlink() for p in (cache,*cache.parents)),'symlink generated proof cache')
 result={};provers={'alt-ergo@','z3@','cvc5@','cvc4@'}
 def object_pairs(pairs):
  require(len({k for k,v in pairs})==len(pairs),'duplicate cache field');return dict(pairs)
 def invalid_constant(value):raise RuntimeError('Relationship deletion: nonfinite cache constant')
 for path in sorted(cache.rglob('*')):
  require(not path.is_symlink(),'symlink generated cache member');parts=path.relative_to(cache).parts
  if path.is_dir():
   require((len(parts)==1 and parts[0] in provers) or (len(parts)==2 and parts[0] in provers and re.fullmatch('[0-9a-f]{2}',parts[1])),'unexpected generated cache directory')
   continue
  strict_file(path)
  if parts==('version',):require(kani.sha(path)=='580526beb5e81e6ab04dfe926e79d13ababb97d8fa9e5eea680a1cfdfc01bb7b','unexpected Why3find cache version')
  else:
   require(len(parts)==3 and parts[0] in provers and re.fullmatch('[0-9a-f]{2}',parts[1]) and re.fullmatch('[0-9a-f]{32}',parts[2]) and parts[2].startswith(parts[1]),'unexpected generated cache path')
   row=json.loads(path.read_text(),object_pairs_hook=object_pairs,parse_constant=invalid_constant)
   require(type(row) is dict and set(row)=={'status','time'} and row['status'] in {'Valid','Timeout','Unknown','Invalid','Failure'} and type(row['time']) in (int,float) and math.isfinite(row['time']) and row['time']>=0,'unexpected generated cache result schema')
  result[str(path.relative_to(output))]=kani.sha(path)
 require('.why3find/version' in result,'missing cache format identity')
 for path in cache.rglob('*'):
  if path.is_dir():require(any((cache/name).is_relative_to(path) for name in [str(Path(k).relative_to('.why3find')) for k in result]),'empty unlisted cache directory')
 return result


def creusot_physical(output,control=None):
 expected=creusot_staged(control)[0];actual=set()
 require(output.is_dir() and all(not p.is_symlink() for p in (output,*output.parents)),'symlink proof project')
 for path in output.iterdir():
  require(not path.is_symlink(),'symlink proof project member')
  if path.name=='.why3find':creusot_cache_population(output);continue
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
 require(not (out/'.why3find').exists(),'proof cache must be absent before first stage')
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
 unchanged();require(type(child.returncode) is int and child.returncode==0,'proof offline metadata failed')
 graph=json.loads((out/'metadata.stdout').read_text());dependencies=creusot_dependencies(graph,out)
 receipt=run_receipt.write(ROOT,out,{**checkout,'sources':before,'staged':staged_inputs,'tools':tools,'scope':creusot_scope(control),
  'control':control,'only_translate':only_translate,'fragments':[hashlib.sha256(f.encode()).hexdigest() for f in fragments],
  'environment':env,'configuration':configuration,'dependencies':dependencies,'commands':{'metadata':metadata,'translation':translation,'proving':proving},'cwd':str(out),
  'execution_profile':{'target':creusot.PIN['target'],'why3_time_seconds':5,'why3_depth':6,'translation_timeout_seconds':300,'prove_timeout_seconds':300,'why3find_cache_version_sha256':'580526beb5e81e6ab04dfe926e79d13ababb97d8fa9e5eea680a1cfdfc01bb7b'}})
 unchanged()
 with (out/'translation.log').open('w') as log:child=subprocess.run(translation,cwd=out,env=env,stdout=log,stderr=subprocess.STDOUT,timeout=300)
 (out/'translation.process.json').write_text(json.dumps({'command':translation,'cwd':str(out),'environment':env,'timeout_seconds':300,'child_exit_code':child.returncode})+'\n')
 receipt.verify();unchanged();require(creusot_dependencies(graph,out)==dependencies,'proof dependency source changed')
 print('TRANSLATION_EXIT',child.returncode,out,flush=True)
 if only_translate:require(type(child.returncode) is int and child.returncode==0,'diagnostic translation failed');return out,None
 if control=='erasure':
  creusot.require_erasure_rejection((out/'translation.log').read_text(),child.returncode,'proof::null_step_checked')
  digest=creusot_seal(out,{'kind':'creusot','status':'EXPECTED_ERASURE_REJECTION'});return out,digest
 require(type(child.returncode) is int and child.returncode==0,'deductive translation failed')
 creusot.require_no_fatal_diagnostics((out/'translation.log').read_text(),[])
 translation_root=out/'verif/page_pool_creusot_rlib';root=translation_root/'proof'
 expected={'charge_checked/proof.json':'vc_charge_checked','null_step_checked/proof.json':'vc_null_step_checked_K','construct_two_fields/proof.json':'vc_construct_two_fields','concrete_u8_model_injection/proof.json':'vc_concrete_u8_model_injection'}
 originals=tomllib.loads((PROOFS/'creusot/original_goals.toml').read_text())['original_source_goals']
 for path in root.rglob('*.coma'):
  helpers=re.findall(r'^let\s+([A-Za-z_][A-Za-z0-9_\x27]*)',path.read_text(),re.M)
  require(not any(re.match(r'(?:clone|eq|cmp|partial_cmp|fmt)_(?:RowId|Nullify|Dependent|DeleteRule|Error|Limits)',name) for name in helpers),'unchecked derived helper imported')
 inventory=creusot_report.goal_inventory(root,expected,creusot.TOOL/'bin/why3',load_paths=[creusot.TOOL/'share/why3find/packages/creusot'],config=creusot.TOOL/'creusot_why3.conf',cwd=out,env=env,output_dir=out/'goal-inventory',translation_root=translation_root,original_source_goals=originals)
 (out/'goal-inventory.json').write_text(json.dumps({'checked':{k:sorted(v) for k,v in inventory.goals.items()},'unproved_originals':originals,'inputs':inventory.hashes},indent=2)+'\n')
 unchanged();receipt.verify();require(not (out/'.why3find').exists(),'proof cache must be absent before proof search')
 with (out/'prove.log').open('w') as log:child=subprocess.run(proving,cwd=out,env=env,stdout=log,stderr=subprocess.STDOUT,timeout=300)
 (out/'prove.process.json').write_text(json.dumps({'command':proving,'cwd':str(out),'environment':env,'timeout_seconds':300,'child_exit_code':child.returncode})+'\n')
 receipt.verify();unchanged();inventory.verify()
 print('PROVER_EXIT',child.returncode,out,flush=True)
 if control in ('semantic','client-negative'):
  designated='construct_two_fields/proof.json' if control=='client-negative' else 'null_step_checked/proof.json'
  creusot.require_logical_rejection((out/'prove.log').read_text(),child.returncode,expected[designated]);summary=creusot_report.validate_negative_directory(root,inventory,expected,designated);status='EXPECTED_SEMANTIC_REJECTION'
 else:
  require(type(child.returncode) is int and child.returncode==0,'deductive prover failed');creusot.require_no_fatal_diagnostics((out/'prove.log').read_text(),[]);summary=creusot_report.validate_directory(root,inventory,expected);status='PASS'
 digest=creusot_seal(out,{'kind':'creusot','status':status,'summary':summary,'generated_cache':creusot_cache_population(out)})
 print('DEDUCTIVE_PASS',summary,out,digest,flush=True)
 return out,digest

import native_witness
import os
NATIVE_TESTS=('actual_database_group_clears_both_fields_and_reuses_deleted_unique_key','actual_unaffected_unique_owner_refuses_before_primary_or_index_mutation','actual_two_new_null_candidates_collide_only_in_global_batch_validation','actual_planner_later_cascade_removes_intents_but_retains_logical_work','actual_planner_restrict_refuses_even_an_already_visited_identity')
NATIVE_SCOPE=('Actual complete public Ashroot Nyxus Database remove_with_effects plus actual planner/native Store/SDK; five finite tests for simultaneous two-field clear/deleted unique reuse, unaffected-owner refusal, cross-candidate duplicate refusal, later Cascade filtering with logical charge, and immediate visited Restrict. Pure resource-free Copy rows; no arbitrary graph/history/IC rollback or formal physical-backend refinement theorem.')


def native_sources():
 paths=sources()+[ROOT/'tools/env.sh',ROOT/'cdk-rsx/ver1/tools/env.sh']
 for base,prefix in ((ROOT,''),(ROOT/'cdk-rsx','')):
  names=kani.git(base,'ls-files',*(['cdk-rsx/ver1/crates/cdk-rsx-ashroot'] if base==ROOT else ['ver1'])).splitlines()
  paths += [base/name for name in names if (base/name).is_file()]
 for p in paths:strict_file(p)
 return list(dict.fromkeys(paths))


def native_staged():
 manifest='[package]\nname="relationship-delete-native"\nversion="0.0.0"\nedition="2024"\n[workspace]\n[dependencies]\ncdk-rsx-ashroot={path='+json.dumps(str(ROOT/'cdk-rsx/ver1/crates/cdk-rsx-ashroot'))+'}\n'
 for name in ('cdk-rsx-store','cdk-rsx-engine-nyxus','cdk-rsx-memory-abi','cdk-rsx-source-policy','cdk-rsx-platform'):
  manifest+=name+'={path='+json.dumps(str(ROOT/'cdk-rsx/ver1/crates'/name))+'}\n'
 return {'Cargo.toml':manifest.encode(),'Cargo.lock':(ROOT/'cdk-rsx/ver1/Cargo.lock').read_bytes(),'src/lib.rs':(PROOFS/'native/client.rs').read_bytes()}


def native_configuration(output):
 paths=[p/rel for p in (output,*output.parents) for rel in ('.cargo/config','.cargo/config.toml')]
 paths += [kani.TEMP/'product-cargo-home'/n for n in ('config','config.toml')]
 result={}
 for path in paths:
  require(all(not p.is_symlink() for p in path.parents),'symlink native configuration parent')
  require(not path.exists() and not path.is_symlink(),'unlisted native Cargo configuration');result[str(path)]=None
 return result


def native_physical(output,lock_hash=None):
 expected={'Cargo.toml','Cargo.lock','src/lib.rs'};actual=set();canonical=native_staged()
 require(all(not p.is_symlink() for p in (output,*output.parents)),'symlink native project parent')
 for path in output.iterdir():
  require(not path.is_symlink(),'symlink native project input')
  if path.name in ('target','temp'):continue
  if path.is_dir():
   require(path.name=='src','unlisted native source directory')
   for p in path.rglob('*'):
    require(not p.is_symlink(),'symlink native source')
    if p.is_file():strict_file(p);actual.add(str(p.relative_to(output)))
  elif path.name in expected:strict_file(path);actual.add(path.name)
  else:require(not path.name.endswith(('.rs','.toml','.lock')) and path.name!='rust-toolchain','unlisted native source input')
 require(actual==expected and all((output/n).read_bytes()==v for n,v in canonical.items() if n!='Cargo.lock'),'native authored population changed')
 if lock_hash is not None:require(kani.sha(output/'Cargo.lock')==lock_hash,'native lock changed')
 native_configuration(output)
 # Reconstruct physical authored path-dependency populations, rejecting ignored
 # Cargo-discoverable inputs rather than trusting the receipt's listed hashes.
 for directory,repo,prefix in ((ROOT/'cdk-rsx/ver1/crates/cdk-rsx-ashroot',ROOT,'cdk-rsx/ver1/crates/cdk-rsx-ashroot'),(ROOT/'cdk-rsx/ver1/crates',ROOT/'cdk-rsx','ver1/crates')):
  tracked=set(kani.git(repo,'ls-files',prefix).splitlines())
  for current,dirs,files in os.walk(directory,followlinks=False):
   for name in dirs:require(not (Path(current)/name).is_symlink(),'symlink native path-dependency directory')
   for name in files:
    p=Path(current)/name;strict_file(p);require(str(p.relative_to(repo)) in tracked,'unlisted native path-dependency input')
 return {n:kani.sha(output/n) for n in sorted(expected)}


def native_environment(output,compiler):
 _,imports=native_sdk.native_environment(output,compiler) # supplied readonly readiness/import gate
 home=ROOT/'cdk-rsx/ver1/.rustup';require(home.is_dir() and home.resolve()==compiler.parents[3],'missing or moved provisioned SDK Rustup home')
 rustup={'path':str(home),'is_symlink':home.is_symlink(),'link':os.readlink(home) if home.is_symlink() else None,'resolved':str(home.resolve())}
 env={'PATH':str(compiler.parent)+':'+BASE_PATH,'LANG':'C','LC_ALL':'C','TZ':'UTC','RUSTUP_AUTO_INSTALL':'0','PYTHONDONTWRITEBYTECODE':'1',
  'RUSTUP_HOME':str(home.resolve()),'RUSTC':str(compiler),'CARGO_HOME':str(kani.TEMP/'product-cargo-home'),'CARGO_TARGET_DIR':str(output/'target'),'TMPDIR':str(output/'temp'),
  'CARGO_NET_OFFLINE':'true','CARGO_BUILD_JOBS':'1','RUSTFLAGS':'-Cpanic=unwind','CARGO_BUILD_TARGET':'x86_64-unknown-linux-gnu','CARGO_UNSTABLE_CHECKSUM_FRESHNESS':'true','CARGO_BUILD_FINGERPRINT':'content'}
 sysroot={str(p):kani.sha(p) for p in sorted((compiler.parent.parent/'lib').rglob('*')) if p.is_file()}
 return env,imports,sysroot,rustup


def native_commands(output,cargo):
 manifest=['--manifest-path',str(output/'Cargo.toml')]
 return {'version':[str(cargo),'--version'],'resolve':[str(cargo),'metadata',*manifest,'--offline','--format-version=1'],
  'metadata':[str(cargo),'metadata',*manifest,'--locked','--offline','--format-version=1'],
  'build':[str(cargo),'test',*manifest,'--locked','--offline','--no-run','--message-format=json','--jobs','1']}


def native_budget(label):return 30 if label=='version' else 300 if label=='build' else 90


def native_child(output,label,command,env):
 budget=native_budget(label)
 with (output/(label+'.stdout')).open('w') as stdout,(output/(label+'.stderr')).open('w') as stderr:child=subprocess.run(command,cwd=output,env=env,stdout=stdout,stderr=stderr,timeout=budget)
 row={'command':command,'cwd':str(output),'environment':env,'timeout_seconds':budget,'child_exit_code':child.returncode}
 (output/(label+'.process.json')).write_text(json.dumps(row,indent=2)+'\n');require(type(child.returncode) is int and child.returncode==0,'native '+label+' failed')
 return row


def native_dependencies(graph,output):
 leaves={};registry=(kani.TEMP/'product-cargo-home/registry/src').resolve()
 for package in graph['packages']:
  manifest=Path(package['manifest_path']);strict_file(manifest);directory=manifest.parent
  if directory==output or directory.is_relative_to(ROOT/'cdk-rsx') or directory.is_relative_to(ROOT/'cdk-rsx/ver1/crates/cdk-rsx-ashroot'):continue
  require(directory.is_relative_to(registry),'native dependency outside private source roots')
  for path in sorted(directory.rglob('*')):
   require(not path.is_symlink(),'symlink native registry input')
   if path.is_file():strict_file(path);leaves[str(path)]=kani.sha(path)
 require(leaves,'missing native registry population')
 return leaves


def native_run():
 checkout=run_receipt.checkout(ROOT);paths=native_sources();before=snapshot(paths);compiler=native_witness.compiler_identity();out=directory('native');(out/'temp').mkdir()
 for n,data in native_staged().items():p=out/n;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(data)
 env,imports,sysroot,rustup=native_environment(out,Path(compiler['path']));cargo=Path(compiler['path']).with_name('cargo');cargo_hash=native_witness.executable_hash(cargo);commands=native_commands(out,cargo)
 def unchanged(lock=None):
  require(run_receipt.checkout(ROOT)==checkout and snapshot(paths)==before,'native source/checkout changed');native_physical(out,lock)
  require(native_witness.compiler_identity()==compiler,'native compiler changed');native_witness.executable_hash(cargo,cargo_hash)
  home=ROOT/'cdk-rsx/ver1/.rustup';require({'path':str(home),'is_symlink':home.is_symlink(),'link':os.readlink(home) if home.is_symlink() else None,'resolved':str(home.resolve())}==rustup,'native Rustup link changed')
  require(all(run_receipt.regular(Path(p)) and kani.sha(Path(p))==h for p,h in (imports|sysroot).items()),'native tool imports changed')
 unchanged(kani.sha(out/'Cargo.lock'));print('Relationship native',out,flush=True)
 native_child(out,'version',commands['version'],env);unchanged(kani.sha(out/'Cargo.lock'))
 native_child(out,'resolve',commands['resolve'],env);unchanged()
 graph=json.loads((out/'resolve.stdout').read_text());dependencies=native_dependencies(graph,out);files=native_physical(out);lock=files['Cargo.lock']
 receipt=run_receipt.write(ROOT,out,{**checkout,'sources':before,'staged':files,'scope':NATIVE_SCOPE,'compiler':compiler,'cargo':{'path':str(cargo),'sha256':cargo_hash},'imports':imports,'sysroot':sysroot,'rustup_link':rustup,
  'environment':env,'configuration':native_configuration(out),'dependencies':dependencies,'commands':commands,'cwd':str(out),'tests':NATIVE_TESTS,
  'execution_profile':{'target':'x86_64-unknown-linux-gnu','edition':2024,'panic':'unwind','fingerprint':'content','offline':True,'budgets':{k:native_budget(k) for k in ('version','resolve','metadata','build','list',*('test-'+str(i) for i in range(len(NATIVE_TESTS))))}}})
 def checked():
  receipt.verify();unchanged(lock);require(native_dependencies(graph,out)==dependencies,'native dependencies changed')
 for label in ('metadata','build'):checked();native_child(out,label,commands[label],env);checked()
 require(json.loads((out/'metadata.stdout').read_text())==graph,'native locked metadata changed')
 rows=[json.loads(line) for line in (out/'build.stdout').read_text().splitlines() if line.startswith('{')]
 binaries=[Path(r['executable']) for r in rows if r.get('reason')=='compiler-artifact' and r.get('executable') and r.get('target',{}).get('name')=='relationship_delete_native']
 require(len(binaries)==1,'native binary population changed');binary=binaries[0];strict_file(binary)
 native_child(out,'list',[str(binary),'--list','--format=terse'],env);checked()
 listed=[line.removesuffix(': test') for line in (out/'list.stdout').read_text().splitlines() if line.endswith(': test')];require(len(listed)==len(NATIVE_TESTS) and set(listed)==set(NATIVE_TESTS),'native listed test population changed')
 for i,name in enumerate(NATIVE_TESTS):
  checked();native_child(out,'test-'+str(i),[str(binary),'--exact',name,'--test-threads=1','--format=terse'],env);checked()
  require('1 passed; 0 failed; 0 ignored; 0 measured; 4 filtered out' in (out/('test-'+str(i)+'.stdout')).read_text(),'native did not execute exact test')
 checked();digest=seal(out,{'kind':'native','status':'FINITE_NATIVE_PASS','binary':str(binary),'binary_sha256':kani.sha(binary)})
 print('NATIVE_PASS',out,digest,flush=True);return out,digest


def source_mutation(files,mode):
 source=files['main.rs'].decode()
 old,new=('while selected.peek().is_some_and(|next| next.row.key == key)', 'while false && selected.peek().is_some_and(|next| next.row.key == key)') if mode=='group-body' else ('observe_old_removed(gate,&self.handles);','')
 require(source.count(old)==1,'source control anchor changed')
 return {'main.rs':source.replace(old,new).encode()}


def source_control(mode):
 checkout=run_receipt.checkout(ROOT);before=snapshot(sources());out=directory(mode);canonical,_=staged('grouped');files=source_mutation(canonical,mode)
 for n,data in files.items():(out/n).write_bytes(data)
 receipt=run_receipt.write(ROOT,out,{**checkout,'sources':before,'staged':{n:kani.sha(out/n) for n in files},'mode':mode,'scope':'Canonical grouped source admission; no compiler-erasure theorem.'})
 try:verify_stage(out,'grouped')
 except RuntimeError as error:
  require(str(error)=='Relationship deletion: exact source specialization changed','unrelated source control failure')
  receipt.verify();require(snapshot(sources())==before,'source-control inputs changed')
  digest=seal(out,{'kind':'source','mode':mode,'status':'EXPECTED_SOURCE_REJECTION'});return out,digest
 raise RuntimeError('changed grouped source admitted')


def evidence_files(output):
 result={}
 for path in output.rglob('*'):
  relative=path.relative_to(output)
  if relative.parts[0] in ('target','temp','cache') or relative.as_posix()=='completed.json':continue
  require(not path.is_symlink(),'symlinked proof evidence')
  if path.is_file():strict_file(path);result[relative.as_posix()]=kani.sha(path)
 return result


def creusot_seal(output,record):
 require(not (output/'completed.json').exists(),'completion already exists')
 (output/'completed.json').write_text(json.dumps({**record,'artifacts':evidence_files(output)},indent=2)+'\n')
 return kani.sha(output/'completed.json')


def creusot_expected():return {'charge_checked/proof.json':'vc_charge_checked','null_step_checked/proof.json':'vc_null_step_checked_K','construct_two_fields/proof.json':'vc_construct_two_fields','concrete_u8_model_injection/proof.json':'vc_concrete_u8_model_injection'}


def creusot_scope(control):
 return ('Native64 exact source SetNull arm after successful prior liveness/deleted checks, reversible explicit-state projection and real strict compiler erasure; fresh checked source charge helper. Arbitrary admitted metadata cardinality under explicit B9 std FSet/order/deep-model behavioral laws and K/RowId/Nullify injectivity; exact affected=visited union nullable cardinality and wellformed intents, idempotent insertion, exact logical charging and this arm-only Limit frame. Conditional constructive u8 caller discharges concrete model injection with a checked lemma but retains representable-size geometry premise. No whole planner Err frame, Graph enumeration/cursor/termination/finalfilter proof, std internals, physical owners, DB commit or IC theorem; unused foreign Store error payload is an inert context with no ABI/layout theorem. '+str(control or 'positive'))


def audit_native(output,record,data):
 require(record['status']=='FINITE_NATIVE_PASS' and data['scope']==NATIVE_SCOPE and data['tests']==list(NATIVE_TESTS),'native scope changed')
 require(run_receipt.checkout(ROOT)=={k:data[k] for k in ('factory','sdk','factory_status','sdk_status')} and snapshot(native_sources())==data['sources'],'native source changed')
 require(data['compiler']==native_witness.compiler_identity(),'native compiler changed');compiler=Path(data['compiler']['path']);cargo=compiler.with_name('cargo')
 env,imports,sysroot,rustup=native_environment(output,compiler);commands=native_commands(output,cargo)
 require(data['cargo']=={'path':str(cargo),'sha256':native_witness.executable_hash(cargo)} and data['imports']==imports and data['sysroot']==sysroot and data['rustup_link']==rustup,'native tool/import changed')
 require(data['environment']==env and data['configuration']==native_configuration(output) and data['cwd']==str(output) and data['commands']==commands,'native invocation changed')
 labels=('version','resolve','metadata','build','list',*('test-'+str(i) for i in range(len(NATIVE_TESTS))))
 expected_profile={'target':'x86_64-unknown-linux-gnu','edition':2024,'panic':'unwind','fingerprint':'content','offline':True,'budgets':{k:native_budget(k) for k in labels}}
 require(type(data['execution_profile'].get('offline')) is bool and data['execution_profile']==expected_profile and native_physical(output,data['staged']['Cargo.lock'])==data['staged'],'native profile/physical inputs changed')
 graph=json.loads((output/'resolve.stdout').read_text());require(native_dependencies(graph,output)==data['dependencies'] and json.loads((output/'metadata.stdout').read_text())==graph,'native dependency closure changed')
 rows=[json.loads(line) for line in (output/'build.stdout').read_text().splitlines() if line.startswith('{')]
 binaries=[Path(r['executable']) for r in rows if r.get('reason')=='compiler-artifact' and r.get('executable') and r.get('target',{}).get('name')=='relationship_delete_native']
 binary=Path(record['binary']);strict_file(binary);base=output/'target/x86_64-unknown-linux-gnu/debug/build/relationship-delete-native'
 require(binaries==[binary] and binary.is_relative_to(base),'native build executable changed');parts=binary.relative_to(base).parts
 require(len(parts)==3 and re.fullmatch('[0-9a-f]{16}',parts[0]) and parts[1]=='out' and parts[2]=='relationship_delete_native-'+parts[0] and kani.sha(binary)==record['binary_sha256'],'native binary fingerprint/bytes changed')
 required={'Cargo.toml','Cargo.lock','inputs.json'}|{label+suffix for label in labels for suffix in ('.stdout','.stderr','.process.json')}
 require(set(record['artifacts'])==required,'native evidence population changed')
 for label in labels:
  command=commands.get(label)
  if label=='list':command=[str(binary),'--list','--format=terse']
  if label.startswith('test-'):command=[str(binary),'--exact',NATIVE_TESTS[int(label[5:])],'--test-threads=1','--format=terse']
  process=json.loads((output/(label+'.process.json')).read_text())
  require(actual_process(process,{'command':command,'cwd':str(output),'environment':env,'timeout_seconds':native_budget(label),'child_exit_code':0}),'native actual process changed')
 listed=[line.removesuffix(': test') for line in (output/'list.stdout').read_text().splitlines() if line.endswith(': test')];require(len(listed)==len(NATIVE_TESTS) and set(listed)==set(NATIVE_TESTS),'native test inventory changed')
 for i in range(len(NATIVE_TESTS)):require('1 passed; 0 failed; 0 ignored; 0 measured; 4 filtered out' in (output/('test-'+str(i)+'.stdout')).read_text(),'native test did not execute')
 return {'status':record['status'],'tests':len(NATIVE_TESTS)}


def audit_creusot(output,record,data):
 control=data['control'];require(control in (None,'semantic','client-negative','erasure'),'unknown deductive control')
 require(data['scope']==creusot_scope(control) and data['only_translate'] is False,'deductive scope/status changed')
 require(run_receipt.checkout(ROOT)=={k:data[k] for k in ('factory','sdk','factory_status','sdk_status')} and snapshot(sources())==data['sources'],'deductive source identity changed')
 files,fragments=creusot_staged(control)
 require(data['staged']==creusot_physical(output,control) and data['fragments']==[hashlib.sha256(f.encode()).hexdigest() for f in fragments],'deductive source correspondence changed')
 creusot.validate_source();require(data['tools']==creusot.validate_binaries(),'deductive tools changed')
 env=creusot_environment(output);require(data['environment']==env and data['configuration']==creusot_configuration(output) and data['cwd']==str(output),'deductive full environment/configuration changed')
 metadata=[str(creusot.TOOL/'bin/cargo'),'metadata','--locked','--offline','--format-version=1']
 translation=[str(creusot.TOOL/'bin/cargo-creusot'),'creusot','--erasure-check=error','proof','--only=coma','--','--locked','--offline']
 proving=[str(creusot.TOOL/'bin/cargo-creusot'),'creusot','--only=prove','-j','4','proof','--','--locked','--offline']
 require(data['commands']=={'metadata':metadata,'translation':translation,'proving':proving} and data['execution_profile']=={'target':creusot.PIN['target'],'why3_time_seconds':5,'why3_depth':6,'translation_timeout_seconds':300,'prove_timeout_seconds':300,'why3find_cache_version_sha256':'580526beb5e81e6ab04dfe926e79d13ababb97d8fa9e5eea680a1cfdfc01bb7b'},'deductive command/profile changed')
 graph=json.loads((output/'metadata.stdout').read_text());require(creusot_dependencies(graph,output)==data['dependencies'],'deductive dependencies changed')
 for label,command,budget in (('metadata',metadata,90),('translation',translation,300)):
  process=json.loads((output/(label+'.process.json')).read_text());code=1 if label=='translation' and control=='erasure' else 0
  require(actual_process(process,{'command':command,'cwd':str(output),'environment':env,'timeout_seconds':budget,'child_exit_code':code}),'deductive actual translation process changed')
 require(evidence_files(output)==record['artifacts'],'deductive complete evidence population changed')
 if control!='erasure':require(record['generated_cache']==creusot_cache_population(output),'complete generated cache population changed')
 if control=='erasure':
  creusot.require_erasure_rejection((output/'translation.log').read_text(),1,'proof::null_step_checked');require(record['status']=='EXPECTED_ERASURE_REJECTION','erasure status changed');return {'status':record['status']}
 process=json.loads((output/'prove.process.json').read_text());code=1 if control in ('semantic','client-negative') else 0
 require(actual_process(process,{'command':proving,'cwd':str(output),'environment':env,'timeout_seconds':300,'child_exit_code':code}),'deductive actual prover process changed')
 expected=creusot_expected();originals=tomllib.loads((PROOFS/'creusot/original_goals.toml').read_text())['original_source_goals'];inventory=json.loads((output/'goal-inventory.json').read_text())
 require(inventory['unproved_originals']==originals,'unproved derived-helper classification changed')
 translation_root=output/'verif/page_pool_creusot_rlib';root=translation_root/'proof'
 actual_checked={};actual_originals={};printed=output/'goal-inventory'
 for path in printed.rglob('*.why'):
  relative=path.relative_to(printed);goals=creusot_report.theory_goals(path.read_text(),extra_names=('refines',))
  if relative.parts[0]=='proof':actual_checked[(Path(*relative.parts[1:]).with_suffix('')/'proof.json').as_posix()]=sorted(goals)
  else:actual_originals[relative.with_suffix('.coma').as_posix()]=sorted(goals)
 require(actual_checked==inventory['checked'] and actual_originals==originals and set(actual_checked)==set(expected),'independent raw goal census changed')
 hashes=creusot_report.input_hashes((translation_root,creusot.TOOL/'share/why3find/packages/creusot'),(creusot.TOOL/'bin/why3',creusot.TOOL/'creusot_why3.conf'))
 require(hashes==inventory['inputs'],'translation/import hashes changed')
 for path in root.rglob('*.coma'):
  helpers=re.findall(r'^let\s+([A-Za-z_][A-Za-z0-9_\x27]*)',path.read_text(),re.M)
  require(not any(re.match(r'(?:clone|eq|cmp|partial_cmp|fmt)_(?:RowId|Nullify|Dependent|DeleteRule|Error|Limits)',name) for name in helpers),'unchecked original helper imported')
 if control in ('semantic','client-negative'):
  designated='construct_two_fields/proof.json' if control=='client-negative' else 'null_step_checked/proof.json';creusot.require_logical_rejection((output/'prove.log').read_text(),1,expected[designated]);summary=creusot_report.validate_negative_directory(root,inventory['checked'],expected,designated)
 else:creusot.require_no_fatal_diagnostics((output/'prove.log').read_text(),[]);summary=creusot_report.validate_directory(root,inventory['checked'],expected)
 require(summary==record['summary'] and record['status']==('EXPECTED_SEMANTIC_REJECTION' if control else 'PASS'),'deductive result metadata changed')
 return summary

def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('suite',choices=('all','audit','nullable-translate','nullable','nullable-semantic','nullable-client-negative','nullable-erasure','group-body','phase-erasure','native',*SUITES),nargs='?',default='all');p.add_argument('--output',type=Path);p.add_argument('--seal-sha256');a=p.parse_args()
 with (kani.TEMP/'.relationship-delete.lock').open('w') as lease:
  fcntl.flock(lease,fcntl.LOCK_EX|fcntl.LOCK_NB)
  if a.suite=='native':native_run();return
  if a.suite in ('nullable','nullable-translate','nullable-semantic','nullable-client-negative','nullable-erasure'):
   control={'nullable-semantic':'semantic','nullable-client-negative':'client-negative','nullable-erasure':'erasure'}.get(a.suite);print(creusot_run(a.suite=='nullable-translate',control));return
  if a.suite in ('group-body','phase-erasure'):print(source_control(a.suite));return
  if a.suite=='audit':require(a.output is not None and a.seal_sha256 is not None,'audit requires output+seal');print(audit(a.output,a.seal_sha256));return
  if a.suite=='all':
   results=[run('grouped'),native_run(),source_control('group-body'),source_control('phase-erasure'),creusot_run(),creusot_run(False,'semantic'),creusot_run(False,'client-negative'),creusot_run(False,'erasure')]
   results += [run(s) for s in ('grouped-unaffected','grouped-collision','grouped-negative')]
  else:results=[run(a.suite)]
  print(json.dumps([{'output':str(o),'seal_sha256':h} for o,h in results],indent=2))

if __name__=='__main__':
 try:
     with creusot.cache_lease():
         main()
 except (RuntimeError,ValueError,KeyError,subprocess.SubprocessError,BlockingIOError) as error:print('Relationship deletion refused:',error,file=sys.stderr);sys.exit(1)
