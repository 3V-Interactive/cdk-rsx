#!/usr/bin/env python3
"""Actual borrowed recode/reindex/FK callbacks over owning stable row carriers."""
from pathlib import Path
import argparse,datetime,fcntl,hashlib,json,re,subprocess,sys,tomllib,uuid
import ashroot_stable_rows as stable
import ashroot_schema_integrity as schema
import checkpoint_seal,kani,run_receipt,native_witness,recorded_process,proof_admission
from rust_source import complete_item
ROOT=kani.ROOT
PROOFS=ROOT/'verification/proofs/ashroot-rebuild-owner'
PIN=Path(__file__).with_suffix('.toml')
SUITES={'join':'actual_rebuild_owned_carrier_join','negative':'negative_rebuild_keeps_displaced_owner_alive'}
NEGATIVE='NEGATIVE_REBUILD_OWNER_DISPLACED_SURVIVES_HANDOFF'
SCOPE=('native64; actual stable edit_with/put owning handoff, complete actual rebuild/validate_table; '
 'actual stable edit_with/get/put/len/visit_rows/retire_rows, Hylix Owners/Owned/ContextLoan/provider/TLS; '
 'one actual primary identity in an exclusive two-key owner-map/range, three exact finite ordered indexes, '
 'fresh displaced and target independent Box-byte allocations plus an exterior actual Box; no preceding Recode history is formally derived, '
 'not a moved-field theorem; exact typed snapshots/traversal/codec/ordered/backend/parent lookup are explicit executable lower laws; '
 'actual source callback/recursive-index dispatch under checked concrete specialization and inert TypeId erasure; '
 'no packed Map/Arena/physical codec or allocator/Store/whole DB/planner/custom projections/ABI/Wasm/IC rollback theorem; '
 'ordinary checks, unwind4, harness90s; one synchronous DTS upgrade')
BASE={'PATH':'/run/current-system/sw/bin:/usr/bin:/bin','LANG':'C','LC_ALL':'C','TZ':'UTC',
 'RUSTUP_AUTO_INSTALL':'0','PYTHONDONTWRITEBYTECODE':'1','GIT_CONFIG_NOSYSTEM':'1','GIT_CONFIG_GLOBAL':'/dev/null'}
def require(ok,msg):kani.require(ok,'Ashroot rebuild owner: '+msg)
def digest(b):return hashlib.sha256(b.encode() if isinstance(b,str) else b).hexdigest()
def pin():return tomllib.loads(PIN.read_text())
def app_names(text):
 require(not re.search(r'\bApp(?:Error|Result)\b',text),'app namespace already present')
 out=re.sub(r'\bError\b','AppError',re.sub(r'\bResult\b','AppResult',text))
 require(re.sub(r'\bAppError\b','Error',re.sub(r'\bAppResult\b','Result',out))==text,'app namespace inverse differs')
 return out

