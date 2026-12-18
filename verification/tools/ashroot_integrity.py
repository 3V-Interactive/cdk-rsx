#!/usr/bin/env python3
"""Exact scalar Ashroot protocol over explicitly bounded lawful effect contracts."""
from pathlib import Path
import argparse, datetime, fcntl, hashlib, json, os, subprocess, sys, tomllib, uuid
import kani, kani_obligations as inventory, run_receipt, checkpoint_seal
from rust_source import complete_item
ROOT=kani.ROOT
PROOFS=ROOT/'verification/proofs/ashroot-integrity'
MANIFEST=Path(__file__).with_suffix('.toml')
ASHROOT=ROOT/'cdk-rsx/crates/cdk-rsx-ashroot'
SOURCES={n:ASHROOT/'src'/n for n in ('database.rs','index.rs','backend/mod.rs','lib.rs','schema.rs')}
SUITES={
 'write':{'proofs::prepare_in_write'},
 'read':{'proofs::prepare_before_write'},
 'self-write':{'proofs::self_foreign_preflight'},
 'self-read':{'proofs::self_foreign_read_backend'},
 'self-insert':{'proofs::self_insert_skips_missing_old_parent'},
 'refusal-write':{'proofs::lower_refusal_write'},
 'refusal-read':{'proofs::lower_refusal_read'},
 'refusal-self':{'proofs::lower_refusal_self'},
 'unique-negative':{'proofs::unique_negative'},
 'foreign-negative':{'proofs::foreign_negative'},
 'installed-negative':{'proofs::installed_negative'},
 'self-negative':{'proofs::self_lookup_negative'},
 'fatal-install-write':{'proofs::fatal_install_write'},
 'fatal-install-read':{'proofs::fatal_install_read'},
 'fatal-publish-write':{'proofs::fatal_publish_write'},
 'fatal-publish-read':{'proofs::fatal_publish_read'},
 'fatal-open-read':{'proofs::fatal_open_read_path'},
}
NEGATIVES={'unique-negative':'NEGATIVE_DUPLICATE_UNIQUE_ACCEPTED',
 'foreign-negative':'NEGATIVE_MISSING_FOREIGN_ACCEPTED','installed-negative':'NEGATIVE_SUCCESS_LOSES_PRIMARY',
 'self-negative':'NEGATIVE_SELF_INSERT_READS_OLD_PARENT'}
FATALS={s:('LOWER_PRIMARY_INSTALL_FATAL' if 'install' in s else 'LOWER_POSTCALLBACK_PUBLICATION_FATAL' if 'publish' in s else 'Ashroot commit failed') for s in SUITES if s.startswith('fatal-')}
ENV_KEYS=('PATH','KANI_HOME','RUSTUP_HOME','RUSTUP_TOOLCHAIN','RUSTUP_AUTO_INSTALL','RUSTC','CARGO',
 'CARGO_HOME','RUSTFLAGS','CARGO_TARGET_DIR','CARGO_ENCODED_RUSTFLAGS','RUSTC_WRAPPER',
 'RUSTC_WORKSPACE_WRAPPER','CARGO_BUILD_TARGET','PYTHONDONTWRITEBYTECODE',
 'LD_LIBRARY_PATH','LD_PRELOAD','LD_AUDIT')
SCOPE=('native64; exact canonically selected scalar mutate_locked, Change/changed/project/apply, '
 'Unique/Foreign prepare/commit, two-index structural prepare/commit and default RowStorage edit_with; '
 'source-preserving concrete static specialization, three complete u8 primary IDs with arbitrary sparse u8 scores/parent bytes; '
 'initialized coherent unique/live-parent input, pure resource-free concrete projections, exact supplied finite backend/row/ordered/Scope lookup effects; '
 'no engine/backend implementation refinement, physical ownership/type admission/codec, arbitrary cardinality, resource-owning input/Drop, Minima workspace release, '
 'concurrent/reentrant/await/batch/cascade/delete/migration, compiler/IC rollback or Wasm theorem')

def digest(data):return hashlib.sha256(data.encode() if isinstance(data,str) else data).hexdigest()
def sdk_sources():
 return [ASHROOT/'build.rs',*sorted((ASHROOT/'src').rglob('*.rs'))]
