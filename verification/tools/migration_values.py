#!/usr/bin/env python3
"""Exact Hylix Drain/build/value conversion over an explicit finite node contract."""
import native_sdk
from pathlib import Path
import argparse,datetime,fcntl,hashlib,json,os,subprocess,sys,tomllib,uuid
import kani,native_witness,run_receipt,stable_authority
from rust_source import complete_item
ROOT=kani.ROOT
PROOFS=ROOT/'verification/proofs/migration-values'
BASE=ROOT/'cdk-rsx/crates/cdk-rsx-collections'
BUILD=BASE/'src/hylix/map_build.rs'
TRANSFORM=BASE/'src/hylix/transform.rs'
OWNERSHIP=BASE/'src/hylix/ownership.rs'
MANIFEST=Path(__file__).with_suffix('.toml')
SUITES={
 'vector':('vector.rs',{'proofs::finite_sequence_order_length_and_exact_moves'}),
 'vector-capacity-negative':('vector.rs',{'proofs::finite_sequence_refuses_seventh_slot'}),
 'values':('values.rs',{'proofs::actual_internal_tree_values_preserve_relation','proofs::empty_values_calls_no_converter'}),
 'owner-negative':('negative.rs',{'proofs::moving_owner_is_not_retirement'}),
 'key-body-negative':('values.rs',{'proofs::actual_internal_tree_values_preserve_relation'}),
}
NEGATIVES={'vector-capacity-negative':'MODEL_VECTOR_CAPACITY_AND_EMPTY_SLOT','owner-negative':'NEGATIVE_MIGRATION_MOVED_EDGE_RETIRED','key-body-negative':'MIGRATION_VALUE_RELATION'}
SCOPE=('native64; exact complete SDK map_build.rs and transform.rs with selected unchanged Owned/Owners transfer/produce/drop methods; '
 'six-slot Option vector embedding replaces std Vec resolution only; finite five-row sorted unique-key internal tree, source/target capacity3 and six supplied encoded-node slots, symbolic u8 keys/fields/addition; '
 'explicit typed pack/unpack/node storage and valid successful-frame/loan contracts, custom fieldwise converter and logical edge ledger; '
 'no general tree, arbitrary count/shape/fanout, std Vec representation equivalence, production codecs/OwnedRecord expansion, allocator/provider ownership, ContextLoan validity, Store finish, IC rollback or Wasm theorem; '
 'general map pop/insert is excluded from formal scope and exercised by actual SDK native tests')

def register():
 for s,(_,h) in SUITES.items():kani.EXPECTED_HARNESSES['migration-values-'+s]=h
 for s,m in NEGATIVES.items():kani.NEGATIVE_CONTROLS['migration-values-'+s]=m

def inputs():
 helpers=[p for p in (ROOT/'verification/tools').iterdir() if p.is_file() and p.suffix in ('.py','.toml','.nix','.patch')]
 sdk=[p for folder in ('crates','tools') for p in (ROOT/'cdk-rsx'/folder).rglob('*') if p.is_file() and p.suffix in ('.rs','.toml','.lock','.sh','.py')]
 sdk += [ROOT/'tools/env.sh',ROOT/'cdk-rsx/Cargo.toml',ROOT/'cdk-rsx/Cargo.lock',ROOT/'cdk-rsx/rust-toolchain.toml']
 return list(dict.fromkeys([BUILD,TRANSFORM,OWNERSHIP,BASE/'src/hylix/map.rs',*sdk,*helpers,*sorted(p for p in PROOFS.rglob('*') if p.is_file())]))