def canonical():
 source,oldfragments=stable.context();old='\n#[derive(Clone,Copy,Debug,PartialEq,Eq)]enum AppError{DuplicatePrimary,MissingRow,Resource}\n'
 require(source.count(old)==1,'old fixture app enum anchor differs');source=source.replace(old,'\n')
 selected,fragments=schema.canonical();ctx=selected['context.rs'].decode()
 alias='pub type Result<T>=core::result::Result<T,Error>;\n'
 require(ctx.count(alias)==1,'schema result alias differs');source+='\n'+app_names(ctx.replace(alias,''))+'\n'
 source+='include!('+json.dumps(str(PROOFS/'contracts.rs'))+');\n'
 ledger=[]
 def rewrite(label,text,pairs):
  original=text
  for old,new in pairs:
   require(old in text,'specialization anchor missing '+label+': '+old)
   pieces=text.split(old);positions=[];out=pieces[0];cursor=len(pieces[0])
   for piece in pieces[1:]:positions.append(cursor);out+=new+piece;cursor+=len(new)+len(piece)
   back=out
   for pos in reversed(positions):
    require(back[pos:pos+len(new)]==new,'inverse span changed');back=back[:pos]+old+back[pos+len(new):]
   require(back==text,'inverse specialization differs');ledger.append([label,old,new,len(positions)]);text=out
  fragments[label]=digest(original);return text
 index=stable.ASH.joinpath('src/index.rs').read_text();migration=stable.ASH.joinpath('src/migration.rs').read_text()
 imp=complete_item(stable.STABLE.read_text(),'impl<R: HylixValue> RowStorage<Hylix> for R {')
 methods=[]
 for name in ('candidate','new','len','visit_rows','retire_rows'):
  original=complete_item(imp,'    fn '+name)
  pairs=[(a,b) for a,b in [('Self::Rows<I>','StableRows'),("Self::Input<'s>","ownership::Owned<'s,Self>"),('<I: PrimaryKey>',''),('Bound<I>','Bound<u8>'),('Option<I>','Option<u8>'),('FnMut(I,','FnMut(u8,'),('Map::new()','OwnerMap::new()')] if a in original]
  methods.append(app_names(rewrite('stable::'+name,original,pairs)))
 source+='\nimpl Row{\n'+'\n'.join(methods)+'\n}\n'
 for name in ('empty_bounds','key_bounds'):
  original=complete_item(stable.BACKEND.read_text(),'pub(crate) fn '+name)
  source+=rewrite(name,original,[('<K: Key>','<K: Ord+Copy>')] if name=='key_bounds' else [])+'\n'
 source+=app_names(selected['index.rs'].decode())+'\n'
 # Add actual clear folds, omitted from the earlier schema producer cut.
 nil=complete_item(index,'impl<S: TableSpec> IndexChain<S> for Nil {')
 cons=complete_item(index,'impl<S, H, T> IndexChain<S> for Cons<H, T>')
 listing=complete_item(index,'impl<S: TableSpec, L: IndexChain<S>, const N: usize> Indexes<S> for List<L, N>')
 foreign=complete_item(index,'unsafe impl<S, P, T, R> Definition<S> for Foreign<P, T, R>')
 unique=schema.shared.unique_macro(index)
 for name,body,pairs in [('Unique',unique,[('Self::Storage','Ordered')]),('CountryForeign',foreign,[('Self::Storage','Ordered')]),('OrganizationForeign',foreign,[('Self::Storage','Ordered')]),('Nil',nil,[]),('OrganizationTail',cons,[('Self::State','(Ordered,())'),('H::','OrganizationForeign::'),('T::','Nil::')]),('CountryTail',cons,[('Self::State','(Ordered,(Ordered,()))'),('H::','CountryForeign::'),('T::','OrganizationTail::')]),('Chain',cons,[('Self::State','IndexState'),('H::','Unique::'),('T::','CountryTail::')]),('Indexes',listing,[('Self::State','IndexState'),('L::','Chain::')])]:
  method=complete_item(body,'fn clear(')
  source+='impl '+name+'{'+app_names(rewrite(name+'::clear',method,[(a,b) for a,b in pairs if a in method]))+'}\n'
 protocol=selected['protocol.rs'].decode()
 for name in ('rebuild','validate_table'):
  source+=app_names(complete_item(protocol,'fn '+name+'('))+'\n'
 sink=complete_item(migration,"impl<S: TableSpec> Sink<'_, '_, S>")
 method=complete_item(sink,'pub fn store<')
 source+="impl Sink<'_,'_>{"+app_names(rewrite('Sink::store',method,[("Input<'s, S>","ownership::Owned<'s,Row>"),('S::Row::','Row::'),('S::validate','validate'),('S::Indexes::','Indexes::')]))+'}\n'
 for name,marker,header in [('Recode','impl<O, N, F> Mapper<O, N> for Recode<F>',"impl<F> Recode<F> where F:for<'a,'r> FnMut(&Row,&mut Sink<'a,'r>)->AppResult<()>"),('Reindex','impl<O, N> Mapper<O, N> for Reindex','impl Reindex')]:
  original=complete_item(complete_item(migration,marker),'    fn run(')
  pairs=[(a,b) for a,b in [('State<O>','State'),('State<N>','State'),('State::<N>','State'),('O::Row::len::<O::Key>','Row::len'),('N::Row::len::<N::Key>','Row::len'),('N::Row::new::<N::Key>','Row::new'),('O::Row::visit_rows::<O::Key>','Row::visit_rows'),('O::Row::retire_rows','Row::retire_rows'),('O::Indexes::','Indexes::'),('N::Indexes::','Indexes::'),('rebuild::<N>','rebuild')] if a in original]
  source+=header+'{'+app_names(rewrite(name+'::run',original,pairs))+'}\n'
 source+='include!('+json.dumps(str(PROOFS/'protocols.rs'))+');\n'
 source+='#[cfg(kani)] mod proofs{use super::*;include!('+json.dumps(str(PROOFS/'cases.rs'))+');}\n'
 fragments.update({'stable::'+str(i):digest(x) for i,x in enumerate(oldfragments)})
 return source,fragments,ledger