def inputs():
 helpers=[p for p in (ROOT/'verification/tools').iterdir() if p.is_file() and p.suffix in ('.py','.toml','.nix','.patch')]
 return [*sdk_sources(),*helpers,*sorted(p for p in PROOFS.rglob('*') if p.is_file())]
def snapshot():return {str(p.relative_to(ROOT)):kani.sha(p) for p in inputs()}
def body(text,signature):
 selected=complete_item(text,signature)
 return selected[selected.index('{'):]
def replace(text,changes):
 for old,new in changes:
  kani.require(old in text,'Specialization anchor missing: '+old)
  text=text.replace(old,new)
 return text
def declaration(text,signature):
 start=text.index(signature);attribute=text.rfind('#[derive(',0,start)
 kani.require(attribute>=0 and text[attribute:start].count('\n')==1,'Original derive changed: '+signature)
 return text[attribute:start]+complete_item(text,signature)
def unique_macro(index):
 tokens=[t.text for t in inventory.tokens(index)]
 calls=[tokens[i:i+8] for i in range(len(tokens)-3) if tokens[i:i+4]==['ordered','!','(','Unique']]
 kani.require(calls==[['ordered','!','(','Unique',',','true',')',';']],'Unique concrete macro invocation changed')
 return complete_item(index,'macro_rules! ordered {')
def mode_declaration(back):
 mode=declaration(back,'pub enum WriteMode {')
 kani.require(inventory.normalized(mode[mode.index('{'):])==inventory.normalized('{Insert,Replace,Upsert,}'),'Concrete write-mode population changed')
 return mode
