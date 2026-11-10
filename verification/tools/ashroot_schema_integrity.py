#!/usr/bin/env python3
"""Exact Ashroot rebuild/validation and compiled reverse-index producer cuts."""
import native_sdk
from pathlib import Path
import argparse,datetime,fcntl,hashlib,json,os,re,subprocess,sys,tomllib,uuid
import kani,checkpoint_seal,run_receipt,ashroot_integrity as shared,hylix_histories,ashroot_adapters as native_helpers,native_witness,stable_authority
from rust_source import complete_item
ROOT=kani.ROOT
PROOFS=ROOT/'verification/proofs/ashroot-schema-integrity'
MANIFEST=Path(__file__).with_suffix('.toml')
SOURCES={n:ROOT/'cdk-rsx/ver1/crates/cdk-rsx-ashroot/src'/n for n in ('migration.rs','index.rs','schema.rs','database.rs','lib.rs','planner.rs')}
SUITES={n:'proofs::'+h for n,h in (
 ('rebuild','actual_rebuild_exact_traversal'),('traversal','exact_lower_traversal_and_refusal'),
 ('validate','actual_rebuild_then_deferred_validation'),('late-target','actual_late_target_construction_and_lookup_refusal'),
 ('reverse','actual_compiled_reverse_dispatch'),('negative','negative_nonhead_dispatch_is_empty'))}
SUITES['negative']='controls::negative_nonhead_dispatch_is_empty'
NEGATIVE='NEGATIVE_NONHEAD_REVERSE_EDGE_OMITTED'
SCOPE=('native64 actual rebuild and validate_table, actual Unique/Foreign project/prepare/commit/reference/incoming, '
 'Cons/Nil structural folds and META, flatten_indexes/List metadata/new/forwarders, Head::incoming and complete three-table ChildList incoming fold; '
 'reversible concrete specialization to resource-free scalar Row, complete three-ID primary and three ordered indexes, '
 'sparse arbitrary u8 projection keys, two foreign targets reordered at positions2/0, child position1, source-checked inert Target.type_id erasure; '
 'explicit executable exact traversal/immutable backend/read/parent lookup/ordered pair laws; '
 'no physical engine/RowStorage implementation/owning transform/Store construction or publication theorem, '
 'no arbitrary cardinality/custom Definition/policy capture/full ChildList lifecycle or planner/IC rollback/Wasm theorem; unwind4')
PREFIX='ashroot-schema-integrity-'
def require(ok,msg):kani.require(ok,'Ashroot schema integrity: '+msg)
def digest(b):return hashlib.sha256(b.encode() if isinstance(b,str) else b).hexdigest()
def inputs():
 return [*sorted((ROOT/'cdk-rsx/ver1/crates/cdk-rsx-ashroot/src').rglob('*.rs')),*[p for p in (ROOT/'verification/tools').rglob('*') if p.suffix in ('.py','.toml','.patch','.nix') and p.is_file()],*sorted((ROOT/'tests/verification').glob('*.py')),*sorted(p for p in PROOFS.rglob('*') if p.is_file())]
def snapshot():return {str(p.relative_to(ROOT)):kani.sha(p) for p in inputs()}
def manifest():
 data=tomllib.loads(MANIFEST.read_text());physical={str(p.relative_to(ROOT/'verification/proofs')):p for p in PROOFS.rglob('*') if p.is_file() or p.is_symlink()}
 require(set(physical)==set(data['files']),'physical authored proof inventory differs')
 for n,p in physical.items():
  require(run_receipt.regular(p) and all(not x.is_symlink() for x in p.parents) and kani.sha(p)==data['files'][n],'authored support pin differs: '+n)
  require(not re.search(r'\bkani\s*::\s*(?:assume|stub|stub_verified|requires|ensures|modifies)\b',p.read_text()),'unchecked assumption or contract instrumentation')
 return data