def authored():return [*sorted(PROOFS.glob('*.rs')),stable.PROOFS/'kani/resources.rs',stable.PROOFS/'kani/map_law.rs']
def products():
 return [*schema.SOURCES.values(),stable.ASH/'build.rs',stable.STABLE,stable.BACKEND,stable.SDK/'cdk-rsx-engine-hylix/src/codec.rs',stable.SDK/'cdk-rsx-engine-hylix/src/arena.rs',stable.SDK/'cdk-rsx-engine-hylix/src/context.rs',stable.SDK/'cdk-rsx-engine-hylix/src/working_set.rs',stable.SDK/'cdk-rsx-collections/src/hylix/ownership.rs',stable.SDK/'cdk-rsx-collections/src/hylix/mod.rs',stable.SDK/'cdk-rsx-collections/src/hylix/map.rs',stable.SDK/'cdk-rsx-platform/src/memory/error.rs']
def inputs():
 modules=[Path(__file__),PIN,Path(stable.__file__),Path(schema.__file__),Path(schema.shared.__file__),Path(schema.native_helpers.__file__),Path(stable.lower.__file__),Path(checkpoint_seal.__file__),*run_receipt.INPUTS,*kani.kani_obligations.INPUTS,*kani.kani_install.INPUTS,*native_witness.INPUTS,*recorded_process.INPUTS,Path(native_witness.creusot.__file__),ROOT/'verification/tools/rust_source.py']
 return list(dict.fromkeys([*products(),*authored(),*modules]))
def snapshot():return {str(p.relative_to(ROOT)):kani.sha(p) for p in inputs()}
def checked():
 data=pin();require(data['files']=={str(p.relative_to(ROOT/'verification/proofs')):kani.sha(p) for p in authored()},'proof pins changed')
 require(data['products']=={str(p.relative_to(ROOT)):kani.sha(p) for p in products()},'product source changed')
 for p in authored():proof_admission.audit_file(p)
 source,fragments,ledger=canonical();require(data['fragments']==fragments,'selected actual fragments changed')
 return source,fragments,ledger

def sources(suite):
 require(suite in (*SUITES,'native'),'unknown suite')
 source,fragments,ledger=checked()
 source+=('include!('+json.dumps(str(PROOFS/'whole_native.rs'))+');\ninclude!('+json.dumps(str(PROOFS/'native.rs'))+');\n') if suite=='native' else 'fn main(){}\n'
 return {'main.rs':source.encode(),'specialization.json':(json.dumps(ledger,indent=2)+'\n').encode()},fragments
def stage(out,suite):
 files,_=sources(suite)
 for name,data in files.items():(out/name).write_bytes(data)
 return {n:digest(b) for n,b in files.items()}
def verify_stage(out,suite):require(all(run_receipt.regular(out/n) and (out/n).read_bytes()==b for n,b in sources(suite)[0].items()),'canonical actual source differs')
def register():
 for suite,name in SUITES.items():kani.EXPECTED_HARNESSES['ashroot-rebuild-owner-'+suite]={'proofs::'+name}
 kani.NEGATIVE_CONTROLS['ashroot-rebuild-owner-negative']=NEGATIVE

def environment(out):
 selected=kani.environment();env=dict(BASE)
 for key in ('KANI_HOME','RUSTUP_HOME','RUSTC','CARGO','RUSTUP_TOOLCHAIN'):env[key]=selected[key]
 env.update(PATH=str(kani.KANI/'toolchain/bin')+':'+BASE['PATH'],CARGO_HOME=str(out/'cargo-home'),CARGO_NET_OFFLINE='true',RUSTFLAGS='--edition=2024 -A dead_code --check-cfg=cfg(test)')
 return env