def canonical():
 source={n:p.read_text() for n,p in SOURCES.items()};fragments={}
 def selected(name,text,marker):
  fragment=complete_item(text,marker);fragments[name]=digest(fragment);return fragment
 db=source['database.rs'];index=source['index.rs'];back=source['backend/mod.rs'];lib=source['lib.rs']
 context=('mod cdk_rsx_store { #[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Error {} }\n'
  +'pub type Result<T> = core::result::Result<T, Error>;\n'
  +'\n'.join(declaration(lib,m) for m in ('pub enum Error {','pub enum PutOutcome {','pub struct RowId<K> {','pub enum DeleteRule {'))+'\n'
  +mode_declaration(back)+'\n'
  +'impl WriteMode {'+selected('WriteMode::check',back,'pub fn check(self, present: bool)')+'}\n'
  +'impl kani::Arbitrary for WriteMode {fn any()->Self {match kani::any::<u8>() % 3 {0=>Self::Insert,1=>Self::Replace,_=>Self::Upsert}}}\n'
  +selected('RootData',db,'pub struct RootData {')+'\nimpl RootData {'
  +selected('RootData::begin',db,'fn begin(&mut self)')+selected('RootData::finish',db,'fn finish(&mut self)')+'}\n')
 protocol=selected('Database::mutate_locked',db,"fn mutate_locked<'a, S>(")
 protocol=body(protocol,"fn mutate_locked<'a, S>(")
 protocol=replace(protocol,[
  ('<S as membership::Sealed<D>>::reference(&PERMIT, self)','reference(&PERMIT, self)'),
  ('S::Backend::PREPARE_IN_WRITE','WRITE'),
  ('S::Backend::','Backend::'),('S::Row::','Row::'),('S::validate','validate'),
  ('S::Indexes::','Pair::<SELF>::'),('S::Position::INDEX','TABLE'),('Child::<D>::','Child::')])
 protocol='impl<const WRITE:bool,const SELF:bool> Database<WRITE,SELF> {fn mutate_locked(&self,scope:&Scope<\'_>,id:u8,mode:WriteMode,_release_factory:bool,make:impl FnOnce(Option<&Row>)->Result<Row>,gate:&mut RootData,context:&mut Context<\'_>)->Result<crate::PutOutcome>'+protocol+'}\n'
 row_edit=selected('RowStorage::edit_with',back,"fn edit_with<'a, I: PrimaryKey, T>(")
 row_edit=replace(row_edit,[("fn edit_with<'a, I: PrimaryKey, T>(",'fn edit_with<T>('),('Self::Rows<I>','[Option<Row>;N]'),('key: I','key: u8'),("Self::Input<'a>",'Self')])
 protocol+='impl Row {'+row_edit+'}\n'
 change=declaration(index,'pub struct Change<K> {')+'\n'+selected('Change::changed',index,'impl<K: Copy + Eq> Change<K> {')
 project=selected('project',index,'fn project<S: TableSpec, P: Projection<S>>(')
 project=replace(project,[('fn project<S: TableSpec, P: Projection<S>>','fn project<P: Projection>'),('S::Row','Row'),('P::Key','u8')])
 apply=selected('apply',index,'fn apply<K: Key, I: PrimaryKey>(')
 apply=replace(apply,[('fn apply<K: Key, I: PrimaryKey>','fn apply'),('impl OrderedStorage<K, I>','Ordered'),('id: I','id: u8'),('Change<K>','Change<u8>')])
 generated=('use core::any::TypeId;\n'+declaration(index,'pub struct Target {')+'\n'+declaration(index,'pub struct IndexMeta {')+'\n'
  +'mod schema {use super::*;'+selected('schema::has_target',source['schema.rs'],'pub(crate) const fn has_target(')+'}\n'
  +'impl<const SELF:bool> Pair<SELF> {const METADATA:&\'static[IndexMeta]=&[IndexMeta {position:0,target:None},IndexMeta {position:1,target:Foreign::<SELF>::TARGET}];}\n'
  +change+'\n'+project+'\n'+apply+'\n')
 ordered=unique_macro(index);fragments['ordered macro']=digest(ordered)
 unique=selected('Unique::prepare',ordered,'fn prepare(')
 unique=replace(unique,[('Self::Storage','Ordered'),('S::Key','u8'),('S::Row','Row'),('Self::Delta','Change<u8>'),('project::<S, P>','project::<Score>'),('$unique','true'),('P::Position::INDEX','ScorePosition::INDEX')])
 unique_commit=selected('Unique::commit',ordered,'fn commit(').replace('Self::Storage','Ordered').replace('S::Key','u8').replace('Self::Delta','Change<u8>')
 generated+='impl Unique {'+unique+unique_commit+'}\n'
 foreign=selected('Foreign impl',index,'unsafe impl<S, P, T, R> Definition<S> for Foreign<P, T, R>')
 prep=selected('Foreign::prepare',foreign,'fn prepare(')
 prep=replace(prep,[('Self::Storage','Ordered'),('S::Key','u8'),('S::Row','Row'),('Self::Delta','Change<u8>'),('project::<S, P>','project::<Parent>'),('T::Position::INDEX','TargetPosition::<SELF>::INDEX')])
 commit=selected('Foreign::commit',foreign,'fn commit(').replace('Self::Storage','Ordered').replace('S::Key','u8').replace('Self::Delta','Change<u8>')
 target=foreign[foreign.index('const TARGET:'):foreign.index('    fn new()')].strip()
 target=replace(target,[('TypeId::of::<T>()','TargetPosition::<SELF>::TYPE_ID'),('T::Position::INDEX','TargetPosition::<SELF>::INDEX'),('R::RULE','DeleteRule::Restrict')])
 fragments['Foreign::TARGET']=digest(target)
 generated+='impl<const SELF:bool> Foreign<SELF> {'+target+prep+commit+'}\n'
 cons=selected('Cons impl',index,'impl<S, H, T> IndexChain<S> for Cons<H, T>')
 for name,head,tail,state,delta in [('Pair','Unique','ForeignTail::<SELF>','IndexState','Delta'),('ForeignTail','Foreign::<SELF>','Nil','(Ordered,())','(Change<u8>,())')]:
  a=selected(name+'::prepare',cons,'fn prepare(');b=selected(name+'::commit',cons,'fn commit(')
  code=replace(a+b,[('Self::State',state),('Self::Delta',delta),('S::Key','u8'),('S::Row','Row'),('H::',head+'::'),('T::',tail+'::')])
  generated+='impl<const SELF:bool> '+name+'<SELF> {'+code+'}\n'
 nil=selected('Nil impl',index,'impl<S: TableSpec> IndexChain<S> for Nil {')
 a=selected('Nil::prepare',nil,'fn prepare(');b=selected('Nil::commit',nil,'fn commit(')
 generated+='impl Nil {'+replace(a+b,[('S::Key','u8'),('S::Row','Row')])+'}\n'
 main='#![allow(dead_code,unexpected_cfgs,unused_imports)]\ninclude!("context.rs");\ninclude!('+json.dumps(str(PROOFS/'contracts.rs'))+');\ninclude!("index.rs");\ninclude!("protocol.rs");\n#[cfg(kani)] mod proofs {include!('+json.dumps(str(PROOFS/'scalar.rs'))+');include!('+json.dumps(str(PROOFS/'controls.rs'))+');}\nfn main(){}\n'
 files={'main.rs':main.encode(),'context.rs':context.encode(),'protocol.rs':protocol.encode(),'index.rs':generated.encode()}
 for name,text in source.items():files['original/'+name]=text.encode()
 return files,fragments