def snapshot(paths):return {str(p.relative_to(ROOT)):kani.sha(p) for p in paths}
def digest(value):return hashlib.sha256(value.encode()).hexdigest()
def ownership_source():
 source=OWNERSHIP.read_text();fragments={}
 def take(text,marker,label=None):
  value=complete_item(text,marker);fragments[label or marker]=digest(value);return value
 owned=take(source,"impl<'s, T: HylixValue> Owned<'s, T> {")
 owners=take(source,'impl Owners {')
 pieces=[take(source,'pub struct Owners {'),take(source,"pub struct Owned<'s, T: HylixValue> {"),
  "struct Disposal<'a>(&'a mut Option<ContextLoan>);",take(source,"impl Drop for Disposal<'_> {"),
  take(source,"impl<T: HylixValue> Deref for Owned<'_, T> {"),
  "impl<'s,T:HylixValue> Owned<'s,T> {"+''.join(take(owned,m,"Owned::"+m) for m in ('fn check(','pub(super) fn transfer<','pub unsafe fn __transfer<'))+
  'pub fn fixture_transfer(self)->T { self.transfer(core::convert::identity) } }',
  take(source,"impl<T: HylixValue> Drop for Owned<'_, T> {"),
  'impl Owners {'+''.join(take(owners,m,"Owners::"+m) for m in ('fn check(','pub(super) fn owned<','pub(super) fn produce<','fn pending<'))+
  'pub fn fixture()->Self {Self {epoch:7,loan:Some(ContextLoan)}} pub fn fixture_owned<T:HylixValue>(&self,t:T)->Owned<\'_ ,T>{self.owned(t)} pub fn fixture_produce<T:HylixValue>(&self,f:impl FnOnce()->T)->Owned<\'_,T>{self.produce(f)} pub fn map<K:HylixValue,V:HylixValue>(&self)->Owned<\'_,Map<K,V>>{self.owned(Map::new())} }',
  "impl<'s,K:Key,V:HylixValue> Owned<'s,Map<K,V>>{pub fn pop_first(&mut self)->Option<Owned<'s,(K,V)>>{unimplemented!()}pub fn insert(&mut self,_:Owned<'s,K>,_:Owned<'s,V>)->Option<Owned<'s,V>>{unimplemented!()}}",
  "impl<'s,A:HylixValue,B:HylixValue> Owned<'s,(A,B)>{pub fn split(self)->(Owned<'s,A>,Owned<'s,B>){unimplemented!()}}",
 ]
 return 'use crate::*;use core::ops::Deref;\n'+'\n'.join(pieces)+'\n',fragments

def staged(suite):
 owner,fragments=ownership_source()
 build=BUILD.read_bytes();transform=TRANSFORM.read_bytes()
 anchor=b'use super::{EncodedNode, Key, Map, Node, must};'
 kani.require(build.count(anchor)==1,'Builder import binding changed')
 build=build.replace(anchor,b'use crate::std;\n'+anchor)
 if suite=='key-body-negative':
  anchor='(key, convert(value))';kani.require(build.count(anchor.encode())==1,'Key mutation anchor changed')
  build=build.replace(anchor.encode(),b'(K::unpack([0;6]), convert(value))')
 filename=SUITES[suite][0]
 support=(PROOFS/'support.rs').read_text()
 # A pair contract is needed to typecheck the excluded general-map function.
 support+='\nimpl<A:HylixValue,B:HylixValue> HylixValue for (A,B) {fn pack(&self)->[u8;6]{unimplemented!()}fn unpack(_:[u8;6])->Self{unimplemented!()}fn retire(self,s:&mut dyn Storage)->Result<()>{self.0.retire(s)?;self.1.retire(s)}}\n'
 files={'main.rs':('#![allow(dead_code,unexpected_cfgs,unused_imports)]\nextern crate self as cdk_rsx_engine_hylix;\nextern crate std as real_std;\nmod tiny {include!('+json.dumps(str(PROOFS/'tiny_vec.rs'))+');}\nmod std {pub use crate::real_std::cell;pub mod vec {pub use crate::tiny::Vec;}}\n'+ 'include!('+json.dumps(str(PROOFS/'contracts.rs'))+');\n'+support+'\nmod ownership;mod transform;\n#[cfg(kani)] mod proofs {include!('+json.dumps(str(PROOFS/'kani'/filename))+');}\nfn main(){}\n').encode(),
  'ownership.rs':owner.encode(),'transform.rs':transform,'map/build.rs':build}
 return files,fragments