def canonical():
 source={n:p.read_text() for n,p in SOURCES.items()};fragments={};ledger=[]
 def select(name,text,marker):
  value=complete_item(text,marker);fragments[name]=digest(value);return value
 def spec(name,text,changes):
  original=text
  for old,new in changes:
   require(old in text,'specialization anchor missing: '+name+': '+old)
   parts=text.split(old);positions=[];cursor=len(parts[0]);out=parts[0]
   for part in parts[1:]:positions.append(cursor);out+=new+part;cursor+=len(new)+len(part)
   recovered=out
   for position in reversed(positions):
    require(recovered[position:position+len(new)]==new,'inverse specialization span differs');recovered=recovered[:position]+old+recovered[position+len(new):]
   require(recovered==text,'inverse specialization lost original source')
   ledger.append({'fragment':name,'old':old,'new':new,'occurrences':len(positions)});text=out
  require(original,'empty source fragment');return text
 index=source['index.rs'];lib=source['lib.rs'];schema=source['schema.rs'];mig=source['migration.rs'];db=source['database.rs']
 context='mod cdk_rsx_store {#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Error{}}\npub type Result<T>=core::result::Result<T,Error>;\n'
 for marker in ('pub enum Error {','pub enum DeleteRule {','pub struct RowId<K> {','pub struct Limits {'):context+=shared.declaration(lib,marker)+'\n'
 context+=shared.declaration(source['planner.rs'],'pub struct Dependent<K> {')+'\n'
 context+=spec('Target type-identity erasure',shared.declaration(index,'pub struct Target {'),[('    pub type_id: TypeId,\n','')])+'\n'+shared.declaration(index,'pub struct IndexMeta {')+'\n'
 context+=select('MetaNode',schema,"pub enum MetaNode<T: 'static>")+'\n'
 context+=select('ValidationBudget',mig,'pub struct ValidationBudget {')+'\n'
 generated=shared.declaration(index,'pub struct Change<K> {')+'\n'+select('Change::changed',index,'impl<K: Copy + Eq> Change<K> {')+'\n'
 generated+=spec('project',select('project',index,'fn project<S: TableSpec, P: Projection<S>>'),[('fn project<S: TableSpec, P: Projection<S>>','fn project<P: Projection>'),('S::Row','Row'),('P::Key','u8')])+'\n'
 generated+=spec('apply',select('apply',index,'fn apply<K: Key, I: PrimaryKey>'),[('fn apply<K: Key, I: PrimaryKey>','fn apply'),('impl OrderedStorage<K, I>','Ordered'),('id: I','id: u8'),('Change<K>','Change<u8>')])+'\n'
 ordered=shared.unique_macro(index);fragments['ordered macro']=digest(ordered)
 definition=select('Definition',index,'pub unsafe trait Definition<S: TableSpec>')
 foreign=select('Foreign impl',index,'unsafe impl<S, P, T, R> Definition<S> for Foreign<P, T, R>')
 for name,impl,projector,target,rule,pos in (('Unique',ordered,'Score',None,None,'ScorePosition'),('CountryForeign',foreign,'Country','CountryTable','Cascade','CountryPosition'),('OrganizationForeign',foreign,'Organization','OrganizationTable','Restrict','OrganizationPosition')):
  generated+='impl '+name+' {\n'
  if target is None:
   target_const='const TARGET: Option<Target> = None;';require(target_const in definition,'default target changed');generated+=target_const+'\n'
  else:
   target_const=foreign[foreign.index('const TARGET:'):foreign.index('    fn new()')].strip();fragments[name+'::TARGET']=digest(target_const)
   generated+=spec(name+'::TARGET',target_const,[('        type_id: TypeId::of::<T>(),\n',''),('T::Position::INDEX','2' if target=='CountryTable' else '0'),('R::RULE','DeleteRule::'+rule)])+'\n'
  for method in ('new','prepare','commit','incoming','reference'):
   origin=definition if target is None and method in ('incoming','reference') else impl
   marker='fn '+method+'('
   text=select(name+'::'+method,origin,marker)
   changes=[(a,b) for a,b in [('Self::Storage','Ordered'),('Self::Delta','Change<u8>'),('S::Key','u8'),('S::Row','Row'),('project::<S, P>','project::<'+projector+'>'),('P::project',projector+'::project'),('$unique','true'),('P::Position::INDEX',pos+'::INDEX'),('T::Position::INDEX','2' if target=='CountryTable' else '0'),('R::RULE','DeleteRule::'+str(rule))] if a in text]
   generated+=spec(name+'::'+method,text,changes)+'\n'
  generated+='}\n'
 nil=select('Nil impl',index,'impl<S: TableSpec> IndexChain<S> for Nil {')
 cons=select('Cons impl',index,'impl<S, H, T> IndexChain<S> for Cons<H, T>')
 generated+='impl Nil {const LEN:usize=0;const META:&\'static MetaNode<IndexMeta>=&MetaNode::Nil;\n'
 require('const LEN: usize = 0;' in nil and "const META: &'static MetaNode<IndexMeta> = &MetaNode::Nil;" in nil,'Nil compile metadata changed')
 for method in ('new','prepare','commit','incoming','visit_references'):
  text=select('Nil::'+method,nil,'fn '+method+'(');generated+=spec('Nil::'+method,text,[(a,b) for a,b in [('S::Key','u8'),('S::Row','Row')] if a in text])+'\n'
 generated+='}\n'
 for name,head,tail,state,delta,pos in [('OrganizationTail','OrganizationForeign','Nil','(Ordered,())','(Change<u8>,())','OrganizationPosition'),('CountryTail','CountryForeign','OrganizationTail','(Ordered,(Ordered,()))','(Change<u8>,(Change<u8>,()))','CountryPosition'),('Chain','Unique','CountryTail','IndexState','Delta','ScorePosition')]:
  generated+='impl '+name+' {\n'
  line=next(line.strip() for line in cons.splitlines() if 'const LEN:' in line);fragments[name+'::LEN']=digest(line)
  generated+=spec(name+'::LEN',line,[('T::',tail+'::')])+'\n'
  meta=select(name+'::META',cons,"const META: &'static MetaNode<IndexMeta>")+';'
  generated+=spec(name+'::META',meta,[('H::Position::INDEX',pos+'::INDEX'),('H::TARGET',head+'::TARGET'),('T::META',tail+'::META')])+'\n'
  for method in ('new','prepare','commit','incoming','visit_references'):
   text=select(name+'::'+method,cons,'fn '+method+'(')
   changes=[(a,b) for a,b in [('Self::State',state),('Self::Delta',delta),('S::Key','u8'),('S::Row','Row'),('H::',head+'::'),('T::',tail+'::')] if a in text]
   generated+=spec(name+'::'+method,text,changes)+'\n'
  generated+='}\n'
 generated+=select('flatten_indexes',index,'const fn flatten_indexes<const N: usize>')+'\n'
 listing=select('Indexes List impl',index,'impl<S: TableSpec, L: IndexChain<S>, const N: usize> Indexes<S> for List<L, N>')
 metadata=next(line.strip() for line in listing.splitlines() if 'const METADATA:' in line);fragments['List::METADATA']=digest(metadata)
 generated+='impl Indexes {\n'+spec('List::METADATA',metadata,[('L::META','Chain::META'),('::<N>','::<3>')])+'\n'
 for method in ('new','prepare','commit','incoming','visit_references'):
  text=select('List::'+method,listing,'fn '+method+'(')
  changes=[(a,b) for a,b in [('Self::State','IndexState'),('Self::Delta','Delta'),('S::Key','u8'),('S::Row','Row'),('L::','Chain::'),(' == N',' == 3')] if a in text]
  generated+=spec('List::'+method,text,changes)+'\n'
 generated+='}\n'
 rebuild=select('rebuild',mig,'fn rebuild<S: TableSpec>(')
 rebuild=spec('rebuild',rebuild,[('fn rebuild<S: TableSpec>','fn rebuild'),('<S::Row as RowStorage<S::Backend>>::Rows<S::Key>','Rows'),('State<S>','State'),('State::<S>','State'),('S::Row::len::<S::Key>','Row::len'),('S::Row::visit_rows::<S::Key>','Row::visit_rows'),('S::validate','validate'),('S::Indexes::','Indexes::')])
 validation=select('validate_table',mig,'fn validate_table<D, S, W>(');opening=validation.index('{');old=validation[:opening]
 header="fn validate_table(reference:Reference<'_>,all:&Handles,access:&impl Access,context:&mut Context<'_>,budget:&mut ValidationBudget)->Result<()>\n"
 validation=spec('validate_table',validation,[(old,header),('S::Backend::','Backend::'),('S::Row::','Row::'),('S::Indexes::','Indexes::'),('W::exists','All::exists')])
 head=select('Head impl',db,'impl<S: TableSpec> Head<S> {');incoming=select('Head::incoming',head,'fn incoming<A: Access>(')
 incoming=spec('Head::incoming',incoming,[('TableReference<S>',"Reference<'_>"),('S::Key','u8'),('S::Indexes::','Indexes::'),('S::Backend::','Backend::'),('S::Position::INDEX','TABLE')])
 require('.type_id' not in validation+incoming,'erased type identity read by selected runtime consumer')
 protocol=rebuild+'\n'+validation+'\nimpl Head {\n'+incoming+'\n}\n'
 # Complete actual ChildList fold for a compiled three-table group: the two
 # parent tables declare no indexes, and the middle table declares all three.
 empty=spec('EmptyHead::incoming',select('EmptyHead::incoming',head,'fn incoming<A: Access>('),[('TableReference<S>',"&EmptyState"),('S::Key','u8'),('S::Indexes::','NoIndexes::'),('S::Backend::','Backend::'),('S::Position::INDEX','P')])
 protocol+='impl<const P:usize> EmptyHead<P> {\n'+empty+'\n}\n'
 end=select('End impl',db,'impl<D: DatabaseSpec> ChildList<D> for End {')
 protocol+='impl End {\n'+spec('End::incoming',select('End::incoming',end,'fn incoming<A: Access>('),[('D::Key','u8')])+'\n}\n'
 child=select('ChildFields impl',db,'impl<D, M, T> ChildList<D> for ChildFields<M, T>')
 for name,headname,tail,handles in [('Last','EmptyHead::<2>','End',"LastHandles<'_>"),('Middle','Head','Last',"MiddleHandles<'_>"),('Children','EmptyHead::<0>','Middle',"ChildHandles<'_>")]:
  code=select(name+'::incoming',child,'fn incoming<A: Access>(')
  protocol+='impl '+name+' {\n'+spec(name+'::incoming',code,[('Self::Handles',handles),('D::Key','u8'),('Head::<M::Schema>',headname),('T::',tail+'::')])+'\n}\n'
 generated+='impl NoIndexes {\n'+spec('Empty List::METADATA',metadata,[('L::META','Nil::META'),('::<N>','::<0>')])+'\n'
 text=select('Empty List::incoming',listing,'fn incoming(')
 generated+=spec('Empty List::incoming',text,[('Self::State','()'),('S::Key','u8'),('L::','Nil::')])+'\n}\n'
 main='#![allow(dead_code,unexpected_cfgs,unused_imports)]\ninclude!("context.rs");\ninclude!('+json.dumps(str(PROOFS/'contracts.rs'))+');\ninclude!("index.rs");\ninclude!("protocol.rs");\n#[cfg(kani)] mod proofs {include!('+json.dumps(str(PROOFS/'proofs.rs'))+');}\n#[cfg(kani)] mod negative {include!('+json.dumps(str(PROOFS/'negative.rs'))+');}\nfn main(){}\n'
 # Both source files are included in distinct modules; keep public harness IDs stable.
 main=main.replace('mod negative {','mod controls {')
 files={'main.rs':main.encode(),'context.rs':context.encode(),'index.rs':generated.encode(),'protocol.rs':protocol.encode(),'specialization.json':(json.dumps(ledger,indent=2)+'\n').encode()}
 for n,text in source.items():files['original/'+n]=text.encode()
 return files,fragments