def stage(out):
 files,fragments=canonical()
 for name,data in files.items():p=out/name;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(data)
 return {name:kani.sha(out/name) for name in files},fragments
def verify_stage(out):
 files,_=canonical();kani.require(all(run_receipt.regular(out/n) and (out/n).read_bytes()==b for n,b in files.items()),'Ashroot exact specialization changed')
def register():
 for suite,harnesses in SUITES.items():kani.EXPECTED_HARNESSES['ashroot-integrity-'+suite]=harnesses
 for suite,message in NEGATIVES.items():kani.NEGATIVE_CONTROLS['ashroot-integrity-'+suite]=message
def obligations(suite):return inventory.required('ashroot-integrity-'+suite,SUITES[suite],manifest=tomllib.loads(MANIFEST.read_text()))
def environment(out):
 env=kani.environment();env['CARGO_HOME']=str(out/'cargo-home');env['RUSTFLAGS']='--edition=2024 -A dead_code --check-cfg=cfg(test)';env.pop('CARGO_TARGET_DIR',None)
 return env
def command(out,suite):
 argv=[kani.LAUNCHER/'kani',out/'main.rs','--target-dir',out/'target','-Z','unstable-options','--harness-timeout','90s','--exact','--export-json',out/'result.json']
 for name in sorted(SUITES[suite]):argv+=['--harness',name]
 return list(map(str,argv))