def stage(out,suite):
 files,fragments=staged(suite)
 for name,data in files.items():p=out/name;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(data)
 return {name:kani.sha(out/name) for name in files},fragments

def verify_stage(out,suite):
 files,_=staged(suite)
 kani.require(all(run_receipt.regular(out/n) and (out/n).read_bytes()==b for n,b in files.items()),'Migration exact source changed')

def directory(label):
 out=kani.TEMP/('migration-values-'+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')+'-'+label+'-'+uuid.uuid4().hex[:8]);out.mkdir();return out

def validate_report(report,suite,code,manifest):
 summary=kani.validate_report(report,'migration-values-'+suite,code,manifest=manifest)
 if suite in NEGATIVES:
  required=kani.kani_obligations.required('migration-values-'+suite,SUITES[suite][1],manifest=manifest)
  marker=kani.kani_obligations.normalized(json.dumps(NEGATIVES[suite]))
  designated=[o for items in required.values() for o in items if o.category=='assertion' and o.description==marker]
  failures=[c for row in report['verification_results']['results'] for c in row['checks'] if c['status']=='Failure']
  kani.require(len(designated)==1 and len(failures)==1 and kani.kani_obligations.check_identity(failures[0])==designated[0],'Migration negative failed away from designated assertion')
 return summary

def unchanged(paths,before,receipt,suite,out,tool):
 receipt.verify();kani.require(snapshot(paths)==before,'Migration source changed');verify_stage(out,suite);kani.kani_install.verify(tool,kani.TEMP)

def seal(out,metadata):
 files={str(p.relative_to(out)):kani.sha(p) for p in out.rglob('*') if p.is_file() and ('target' not in p.relative_to(out).parts) and p.name!='result-seal.json'}
 (out/'result-seal.json').write_text(json.dumps({**metadata,'artifacts':files},indent=2)+'\n')
 return out

def command(out,suite):
 argv=[kani.LAUNCHER/'kani',out/'main.rs','--target-dir',out/'target','-Z','unstable-options','--harness-timeout','90s','--exact','--export-json',out/'result.json']
 for name in sorted(SUITES[suite][1]):argv+=['--harness',name]
 return list(map(str,argv))

def run(suite):
 register();run_receipt.checkout(ROOT);paths=inputs();before=snapshot(paths);manifest=tomllib.loads(MANIFEST.read_text())
 inventory=kani.kani_obligations.required('migration-values-'+suite,SUITES[suite][1],manifest=manifest)
 tool=kani.kani_install.capture(kani.TEMP);out=directory(suite);files,fragments=stage(out,suite)
 env=kani.environment();env['CARGO_HOME']=str(out/'cargo-home');env['RUSTFLAGS']='--edition=2024 -A dead_code --check-cfg=cfg(test)'
 argv=command(out,suite)
 receipt=run_receipt.write(ROOT,out,{'sources':before,'staged':files,'toolIdentity':tool,'scope':SCOPE,'sourceFragments':fragments,'suite':suite,'command':list(map(str,argv)),'inventory':{h:[o.check() for o in rows] for h,rows in inventory.items()},'environment':{k:env[k] for k in ('CARGO_HOME','RUSTFLAGS','RUSTUP_HOME','RUSTUP_TOOLCHAIN')}})
 print('Migration',suite,out,flush=True)
 with (out/'run.log').open('w') as log:child=subprocess.run(list(map(str,argv)),cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT)
 (out/'process.json').write_text(json.dumps({'command':list(map(str,argv)),'returncode':child.returncode},indent=2)+'\n')
 unchanged(paths,before,receipt,suite,out,tool)
 kani.require(all(run_receipt.regular(out/n) for n in ('result.json','run.log','process.json')),'Missing migration reports')
 kani.validate_diagnostics((out/'run.log').read_text())
 summary=validate_report(json.loads((out/'result.json').read_text()),suite,child.returncode,manifest)
 seal(out,{'suite':suite,'child_exit':child.returncode,'summary':summary,'status':kani.result_status('migration-values-'+suite)})
 print(json.dumps({'suite':suite,'summary':summary,'output':str(out)}),flush=True);return out

def body_control():
 run_receipt.checkout(ROOT);paths=inputs();before=snapshot(paths);out=directory('body-control');files,_=stage(out,'values');p=out/'map/build.rs';p.write_bytes(p.read_bytes().replace(b'(key, convert(value))',b'(K::unpack([0;6]), convert(value))'));files['map/build.rs']=kani.sha(p)
 receipt=run_receipt.write(ROOT,out,{'sources':before,'staged':files,'control':'resealed changed production key forwarding body'})
 try:verify_stage(out,'values')
 except RuntimeError as e:
  kani.require(str(e)=='Migration exact source changed','Unrelated body rejection');receipt.verify();kani.require(snapshot(paths)==before,'Body control sources changed');seal(out,{'suite':'body-control','status':'EXPECTED_MIGRATION_BODY_REJECTION'});print('EXPECTED_MIGRATION_BODY_REJECTION',out,flush=True);return out
 raise RuntimeError('Changed migration body admitted')

NATIVE_TESTS=(
 'named_v1_to_v2_moves_shared_children_and_retires_dropped_fields',
 'caught_partial_named_conversion_and_forgotten_field_owners_reject_the_frame',
 'named_generics_defaults_self_bounds_and_empty_records_move_without_plain_bound',
 'recursive_records_round_trip_and_retire_their_complete_tree',
 'migration_large_field_relation_and_every_nested_identity',
 'migration_general_map_filters_and_last_collision_wins',
 'migration_general_map_injective_keys_preserve_all_rows',
)
def native_staged():
 manifest='[package]\nname="migration-values-native"\nversion="0.0.0"\nedition="2024"\n[workspace]\n[dependencies]\n'
 for name in ('cdk-rsx-collections','cdk-rsx-engine-hylix','cdk-rsx-platform','cdk-rsx-source-policy'):
  manifest+=name+'={path='+json.dumps(str(BASE.parent/name))+'}\n'
 files={'Cargo.toml':manifest.encode(),'Cargo.lock':(ROOT/'cdk-rsx/Cargo.lock').read_bytes(),
  'src/lib.rs':('include!('+json.dumps(str(BASE/'tests/hylix_named.rs'))+');\n'+(PROOFS/'native/client.rs').read_text()).encode()}
 return files

def native_stage(out):
 files=native_staged()
 for name,data in files.items():p=out/name;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(data)
 return {name:kani.sha(out/name) for name in files}

NATIVE_ENV_SETTINGS=('CARGO_HOME','CARGO_TARGET_DIR','TMPDIR','RUSTUP_HOME','RUSTC','RUSTFLAGS',
 'RUSTUP_AUTO_INSTALL','CARGO_NET_OFFLINE','CARGO_BUILD_TARGET','CARGO_UNSTABLE_CHECKSUM_FRESHNESS',
 'CARGO_BUILD_FINGERPRINT','LD_LIBRARY_PATH')
def native_provenance(out,compiler,cargo,environment_sources,environment,graph,dependencies,env):
 kani.require(native_witness.compiler_identity()==compiler,'Native compiler changed')
 native_witness.executable_hash(Path(cargo['path']),cargo['sha256'])
 kani.require(environment_sources and all(run_receipt.regular(Path(p)) and kani.sha(Path(p))==h for p,h in environment_sources.items()),'Native environment source changed')
 kani.require({k:env.get(k) for k in NATIVE_ENV_SETTINGS}==environment,'Native invocation environment changed')
 kani.require(native_sdk.dependency_snapshot(graph,out)==dependencies,'Native dependency source changed')

def native():
 run_receipt.checkout(ROOT);paths=inputs();before=snapshot(paths);compiler=native_witness.compiler_identity();out=directory('native');files=native_stage(out)
 env,environment_sources=native_sdk.native_environment(out,Path(compiler['path']))
 environment={k:env.get(k) for k in NATIVE_ENV_SETTINGS}
 cargo=Path(compiler['path']).with_name('cargo').resolve();cargo_sha=native_witness.executable_hash(cargo)
 cargo_version=subprocess.run([str(cargo),'--version'],env=env,capture_output=True,text=True,timeout=30)
 kani.require(cargo_version.returncode==0,'Pinned Cargo version failed')
 cargo_identity={'path':str(cargo),'sha256':cargo_sha,'version':cargo_version.stdout.strip()}
 # Resolve only the standalone package's addition to the copied SDK lock, then
 # seal the resulting closure before qualified locked metadata/build/test.
 resolve=[str(cargo),'metadata','--manifest-path',str(out/'Cargo.toml'),'--offline','--format-version=1']
 def bootstrap_unchanged(lock=True):
  run_receipt.checkout(ROOT);kani.require(snapshot(paths)==before,'Native bootstrap source changed')
  kani.require(native_witness.compiler_identity()==compiler,'Native bootstrap compiler changed')
  native_witness.executable_hash(cargo,cargo_sha)
  kani.require(all(run_receipt.regular(Path(p)) and kani.sha(Path(p))==h for p,h in environment_sources.items()),'Native environment source changed')
  kani.require({k:env.get(k) for k in NATIVE_ENV_SETTINGS}==environment,'Native invocation environment changed')
  run_receipt.verify_staged(out,{n:h for n,h in files.items() if lock or n!='Cargo.lock'})
 bootstrap_unchanged()
 with (out/'resolve.stdout').open('w') as stdout,(out/'resolve.stderr').open('w') as stderr:
  resolved=subprocess.run(resolve,cwd=ROOT,env=env,stdout=stdout,stderr=stderr,timeout=90)
 (out/'resolve-process.json').write_text(json.dumps({'command':resolve,'returncode':resolved.returncode})+'\n')
 bootstrap_unchanged(False);kani.require(resolved.returncode==0,'Native offline lock resolution failed')
 graph=json.loads((out/'resolve.stdout').read_text());dependencies=native_sdk.dependency_snapshot(graph,out)
 (out/'dependencies.json').write_text(json.dumps(dependencies,indent=2)+'\n')
 files['Cargo.lock']=kani.sha(out/'Cargo.lock')
 metadata=[str(cargo),'metadata','--manifest-path',str(out/'Cargo.toml'),'--locked','--offline','--format-version=1']
 build=[str(cargo),'test','--manifest-path',str(out/'Cargo.toml'),'--locked','--offline','--no-run','--message-format=json','--jobs','1']
 receipt=run_receipt.write(ROOT,out,{'sources':before,'staged':files,'compiler':compiler,'cargo':cargo_identity,
  'environmentSources':environment_sources,'environment':environment,'dependencies':dependencies,
  'scope':'actual complete SDK native finite witnesses; '+SCOPE,'nativeTests':NATIVE_TESTS,
  'resolveCommand':resolve,'metadataCommand':metadata,'buildCommand':build})
 sealed={n:kani.sha(out/n) for n in ('resolve.stdout','resolve.stderr','resolve-process.json','dependencies.json')}
 def unchanged():
  receipt.verify();kani.require(snapshot(paths)==before,'Native source changed')
  native_provenance(out,compiler,cargo_identity,environment_sources,environment,graph,dependencies,env)
  run_receipt.verify_staged(out,sealed)
 unchanged();print('Migration native',out,flush=True)
 with (out/'metadata.stdout').open('w') as stdout,(out/'metadata.stderr').open('w') as stderr:
  meta=subprocess.run(metadata,cwd=ROOT,env=env,stdout=stdout,stderr=stderr,timeout=90)
 (out/'metadata-process.json').write_text(json.dumps({'command':metadata,'returncode':meta.returncode})+'\n')
 unchanged();kani.require(meta.returncode==0 and json.loads((out/'metadata.stdout').read_text())==graph,'Native locked metadata closure changed')
 sealed.update({n:kani.sha(out/n) for n in ('metadata.stdout','metadata.stderr','metadata-process.json')})
 unchanged()
 with (out/'build.stdout').open('w') as stdout,(out/'build.stderr').open('w') as stderr:
  built=subprocess.run(build,cwd=ROOT,env=env,stdout=stdout,stderr=stderr,timeout=300)
 (out/'build-process.json').write_text(json.dumps({'command':build,'returncode':built.returncode})+'\n')
 unchanged();kani.require(built.returncode==0,'Native SDK build failed')
 sealed.update({n:kani.sha(out/n) for n in ('build.stdout','build.stderr','build-process.json')})
 artifacts=[json.loads(line) for line in (out/'build.stdout').read_text().splitlines() if line.startswith('{')]
 binaries=[Path(a['executable']) for a in artifacts if a.get('reason')=='compiler-artifact' and a.get('executable') and a.get('target',{}).get('name')=='migration_values_native']
 kani.require(len(binaries)==1 and run_receipt.regular(binaries[0]),'Missing native test executable')
 binary=binaries[0];binary_hash=native_witness.executable_hash(binary);sealed[str(binary.relative_to(out))]=binary_hash
 unchanged();list_command=[str(binary),'--list','--format=terse']
 listing=subprocess.run(list_command,env=env,capture_output=True,text=True,timeout=30)
 (out/'test-list.stdout').write_text(listing.stdout);(out/'test-list.stderr').write_text(listing.stderr)
 (out/'test-list-process.json').write_text(json.dumps({'command':list_command,'returncode':listing.returncode})+'\n')
 unchanged();listed={line.removesuffix(': test') for line in listing.stdout.splitlines() if line.endswith(': test')}
 kani.require(listing.returncode==0 and listed==set(NATIVE_TESTS),'Native test inventory changed')
 sealed.update({n:kani.sha(out/n) for n in ('test-list.stdout','test-list.stderr','test-list-process.json')});records=[]
 for i,name in enumerate(NATIVE_TESTS):
  command=[str(binary),'--exact',name,'--test-threads=1','--format=terse'];unchanged()
  with (out/f'test-{i}.stdout').open('w') as stdout,(out/f'test-{i}.stderr').open('w') as stderr:
   child=subprocess.run(command,cwd=ROOT,env=env,stdout=stdout,stderr=stderr,timeout=90)
  records.append({'name':name,'command':command,'returncode':child.returncode})
  (out/f'test-{i}.process.json').write_text(json.dumps(records[-1])+'\n');unchanged()
  kani.require(child.returncode==0 and f'1 passed; 0 failed; 0 ignored; 0 measured; {len(NATIVE_TESTS)-1} filtered out' in (out/f'test-{i}.stdout').read_text(),'Actual SDK native test failed: '+name)
  sealed.update({f'test-{i}'+suffix:kani.sha(out/(f'test-{i}'+suffix)) for suffix in ('.stdout','.stderr','.process.json')})
 unchanged()
 (out/'process.json').write_text(json.dumps({'resolve_exit':resolved.returncode,'metadata_exit':meta.returncode,'build_exit':built.returncode,'list_exit':listing.returncode,'binary':str(binary),'binary_sha256':binary_hash,'tests':records},indent=2)+'\n')
 seal(out,{'suite':'native','status':'FINITE_NATIVE_PASS','compiler':compiler,'cargo':cargo_identity,'binary':str(binary),'binary_sha256':binary_hash,'child_exits':records})
 print('MIGRATION_VALUES_NATIVE_PASS',out,flush=True);return out

def audit(out,expected_seal):
 """Reconsume an original artifact with an independently supplied seal hash."""
 out=Path(out);record=out/'result-seal.json'
 kani.require(run_receipt.regular(record) and kani.sha(record)==expected_seal,'Migration result seal changed')
 sealed=json.loads(record.read_text());artifacts=sealed['artifacts']
 run_receipt.verify_staged(out,artifacts)
 actual={str(p.relative_to(out)) for p in out.rglob('*') if p.is_file() and 'target' not in p.relative_to(out).parts and p.name!='result-seal.json'}
 kani.require(actual==set(artifacts),'Migration result artifact inventory changed')
 raw=(out/'inputs.json').read_bytes();data=json.loads(raw)
 receipt=run_receipt.Receipt(ROOT,out,raw,tuple((n,data[n]) for n in ('factory','sdk','factory_status','sdk_status')),tuple(data['staged'].items()))
 receipt.verify();kani.require(data['sources']==snapshot(inputs()),'Migration audited source closure changed')
 suite=sealed['suite']
 if suite in SUITES:
  register();verify_stage(out,suite);kani.kani_install.verify(data['toolIdentity'],kani.TEMP)
  kani.require(data['sourceFragments']==ownership_source()[1] and data['command']==command(out,suite),'Migration audited source fragments/command changed')
  inventory=kani.kani_obligations.required('migration-values-'+suite,SUITES[suite][1],manifest=tomllib.loads(MANIFEST.read_text()))
  kani.require(data['inventory']=={h:[o.check() for o in rows] for h,rows in inventory.items()},'Migration audited obligation inventory changed')
  process=json.loads((out/'process.json').read_text())
  kani.require(type(process['returncode']) is int and process['returncode']==sealed['child_exit'] and process['command']==data['command'],'Migration actual child exit/command changed')
  kani.validate_diagnostics((out/'run.log').read_text())
  summary=validate_report(json.loads((out/'result.json').read_text()),suite,process['returncode'],tomllib.loads(MANIFEST.read_text()))
  kani.require(summary==sealed['summary'] and sealed['status']==kani.result_status('migration-values-'+suite),'Migration audited summary/status changed')
 elif suite=='body-control':
  expected,_=staged('values');expected['map/build.rs']=expected['map/build.rs'].replace(b'(key, convert(value))',b'(K::unpack([0;6]), convert(value))')
  kani.require(all((out/n).read_bytes()==b for n,b in expected.items()),'Migration body control changed')
  try:verify_stage(out,'values')
  except RuntimeError as e:kani.require(str(e)=='Migration exact source changed' and sealed['status']=='EXPECTED_MIGRATION_BODY_REJECTION','Wrong audited body rejection')
  else:raise RuntimeError('Audited body mutation admitted')
 elif suite=='native':
  kani.require(data['compiler']==native_witness.compiler_identity() and data['nativeTests']==list(NATIVE_TESTS),'Native audited compiler/test inventory changed')
  cargo=Path(data['cargo']['path']);kani.require(data['cargo']==sealed['cargo'] and run_receipt.regular(cargo) and kani.sha(cargo)==data['cargo']['sha256'],'Native audited Cargo changed')
  env,environment_sources=native_sdk.native_environment(out,Path(data['compiler']['path']))
  kani.require(data['environmentSources']==environment_sources,'Native audited environment source closure changed')
  graph=json.loads((out/'metadata.stdout').read_text());dependencies=json.loads((out/'dependencies.json').read_text())
  kani.require(graph==json.loads((out/'resolve.stdout').read_text()) and dependencies==data['dependencies'],'Native audited resolved dependency inventory changed')
  native_provenance(out,data['compiler'],data['cargo'],environment_sources,data['environment'],graph,dependencies,env)
  expected=native_staged()
  kani.require(all((out/n).read_bytes()==b for n,b in expected.items() if n!='Cargo.lock'),'Native staged source changed')
  process=json.loads((out/'process.json').read_text());binary=Path(process['binary'])
  kani.require(out/'target' in binary.parents and run_receipt.regular(binary) and all(not parent.is_symlink() for parent in binary.parents if parent==out or out in parent.parents) and kani.sha(binary)==process['binary_sha256']==sealed['binary_sha256'] and str(binary)==sealed['binary'],'Native audited binary changed')
  for label,expected_command in (('resolve',data['resolveCommand']),('metadata',data['metadataCommand']),('build',data['buildCommand'])):
   child=json.loads((out/(label+'-process.json')).read_text())
   kani.require(type(child['returncode']) is int and child['returncode']==0 and child['command']==expected_command and process[label+'_exit']==0,'Native actual build child changed')
  kani.require(process['tests']==sealed['child_exits'] and process['list_exit']==0 and [c['name'] for c in process['tests']]==list(NATIVE_TESTS),'Native actual test children changed')
  listing=json.loads((out/'test-list-process.json').read_text());kani.require(type(listing['returncode']) is int and listing['returncode']==0 and listing['command']==[str(binary),'--list','--format=terse'],'Native actual list child changed')
  listed={line.removesuffix(': test') for line in (out/'test-list.stdout').read_text().splitlines() if line.endswith(': test')}
  kani.require(listed==set(NATIVE_TESTS),'Native listed test inventory changed')
  for i,child in enumerate(process['tests']):
   kani.require(json.loads((out/f'test-{i}.process.json').read_text())==child and type(child['returncode']) is int and child['returncode']==0 and child['command']==[str(binary),'--exact',NATIVE_TESTS[i],'--test-threads=1','--format=terse'] and f'1 passed; 0 failed; 0 ignored; 0 measured; {len(NATIVE_TESTS)-1} filtered out' in (out/f'test-{i}.stdout').read_text(),'Native actual test exit or assertion cohort changed')
  kani.require(sealed['status']=='FINITE_NATIVE_PASS','Native audited status changed')
  native_provenance(out,data['compiler'],data['cargo'],environment_sources,data['environment'],graph,dependencies,env)
 else:raise RuntimeError('Unknown migration sealed suite')
 receipt.verify();kani.require(kani.sha(record)==expected_seal,'Migration seal changed during audit')
 print('MIGRATION_VALUES_AUDIT_PASS',suite,out,flush=True);return sealed

def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('suite',choices=('all','audit','native','body-control',*SUITES),nargs='?',default='all');p.add_argument('--output',type=Path);p.add_argument('--seal-sha256');a=p.parse_args()
 with (kani.TEMP/'.migration-values.lock').open('w') as lock:
  fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
  if a.suite=='audit':
   kani.require(a.output is not None and a.seal_sha256 is not None,'Audit requires original output and independently captured seal hash');audit(a.output,a.seal_sha256);return
  outputs=[]
  if a.suite in ('all','native'):outputs.append(native())
  if a.suite in ('all','body-control'):outputs.append(body_control())
  for suite in SUITES if a.suite=='all' else (() if a.suite in ('native','body-control') else (a.suite,)):outputs.append(run(suite))
  if a.suite=='all':
   artifacts=[{'output':str(out),'seal_sha256':kani.sha(out/'result-seal.json'),'suite':json.loads((out/'result-seal.json').read_text())['suite']} for out in outputs]
   cohort=directory('cohort');(cohort/'cohort.json').write_text(json.dumps({'checkout':run_receipt.checkout(ROOT),'artifacts':artifacts},indent=2)+'\n')
   print('MIGRATION_VALUES_COHORT',cohort/'cohort.json',kani.sha(cohort/'cohort.json'),flush=True)
if __name__=='__main__':
 try:main()
 except (RuntimeError,subprocess.CalledProcessError,BlockingIOError,ValueError,KeyError) as e:print('Migration refused:',e,file=sys.stderr);sys.exit(1)