def stage(out):
 files,fragments=canonical()
 for n,b in files.items():p=out/n;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(b)
 return {n:digest(b) for n,b in files.items()},fragments

def verify_stage(out):
 files,_=canonical();native_helpers.physical_stage(out,files);native_helpers.configuration(out,kani.TEMP/'ashroot-schema-integrity-cargo-home');native_helpers.configuration(ROOT,kani.TEMP/'ashroot-schema-integrity-cargo-home');require(all(run_receipt.regular(out/n) and all(not p.is_symlink() for p in (out/n).parents) and (out/n).read_bytes()==b for n,b in files.items()),'canonical exact-source specialization differs')
def register():
 for suite,name in SUITES.items():kani.EXPECTED_HARNESSES[PREFIX+suite]={name}
 kani.NEGATIVE_CONTROLS[PREFIX+'negative']=NEGATIVE

def obligations(suite):return kani.kani_obligations.required(PREFIX+suite,{SUITES[suite]},manifest=manifest())
def environment(out):
 env,settings=hylix_histories.proof_environment(out);env['CARGO_HOME']=str(kani.TEMP/'ashroot-schema-integrity-cargo-home');env['CARGO_NET_OFFLINE']='true';return env

def command(out,suite):return list(map(str,[kani.LAUNCHER/'kani',out/'main.rs','--target-dir',out/'target','-Z','unstable-options','--harness-timeout','90s','--exact','--export-json',out/'result.json','--harness',SUITES[suite]]))
def directory(label):
 out=kani.TEMP/(PREFIX+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')+'-'+label+'-'+uuid.uuid4().hex[:8]);out.mkdir();return out

def validate(report,suite,code):
 result=kani.validate_report(report,PREFIX+suite,code,manifest=manifest())
 if suite=='negative':
  expected=[o for rows in obligations(suite).values() for o in rows if o.description==kani.kani_obligations.normalized(json.dumps(NEGATIVE))]
  failures=[c for row in report['verification_results']['results'] for c in row['checks'] if c['status']=='Failure']
  require(len(expected)==len(failures)==1 and kani.kani_obligations.check_identity(failures[0])==expected[0],'negative failed away from exact authored assertion')
 return result

def run(suite):
 register();identity=run_receipt.checkout(ROOT);before=snapshot();required=obligations(suite);tools=kani.kani_install.capture(kani.TEMP)
 out=directory(suite);(out/'temp').mkdir();staged,fragments=stage(out);env=environment(out);argv=command(out,suite)
 receipt=run_receipt.write(ROOT,out,{**identity,'sources':before,'staged':staged,'binaries':tools,'sourceFragments':fragments,'scope':SCOPE,'suite':suite,'cwd':str(ROOT),'target':kani.PIN['target'],'harness_timeout_seconds':90,'outer_timeout_seconds':180,'manifest_sha256':kani.sha(MANIFEST),'command':argv,'environment':env,'inventory':{h:[o.check() for o in rows] for h,rows in required.items()}})
 def unchanged():
  receipt.verify();manifest();require(snapshot()==before,'authored source changed');verify_stage(out);kani.kani_install.verify(tools,kani.TEMP)
 unchanged();print('SCHEMA_RUN',suite,out,flush=True)
 code,capped=native_helpers.execute(out,'run',argv,env,180,ROOT);unchanged();native_helpers.process_record(out,'run',argv,env,180,ROOT,code=code)
 kani.validate_diagnostics((out/'run.log').read_text());summary=validate(json.loads((out/'result.json').read_text()),suite,code)
 seal=checkpoint_seal.capture(out,kind=PREFIX+'kani',qualification={'suite':suite,'exit':code,'summary':summary})
 print('SCHEMA_PASS',suite,out,seal,flush=True);return out,seal

def body_control():
 identity=run_receipt.checkout(ROOT);before=snapshot();manifest();out=directory('body-control');staged,fragments=stage(out)
 p=out/'index.rs';old=b'index - 1';new=b'index';require(p.read_bytes().count(old)==3,'recursive dispatch guard anchor changed');p.write_bytes(p.read_bytes().replace(old,new));staged['index.rs']=kani.sha(p)
 receipt=run_receipt.write(ROOT,out,{**identity,'sources':before,'staged':staged,'binaries':{},'sourceFragments':fragments,'scope':SCOPE,'suite':'body-control','cwd':str(ROOT)})
 try:verify_stage(out)
 except RuntimeError as error:require(str(error)=='Ashroot schema integrity: canonical exact-source specialization differs','unrelated source-control refusal')
 else:raise RuntimeError('changed recursive dispatch admitted')
 receipt.verify();require(snapshot()==before,'source control authored inputs changed')
 seal=checkpoint_seal.capture(out,kind=PREFIX+'control',qualification={'suite':'body-control','status':'EXPECTED_REJECTION'});print('SCHEMA_BODY_REJECTED',out,seal,flush=True);return out,seal

def audit(out,seal):
 register();out=Path(out).resolve();data=json.loads((out/'inputs.json').read_text());identity=run_receipt.checkout(ROOT)
 record=checkpoint_seal.verify(out,seal,factory=identity['factory'],sdk=identity['sdk'],tools=data['binaries'])
 if record['kind']==PREFIX+'native':
  require(data['sources']==native_snapshot() and record['qualification']=={'cases':len(NATIVE_CASES)},'native source/result changed')
  require(record['external']==validate_native(data,out),'native sealed external closure differs')
  checkpoint_seal.verify(out,seal,factory=identity['factory'],sdk=identity['sdk'],tools=data['binaries']);print('SCHEMA_AUDIT_PASS native',out,flush=True);return record
 receipt=run_receipt.Receipt(ROOT,out,(out/'inputs.json').read_bytes(),tuple(identity.items()),tuple(data['staged'].items()));receipt.verify();manifest()
 require(data['sources']==snapshot() and data['scope']==SCOPE and data['sourceFragments']==canonical()[1] and data['cwd']==str(ROOT),'audited source/scope changed')
 suite=data['suite'];files,_=canonical()
 if suite=='body-control':
  files['index.rs']=files['index.rs'].replace(b'index - 1',b'index')
  require(data['binaries']=={} and record['kind']==PREFIX+'control' and record['qualification']=={'suite':suite,'status':'EXPECTED_REJECTION'},'source control qualification differs')
  require(all(run_receipt.regular(out/n) and (out/n).read_bytes()==b for n,b in files.items()),'source control canonical mutation differs')
  try:verify_stage(out)
  except RuntimeError as error:require(str(error)=='Ashroot schema integrity: canonical exact-source specialization differs','unrelated audited source rejection')
  else:raise RuntimeError('audited changed recursive dispatch admitted')
 else:
  verify_stage(out);kani.kani_install.verify(data['binaries'],kani.TEMP)
  require(data['environment']==environment(out) and data['command']==command(out,suite) and data['target']==kani.PIN['target'] and data['manifest_sha256']==kani.sha(MANIFEST) and data['harness_timeout_seconds']==90 and data['outer_timeout_seconds']==180,'audited command/settings changed')
  require(data['inventory']=={h:[o.check() for o in rows] for h,rows in obligations(suite).items()},'audited obligations changed')
  code=record['qualification']['exit'];native_helpers.process_record(out,'run',command(out,suite),environment(out),180,ROOT,code=code)
  kani.validate_diagnostics((out/'run.log').read_text());summary=validate(json.loads((out/'result.json').read_text()),suite,code)
  require(record['kind']==PREFIX+'kani' and record['qualification']=={'suite':suite,'exit':code,'summary':summary},'audited result differs')
 require(data['staged']=={n:digest(b) for n,b in files.items()},'audited complete stage population differs');receipt.verify();checkpoint_seal.verify(out,seal,factory=identity['factory'],sdk=identity['sdk'],tools=data['binaries'])
 print('SCHEMA_AUDIT_PASS',suite,out,flush=True);return record


# Reuse admitted process/environment/physical-source and dependency helpers;
# this component owns the exact migration test population and audit declaration.
NATIVE_CASES=(
 'reindex_moves_noncloneable_primary_allocations_and_rebuilds_all_reverse_indexes',
 'changed_present_and_sparse_foreign_facts_validate_against_complete_target',
 'zero_or_double_sink_write_and_late_unique_conflict_are_traps_not_partial_success',
 'reorder_add_seed_change_relations_and_move_native_fields_in_one_upgrade',
 'added_nonnullable_relationship_requires_seeded_target_before_publication',
 'dropped_tables_retire_and_removed_relationships_do_not_validate_old_targets')
NATIVE_SCOPE=('Six actual full native Nyxus Ashroot migration cases, including retained noncloneable payloads, '
 'all rebuilt reverse indexes, changed/sparse/missing foreign parents, zero/double sink and late unique traps, '
 'reordered/added/seeded/removed tables and relationships followed by actual Restrict/removal. '
 'Finite executable complement, not a formal physical backend/IC rollback theorem.')
ASH=ROOT/'cdk-rsx/ver1/crates/cdk-rsx-ashroot'
def native_snapshot():
 paths=inputs()+[ROOT/'tools/env.sh',ROOT/'cdk-rsx/ver1/tools/env.sh']
 for repo,prefix in ((ROOT,'cdk-rsx/ver1/crates/cdk-rsx-ashroot'),(ROOT/'cdk-rsx','ver1')):paths += [repo/n for n in kani.git(repo,'ls-files',prefix).splitlines()]
 return {str(p.relative_to(ROOT)):kani.sha(p) for p in dict.fromkeys(paths)}
def native_commands(cargo):
 base=['--manifest-path',str(ASH/'Cargo.toml'),'--locked','--offline']
 return {'version':[str(cargo),'--version'],'metadata':[str(cargo),'metadata',*base,'--format-version','1'],
  'build':[str(cargo),'test',*base,'--package','cdk-rsx-ashroot','--target',kani.PIN['target'],'--all-features','--no-run','--message-format=json','--test','migrations']}
def native_artifact(out):
 rows=[json.loads(line) for line in (out/'build.stdout').read_text().splitlines()]
 found=[r for r in rows if r.get('reason')=='compiler-artifact' and r.get('executable') and r.get('manifest_path')==str(ASH/'Cargo.toml') and r['target']['name']=='migrations' and r['target']['src_path']==str(ASH/'tests/migrations.rs') and r['target']['kind']==['test'] and r['profile']['test'] is True]
 require(len(found)==1,'native exact migrations artifact missing');p=Path(found[0]['executable']);base=out/'target'/kani.PIN['target']/'debug/build/cdk-rsx-ashroot'
 require(p.is_relative_to(base),'native artifact leaves owned target');parts=p.relative_to(base).parts
 require(len(parts)==3 and re.fullmatch('[0-9a-f]{16}',parts[0]) and parts[1]=='out' and parts[2]=='migrations-'+parts[0],'native content-fingerprint layout differs');return p
@native_helpers.controlled
def validate_native(data,out):
 manifest();compiler=native_witness.compiler_identity();cargo=Path(compiler['path']).with_name('cargo');env,imports,sysroot=native_helpers.native_environment(out,Path(compiler['path']));commands=native_commands(cargo)
 require(data['binaries']=={'compiler':compiler,'cargo':{'path':str(cargo),'sha256':native_witness.executable_hash(cargo)}} and data['scope']==NATIVE_SCOPE and data['cwd']==str(ASH) and data['target']==kani.PIN['target'] and data['environment']==env and data['helper_environment']==native_helpers.BASE and data['commands']==commands and data['imports']==imports and data['sysroot']==sysroot and data['provisioned']==native_helpers.physical_native() and data['budgets']=={'version':30,'metadata':120,'build':180,'case':30} and data['tests']==list(NATIVE_CASES),'native canonical declaration differs')
 require(data['staged']=={'native-tests.json':kani.sha(out/'native-tests.json')} and json.loads((out/'native-tests.json').read_text())==list(NATIVE_CASES),'native test stage differs');native_helpers.physical_stage(out,{'native-tests.json':b''},True)
 for label,cap in (('version',30),('metadata',120),('build',180)):native_helpers.process_record(out,label,commands[label],env,cap,ASH)
 artifact=native_artifact(out);deps=native_sdk.dependency_snapshot(json.loads((out/'metadata.stdout').read_text()),ASH)
 expected={'artifact':{'path':str(artifact.relative_to(out)),'sha256':native_witness.executable_hash(artifact)},'dependencies':deps}
 require(json.loads((out/'native.json').read_text())==expected,'native exact artifact/dependency closure differs')
 for i,name in enumerate(NATIVE_CASES):native_helpers.process_record(out,'case-'+str(i),[str(artifact),'--exact',name],env,30,ASH);native_helpers.native_case(out,i,name)
 return {**deps,**imports,**sysroot,compiler['path']:compiler['sha256'],str(cargo):data['binaries']['cargo']['sha256']}
@native_helpers.controlled
def native():
 identity=run_receipt.checkout(ROOT);manifest();before=native_snapshot();provision=native_helpers.physical_native();compiler=native_witness.compiler_identity();cargo=Path(compiler['path']).with_name('cargo');out=directory('native');(out/'temp').mkdir()
 (out/'native-tests.json').write_text(json.dumps(NATIVE_CASES,indent=2)+'\n');env,imports,sysroot=native_helpers.native_environment(out,Path(compiler['path']));commands=native_commands(cargo);tools={'compiler':compiler,'cargo':{'path':str(cargo),'sha256':native_witness.executable_hash(cargo)}}
 data={**identity,'sources':before,'staged':{'native-tests.json':kani.sha(out/'native-tests.json')},'binaries':tools,'scope':NATIVE_SCOPE,'cwd':str(ASH),'target':kani.PIN['target'],'environment':env,'helper_environment':dict(native_helpers.BASE),'commands':commands,'imports':imports,'sysroot':sysroot,'provisioned':provision,'budgets':{'version':30,'metadata':120,'build':180,'case':30},'tests':list(NATIVE_CASES)}
 receipt=run_receipt.write(ROOT,out,data);external={**imports,**sysroot,compiler['path']:compiler['sha256'],str(cargo):tools['cargo']['sha256']}
 def unchanged():
  receipt.verify();manifest();require(native_snapshot()==before and native_helpers.physical_native()==provision,'native authored/provisioned inputs changed');native_helpers.physical_stage(out,{'native-tests.json':b''},True)
  require(all(run_receipt.regular(Path(p)) and kani.sha(Path(p))==v for p,v in external.items()),'native external input changed')
 print('SCHEMA_NATIVE',out,flush=True);unchanged()
 for label,cap in (('version',30),('metadata',120),('build',180)):
  native_helpers.execute(out,label,commands[label],env,cap,ASH);unchanged();native_helpers.process_record(out,label,commands[label],env,cap,ASH)
  if label=='metadata':external.update(native_sdk.dependency_snapshot(json.loads((out/'metadata.stdout').read_text()),ASH))
 artifact=native_artifact(out)
 for i,name in enumerate(NATIVE_CASES):
  argv=[str(artifact),'--exact',name];native_helpers.execute(out,'case-'+str(i),argv,env,30,ASH);unchanged();native_helpers.process_record(out,'case-'+str(i),argv,env,30,ASH);native_helpers.native_case(out,i,name)
 (out/'native.json').write_text(json.dumps({'artifact':{'path':str(artifact.relative_to(out)),'sha256':native_witness.executable_hash(artifact)},'dependencies':native_sdk.dependency_snapshot(json.loads((out/'metadata.stdout').read_text()),ASH)},indent=2)+'\n')
 require(validate_native(data,out)==external,'native reconstructed external closure differs');unchanged()
 seal=checkpoint_seal.capture(out,kind=PREFIX+'native',qualification={'cases':len(NATIVE_CASES)},external=external);print('SCHEMA_NATIVE_PASS',out,seal,flush=True);return out,seal

def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('suite',choices=('all','audit','native','body-control',*SUITES),nargs='?',default='all');p.add_argument('--output',type=Path);p.add_argument('--seal-sha256');a=p.parse_args()
 with (kani.TEMP/'.ashroot-schema-integrity.lock').open('w') as lease:
  fcntl.flock(lease,fcntl.LOCK_EX|fcntl.LOCK_NB)
  if a.suite=='audit':require(a.output is not None and a.seal_sha256 is not None,'audit needs original output and reviewed seal');audit(a.output,a.seal_sha256);return
  if a.suite=='native':native();return
  outputs=[run(s) for s in (SUITES if a.suite=='all' else (() if a.suite=='body-control' else (a.suite,)))]
  if a.suite in ('all','body-control'):outputs.append(body_control())
  if a.suite=='all':outputs.append(native())
  if a.suite=='all':
   out=directory('cohort');path=out/'map.json';path.write_text(json.dumps({'checkout':run_receipt.checkout(ROOT),'runs':[{'output':str(o),'seal_sha256':s} for o,s in outputs]},indent=2)+'\n');print('SCHEMA_MAP',path,kani.sha(path),flush=True)
if __name__=='__main__':
 try:main()
 except (RuntimeError,ValueError,KeyError,BlockingIOError,subprocess.CalledProcessError) as error:print('Ashroot schema integrity refused:',error,file=sys.stderr);sys.exit(1)