def directory(label):
 out=kani.TEMP/('ashroot-integrity-'+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')+'-'+label+'-'+uuid.uuid4().hex[:8]);out.mkdir();return out
def fatal_obligation(out,suite):
 if 'open' in suite:
  path=out/'protocol.rs';text=path.read_text();anchor='panic!("Ashroot commit failed")'
  kani.require(text.count(anchor)==1,'Fatal source boundary changed');offset=text.index(anchor)
  return inventory.Obligation(str(path.resolve()),text.count('\n',0,offset)+1,offset-text.rfind('\n',0,offset),'assertion',inventory.normalized('Ashroot commit failed'))
 function='put' if 'install' in suite else 'publication'
 return next(o for o in inventory.source_obligations(PROOFS/'contracts.rs',function) if o.description==inventory.normalized(json.dumps(FATALS[suite])))
def validate_fatal(report,suite,code,out):
 kani.require(report['tools']['kani']==kani.PIN['version'] and report['tools']['rustc']==kani.PIN['rustc_version'] and report['tools']['cbmc'].startswith(kani.PIN['cbmc_version']+' ') and report['metadata']['target']==kani.PIN['target'],'Fatal tool/target changed')
 summary=report['verification_results']['summary'];results=report['verification_results']['results']
 kani.require(code==1 and summary['status']=='completed' and summary['executed']==summary['total_harnesses']==summary['failed']==1 and summary['successful']==0 and len(results)==1 and {r['harness_id'] for r in results}==SUITES[suite] and results[0]['status']=='Failure','Fatal suite did not complete exactly')
 checks=results[0]['checks'];required=next(iter(obligations(suite).values()))
 dead=[o for o in required if o.description==inventory.normalized(json.dumps('UNEXPECTED_RETURN_AFTER_APPROVED_FAILURE'))]
 kani.require(len(dead)==1,'Missing independent no-return obligation')
 exact=[c for c in checks if inventory.check_identity(c)==dead[0]]
 kani.require(len(exact)==1 and exact[0]['status']=='Unreachable','Approved failure returned normally')
 inventory.validate(checks,required,results[0]['harness_id'],negative=True,
  unreachable={dead[0]:'The separately checked approved-failure fatal boundary must not return.'})
 for c in checks:
  kani.require(c['status'] in (('Satisfied',) if c['category']=='cover' else ('Success','Unreachable','Failure')),'Incomplete fatal safety/cover check')
 failed=[c for c in checks if c['status']=='Failure'];designated=fatal_obligation(out,suite)
 kani.require(len(failed)==1 and inventory.check_identity(failed[0])==designated and failed[0]['description'].strip('"')==FATALS[suite],'Fatal failure away from exact boundary')
 return summary
def validate_report(report,suite,code,out=None):
 if suite in FATALS:return validate_fatal(report,suite,code,out)
 manifest=tomllib.loads(MANIFEST.read_text());summary=kani.validate_report(report,'ashroot-integrity-'+suite,code,manifest=manifest)
 if suite in NEGATIVES:
  designated=[o for rows in obligations(suite).values() for o in rows if o.description==inventory.normalized(json.dumps(NEGATIVES[suite]))]
  failures=[c for row in report['verification_results']['results'] for c in row['checks'] if c['status']=='Failure']
  kani.require(len(designated)==len(failures)==1 and inventory.check_identity(failures[0])==designated[0],'Ashroot negative failed away from exact designated check')
 return summary
def run(suite):
 register();identities=run_receipt.checkout(ROOT);before=snapshot();required=obligations(suite)
 tool=kani.kani_install.capture(kani.TEMP);out=directory(suite);staged,fragments=stage(out);env=environment(out);argv=command(out,suite)
 receipt=run_receipt.write(ROOT,out,{**identities,'sources':before,'staged':staged,'binaries':tool,'sourceFragments':fragments,'scope':SCOPE,'suite':suite,'command':argv,'environment':{k:env.get(k) for k in ENV_KEYS},'inventory':{h:[o.check() for o in rows] for h,rows in required.items()}})
 def unchanged():
  receipt.verify();kani.require(snapshot()==before,'Ashroot source changed');verify_stage(out);kani.kani_install.verify(tool,kani.TEMP)
 unchanged();print('ASHROOT_INTEGRITY_RUN',suite,out,flush=True)
 with (out/'run.log').open('w') as log:child=subprocess.run(argv,cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT)
 (out/'process.json').write_text(json.dumps({'command':argv,'returncode':child.returncode})+'\n');unchanged()
 kani.validate_diagnostics((out/'run.log').read_text());summary=validate_report(json.loads((out/'result.json').read_text()),suite,child.returncode,out)
 seal=checkpoint_seal.capture(out,kind='ashroot-integrity',qualification={'suite':suite,'child_exit':child.returncode,'summary':summary})
 print('ASHROOT_INTEGRITY_PASS',suite,out,seal,flush=True);return out
def body_control():
 identities=run_receipt.checkout(ROOT);before=snapshot();out=directory('body-control');files,fragments=stage(out)
 path=out/'protocol.rs';text=path.read_text();old='Row::put(&mut state.rows, id, input, context);';kani.require(text.count(old)==1,'Source mutation anchor changed');path.write_text(text.replace(old,'let _ = (&mut state.rows, id, input, context);'));files['protocol.rs']=kani.sha(path)
 receipt=run_receipt.write(ROOT,out,{**identities,'sources':before,'staged':files,'binaries':{},'sourceFragments':fragments,'scope':SCOPE,'suite':'body-control'})
 try:verify_stage(out)
 except RuntimeError as error:
  kani.require(str(error)=='Ashroot exact specialization changed','Unrelated source-control rejection');receipt.verify();kani.require(snapshot()==before,'Body control source changed')
  seal=checkpoint_seal.capture(out,kind='ashroot-integrity',qualification={'suite':'body-control','status':'EXPECTED_CANONICAL_BODY_REJECTION'})
  print('ASHROOT_INTEGRITY_BODY_REJECTED',out,seal,flush=True);return out
 raise RuntimeError('Changed primary installation admitted')
def audit(out,expected_seal):
 register();out=Path(out);metadata=json.loads((out/'inputs.json').read_text());identities=run_receipt.checkout(ROOT)
 sealed=checkpoint_seal.verify(out,expected_seal,factory=identities['factory'],sdk=identities['sdk'],tools=metadata['binaries'])
 raw=(out/'inputs.json').read_bytes();receipt=run_receipt.Receipt(ROOT,out,raw,tuple(identities.items()),tuple(metadata['staged'].items()))
 receipt.verify();kani.require(metadata['sources']==snapshot() and metadata['sourceFragments']==canonical()[1],'Ashroot audited sources/fragments changed')
 kani.require(metadata['scope']==SCOPE,'Ashroot audited scope changed')
 suite=metadata['suite'];kani.require(sealed['kind']=='ashroot-integrity' and sealed['qualification']['suite']==suite,'Ashroot audited suite changed')
 if suite=='body-control':
  expected,_=canonical();old=b'Row::put(&mut state.rows, id, input, context);';expected['protocol.rs']=expected['protocol.rs'].replace(old,b'let _ = (&mut state.rows, id, input, context);')
  kani.require(metadata['binaries']=={} and all((out/n).read_bytes()==v for n,v in expected.items()) and sealed['qualification']=={'suite':'body-control','status':'EXPECTED_CANONICAL_BODY_REJECTION'},'Ashroot body-control artifact changed')
  kani.require(metadata['staged']=={n:digest(v) for n,v in expected.items()},'Ashroot body-control stage inventory changed')
  try:verify_stage(out)
  except RuntimeError as error:kani.require(str(error)=='Ashroot exact specialization changed','Wrong audited body refusal')
  else:raise RuntimeError('Audited changed primary installation admitted')
 else:
  verify_stage(out);kani.kani_install.verify(metadata['binaries'],kani.TEMP)
  kani.require(metadata['staged']=={n:digest(v) for n,v in canonical()[0].items()},'Ashroot audited stage inventory changed')
  kani.require(metadata['environment']=={k:environment(out).get(k) for k in ENV_KEYS} and metadata['command']==command(out,suite),'Ashroot audited canonical command/environment changed')
  kani.require(metadata['inventory']=={h:[o.check() for o in rows] for h,rows in obligations(suite).items()},'Ashroot audited obligation population changed')
  process=json.loads((out/'process.json').read_text());kani.require(type(process['returncode']) is int and process['command']==command(out,suite) and process['returncode']==sealed['qualification']['child_exit'],'Ashroot actual child command/exit changed')
  kani.validate_diagnostics((out/'run.log').read_text());summary=validate_report(json.loads((out/'result.json').read_text()),suite,process['returncode'],out)
  kani.require(sealed['qualification']=={'suite':suite,'child_exit':process['returncode'],'summary':summary},'Ashroot audited result changed')
 receipt.verify();checkpoint_seal.verify(out,expected_seal,factory=identities['factory'],sdk=identities['sdk'],tools=metadata['binaries'])
 print('ASHROOT_INTEGRITY_AUDIT_PASS',suite,out,flush=True);return sealed
def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('suite',choices=('all','audit','body-control',*SUITES),nargs='?',default='all');p.add_argument('--output',type=Path);p.add_argument('--seal-sha256');a=p.parse_args()
 with (kani.TEMP/'.ashroot-integrity.lock').open('w') as lease:
  fcntl.flock(lease,fcntl.LOCK_EX|fcntl.LOCK_NB)
  if a.suite=='audit':kani.require(a.output is not None and a.seal_sha256 is not None,'Audit needs original output and independently reviewed seal');audit(a.output,a.seal_sha256);return
  outputs=[run(s) for s in (SUITES if a.suite=='all' else (() if a.suite=='body-control' else (a.suite,)))]
  if a.suite in ('all','body-control'):outputs.append(body_control())
  if a.suite=='all':
   out=directory('cohort');(out/'cohort.json').write_text(json.dumps([{'output':str(o),'seal_sha256':kani.sha(o/checkpoint_seal.NAME)} for o in outputs],indent=2)+'\n');print('ASHROOT_INTEGRITY_COHORT',out,flush=True)
if __name__=='__main__':
 try:main()
 except (RuntimeError,ValueError,KeyError,BlockingIOError,subprocess.CalledProcessError) as e:print('Ashroot integrity refused:',e,file=sys.stderr);sys.exit(1)