def directory(suite):
 out=kani.TEMP/('ashroot-rebuild-owner-'+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')+'-'+suite+'-'+uuid.uuid4().hex[:8]);out.mkdir();return out

def command(out,suite):return list(map(str,[kani.LAUNCHER/'kani',out/'main.rs','--target-dir',out/'target','-Z','unstable-options','--harness-timeout','90s','--output-format','terse','--exact','--export-json',out/'result.json','--harness','proofs::'+SUITES[suite]]))
def declaration(out,suite,identity,tools):
 return {**identity,'sources':snapshot(),'staged':{n:digest(b) for n,b in sources(suite)[0].items()},'binaries':tools,'scope':SCOPE,'suite':suite,'command':command(out,suite),'cwd':str(ROOT),'environment':environment(out),'fragments':sources(suite)[1],'inventory':{h:[o.check() for o in rows] for h,rows in kani.kani_obligations.required('ashroot-rebuild-owner-'+suite,{'proofs::'+SUITES[suite]},manifest=pin()).items()}}
def validate(out,suite,code):
 require(type(code) is int and code in (0,1),'process exit must be a real canonical integer')
 kani.validate_diagnostics((out/'run.log').read_text())
 return kani.validate_report(json.loads((out/'result.json').read_text()),'ashroot-rebuild-owner-'+suite,code,manifest=pin())
def run(suite):
 register();identity=run_receipt.checkout(ROOT);before=snapshot();checked();tools=kani.kani_install.capture(kani.TEMP);out=directory(suite);stage(out,suite)
 receipt=run_receipt.write(ROOT,out,declaration(out,suite,identity,tools));print('ASHROOT_REBUILD_OWNER_RUN',suite,out,flush=True)
 with (out/'run.log').open('w') as log:child=subprocess.run(command(out,suite),cwd=ROOT,env=environment(out),stdout=log,stderr=subprocess.STDOUT)
 (out/'process.json').write_text(json.dumps({'command':command(out,suite),'cwd':str(ROOT),'environment':environment(out),'returncode':child.returncode},indent=2)+'\n')
 receipt.verify();verify_stage(out,suite);require(snapshot()==before,'source changed');kani.kani_install.verify(tools,kani.TEMP)
 result={'suite':suite,'actual_exit':child.returncode,'summary':validate(out,suite,child.returncode)}
 seal=checkpoint_seal.capture(out,kind='ashroot-rebuild-owner-kani',qualification=result);print('ASHROOT_REBUILD_OWNER_PASS',out,seal,result,flush=True);return out,seal

def body_control():
 identity=run_receipt.checkout(ROOT);before=snapshot();out=directory('body-control');files=stage(out,'join');p=out/'main.rs';old=b'cdk_rsx_collections::hylix::retire(old);';require(p.read_bytes().count(old)==1,'source retirement anchor changed');p.write_bytes(p.read_bytes().replace(old,b'drop(old);'));files['main.rs']=kani.sha(p)
 receipt=run_receipt.write(ROOT,out,{**identity,'sources':before,'staged':files,'binaries':{},'scope':SCOPE,'control':'remove actual stable displaced retirement'})
 try:verify_stage(out,'join')
 except RuntimeError as error:require(str(error)=='Ashroot rebuild owner: canonical actual source differs','wrong source rejection')
 else:raise RuntimeError('changed source retirement admitted')
 receipt.verify();require(snapshot()==before,'control source changed');seal=checkpoint_seal.capture(out,kind='ashroot-rebuild-owner-control',qualification={'status':'EXPECTED_SOURCE_REJECTION'});print('ASHROOT_REBUILD_OWNER_BODY_REJECTED',out,seal,flush=True);return out,seal

def native_environment(compiler):return {**BASE,'PATH':str(Path(compiler['path']).parent)+':'+BASE['PATH'],'RUSTC':compiler['path']}
def native_declaration(out,identity,compiler):
 return {**identity,'sources':snapshot(),'staged':{n:digest(b) for n,b in sources('native')[0].items()},'binaries':compiler,'scope':'FINITE_NATIVE_ONLY; '+SCOPE,'suite':'native','environment':native_environment(compiler),'compile_command':[compiler['path'],'--edition=2024','--target',kani.PIN['target'],str(out/'main.rs'),'-o',str(out/'witness')],'run_command':[str(out/'witness')],'scenarios':6,'client_calls':12}
def native():
 identity=run_receipt.checkout(ROOT);before=snapshot();compiler=native_witness.compiler_identity();out=directory('native');stage(out,'native');data=native_declaration(out,identity,compiler);receipt=run_receipt.write(ROOT,out,data);print('ASHROOT_REBUILD_OWNER_NATIVE',out,flush=True)
 for name,argv,cap in [('compile',data['compile_command'],90),('run',data['run_command'],30)]:
  code=recorded_process.run(out,name,argv,data['environment'],cap,description='Ashroot rebuild owner')
  require(type(code) is int and code==recorded_process.verify(out,name,argv,cap,data['environment'],description='Ashroot rebuild owner')==0,'native child failed')
  receipt.verify();verify_stage(out,'native');require(snapshot()==before and native_witness.compiler_identity()==compiler,'native input changed')
 require((out/'run.stdout').read_bytes()==b'ASHROOT_REBUILD_OWNER_NATIVE_OK 6\n' and not (out/'run.stderr').read_bytes(),'native population/result changed')
 seal=checkpoint_seal.capture(out,kind='ashroot-rebuild-owner-native',qualification={'scenarios':6,'client_calls':12,'exits':[0,0]},external={compiler['path']:compiler['sha256']});print('ASHROOT_REBUILD_OWNER_NATIVE_PASS',out,seal,flush=True);return out,seal

def audit(out,seal):
 register();identity=run_receipt.checkout(ROOT);data=json.loads((out/'inputs.json').read_text());record=checkpoint_seal.verify(out,seal,factory=identity['factory'],sdk=identity['sdk'],tools=data['binaries'])
 if data.get('suite')=='native':
  compiler=native_witness.compiler_identity();require(data==native_declaration(out,identity,compiler),'native declaration changed');verify_stage(out,'native')
  for name,argv,cap in [('compile',data['compile_command'],90),('run',data['run_command'],30)]:require(recorded_process.verify(out,name,argv,cap,data['environment'],description='Ashroot rebuild owner')==0,'native actual exit changed')
  require(record['kind']=='ashroot-rebuild-owner-native' and record['qualification']=={'scenarios':6,'client_calls':12,'exits':[0,0]} and record['external']=={compiler['path']:compiler['sha256']} and (out/'run.stdout').read_bytes()==b'ASHROOT_REBUILD_OWNER_NATIVE_OK 6\n' and not (out/'run.stderr').read_bytes(),'native result changed')
 elif 'control' in data:
  files,_=sources('join');files['main.rs']=files['main.rs'].replace(b'cdk_rsx_collections::hylix::retire(old);',b'drop(old);')
  require(data=={**identity,'sources':snapshot(),'staged':{n:digest(b) for n,b in files.items()},'binaries':{},'scope':SCOPE,'control':'remove actual stable displaced retirement'} and all(run_receipt.regular(out/n) and (out/n).read_bytes()==b for n,b in files.items()),'source control changed')
  require(record['kind']=='ashroot-rebuild-owner-control' and record['qualification']=={'status':'EXPECTED_SOURCE_REJECTION'},'control result changed')
 else:
  suite=data['suite'];tool=kani.kani_install.capture(kani.TEMP);require(data==declaration(out,suite,identity,tool),'formal declaration changed');verify_stage(out,suite)
  process=json.loads((out/'process.json').read_text());code=process['returncode'];require(process=={'command':command(out,suite),'cwd':str(ROOT),'environment':environment(out),'returncode':code},'actual process changed')
  require(record['kind']=='ashroot-rebuild-owner-kani' and record['qualification']=={'suite':suite,'actual_exit':code,'summary':validate(out,suite,code)},'formal result changed')
 print('ASHROOT_REBUILD_OWNER_AUDIT_PASS',out,flush=True)
def main():
 parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('suite',choices=('all','audit','body-control','native',*SUITES));parser.add_argument('--output',type=Path);parser.add_argument('--seal-sha256');args=parser.parse_args()
 with (kani.TEMP/'.ashroot-rebuild-owner.lock').open('a') as lease:
  fcntl.flock(lease,fcntl.LOCK_EX|fcntl.LOCK_NB)
  if args.suite=='audit':require(args.output is not None and args.seal_sha256 is not None,'audit requires original path/seal');audit(args.output,args.seal_sha256);return
  outputs=[run(s) for s in SUITES] if args.suite=='all' else [] if args.suite in ('native','body-control') else [run(args.suite)]
  if args.suite in ('all','body-control'):outputs.append(body_control())
  if args.suite in ('all','native'):outputs.append(native())
  print(json.dumps([{'output':str(p),'seal_sha256':s} for p,s in outputs],indent=2))
if __name__=='__main__':
 try:main()
 except (RuntimeError,ValueError,KeyError,BlockingIOError,subprocess.CalledProcessError) as error:print('Ashroot rebuild owner refused:',error,file=sys.stderr);sys.exit(1)
