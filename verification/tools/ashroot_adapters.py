#!/usr/bin/env python3
"""Actual owning Ashroot row Entry adapters with explicit allocator/admission seams."""
import native_sdk
from pathlib import Path
import argparse,datetime,fcntl,functools,hashlib,json,os,re,signal,subprocess,sys,tomllib,uuid
import checkpoint_seal,kani,run_receipt,native_witness,stable_authority
from rust_source import complete_item
ROOT=kani.ROOT
PROOFS=ROOT/'verification/proofs/ashroot-adapters'
MANIFEST=Path(__file__).with_suffix('.toml')
ASH=ROOT/'cdk-rsx/ver1/crates/cdk-rsx-ashroot';SDK=ROOT/'cdk-rsx/ver1'
NATIVE=ASH/'src/backend/native.rs';BACKEND=ASH/'src/backend/mod.rs'
COLLECTIONS=SDK/'crates/cdk-rsx-collections/src/nyxus/collections.rs'
DATA=SDK/'crates/cdk-rsx-engine-nyxus/src/data.rs'
MINIMA=ASH/'src/backend/minima.rs';DATABASE=ASH/'src/database.rs'
WORKSPACE=SDK/'crates/cdk-rsx-engine-minima/src/workspace.rs'
SUITES={n:(file,'proofs::'+name) for n,file,name in (
 ('replace','replace.rs','actual_entry_replaces_owned_box_after_approval'),)}
SUITES.update({'callback':('callback.rs','proofs::actual_public_callback_releases_shared_buffer_after_primitive_reuse'),
 'callback-negative':('callback_negative.rs','proofs::negative_primitive_get_releases_the_cached_buffer_guard')})
SUITES.update({
 'affine-replace':('affine_replace.rs','proofs::fused_affine_entry_replaces_owned_box_after_approval'),
 'affine-insert':('affine_insert.rs','proofs::fused_affine_entry_vacant_mode_and_install_transfer_one_box'),
 'affine-refusal':('affine_refusal.rs','proofs::fused_affine_entry_refusal_preserves_rows_and_disposes_captured_input'),
 'affine-remove':('affine_remove.rs','proofs::fused_affine_entry_remove_borrows_then_disposes_one_owner'),
 'affine-negative':('affine_negative.rs','proofs::negative_affine_approved_replacement_keeps_displaced_owner_live')})
ACTIVE_SUITES=('affine-replace','affine-insert','affine-refusal','affine-remove','affine-negative','callback','callback-negative')
NEGATIVES={'callback-negative':'NEGATIVE_CONTROL_PRIMITIVE_RELEASES_CACHED_BUFFER','affine-negative':'NEGATIVE_CONTROL_DISPLACED_OWNER_NOT_DISPOSED'}
SCOPE=('native64; exact actual Nyxus RowStorage fused edit_with/remove_with Entry bodies with explicit associated-type '
 'specialization, actual SDK Map/Box wrapper bodies and actual std BTreeMap Entry; Nyxus allocator and admission '
 'marker reversibly specialized to Global/GlobalData, unused policy leaves zero; three complete fresh owned payload '
 'Boxes, two initial map keys, arbitrary initialized bytes, natural callback capture/old/input/neighbor Drop; '
 'no retained allocator/type admission, arbitrary map cardinality, complete database/index/Store/backend refinement '
 'or Hylix/Minima/IC rollback theorem; unwind16 with all ordinary safety checks')
BASE={'PATH':'/run/current-system/sw/bin:/usr/bin:/bin','LANG':'C.UTF-8','LC_ALL':'C.UTF-8','TZ':'UTC',
 'RUSTUP_AUTO_INSTALL':'0','PYTHONDONTWRITEBYTECODE':'1','GIT_CONFIG_NOSYSTEM':'1','GIT_CONFIG_GLOBAL':'/dev/null'}
def require(ok,msg):kani.require(ok,'Ashroot adapters: '+msg)
def digest(data):return hashlib.sha256(data).hexdigest()
def controlled(fn):
 @functools.wraps(fn)
 def call(*args,**kwargs):
  saved=dict(os.environ)
  try:os.environ.clear();os.environ.update(BASE);return fn(*args,**kwargs)
  finally:os.environ.clear();os.environ.update(saved)
 return call

def inputs(native=False):
 paths=[NATIVE,BACKEND,COLLECTIONS,DATA,MINIMA,DATABASE,WORKSPACE,SDK/'crates/cdk-rsx-engine-minima/src/lib.rs',ASH/'src/lib.rs',SDK/'rust-toolchain.toml',MANIFEST,
  *[p for p in (ROOT/'verification/tools').rglob('*') if p.is_file() and p.suffix in ('.py','.toml','.patch','.nix')],
  *sorted((ROOT/'tests/verification').glob('*.py')),
  *[p for p in PROOFS.rglob('*') if p.is_file()]]
 if native:
  paths+=[ROOT/'tools/env.sh',SDK/'tools/env.sh']
  paths+=[ROOT/name for name in kani.git(ROOT,'ls-files','cdk-rsx/ver1/crates/cdk-rsx-ashroot').splitlines()]
  paths+=[ROOT/'cdk-rsx'/name for name in kani.git(ROOT/'cdk-rsx','ls-files','ver1').splitlines()]
 return list(dict.fromkeys(paths))
def snapshot(native=False):
 result={}
 for path in inputs(native):
  regular(path,ROOT);result[str(path.relative_to(ROOT))]=kani.sha(path)
 return result

def regular(path,root):
 require(path.is_relative_to(root) and run_receipt.regular(path) and all(not p.is_symlink() and p.is_dir() for p in path.parents if p==root or root in p.parents),'nonregular authored input/parent: '+str(path))

def manifest():
 toolroot=ROOT/'verification/tools';suffixes=('.py','.toml','.nix','.patch')
 tracked={ROOT/n for n in kani.git(ROOT,'ls-files','verification/tools').splitlines() if Path(n).suffix in suffixes}
 physical={p for p in toolroot.rglob('*') if p.suffix in suffixes and (p.is_file() or p.is_symlink())}
 require(physical==tracked,'physical authored tool input population changed')
 data=tomllib.loads(MANIFEST.read_text());files={str(p.relative_to(ROOT/'verification/proofs')):p for p in PROOFS.rglob('*') if p.is_file() or p.is_symlink()}
 require(set(data['files'])==set(files),'physical proof population changed')
 for name,path in files.items():
  require(run_receipt.regular(path) and all(not p.is_symlink() for p in path.parents) and kani.sha(path)==data['files'][name],'proof pin/nonregular input changed')
  require(re.search(r'\bkani\s*::\s*(assume|stub|stub_verified|requires|ensures|modifies)\b',path.read_text()) is None,'unchecked proof assumption/stub')
 return data

def canonical(suite):
 if suite.startswith('callback'):return callback_files(suite)
 native=NATIVE.read_text();backend=BACKEND.read_text();collections=COLLECTIONS.read_text();fragments={}
 def take(source,anchor):
  value=complete_item(source,anchor);fragments[anchor]=digest(value.encode());return value
 def project(value):return re.sub(r'\bNyxusData\b','GlobalData',re.sub(r'\bNyxus\b','Global',value))
 source='#![feature(allocator_api,btreemap_alloc)]\n#![allow(dead_code,unexpected_cfgs)]\nuse core::ops::{Deref,DerefMut};\nuse std::{alloc::Global,collections::BTreeMap};\n'
 source+=project(take(DATA.read_text(),"pub unsafe trait NyxusData: 'static"))+'\nconst NATIVE_POLICY:[u8;32]=[0;32];\n'
 if not suite.startswith('affine'):
  source+=project(take(collections,'#[repr(transparent)]\n#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]\npub struct Map'))+'\n'
  source+=project(take(collections,'macro_rules! container {'))+'\ncontainer!(Map<K,V>,BTreeMap<K,V,Global>);\n'
 else:source+='include!('+json.dumps(str(PROOFS/'kani/entry_law.rs'))+');\n'
 for anchor in ('#[repr(transparent)]\n#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]\npub struct Box',
  'impl<T: NyxusData> Box<T> {','impl<T: NyxusData + ?Sized> Box<T> {',
  'impl<T: NyxusData + ?Sized> Deref for Box<T> {','impl<T: NyxusData + ?Sized> DerefMut for Box<T> {',
  'unsafe impl<T: NyxusData + ?Sized> NyxusData for Box<T> {'):
  source+=project(take(collections,anchor))+'\n'
 source+='#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum Error{DuplicatePrimary,MissingRow,Resource}\npub type Result<T>=core::result::Result<T,Error>;\n'
 source+=take(backend,'#[derive(Clone, Copy)]\npub enum WriteMode')+'\n'+take(backend,'impl WriteMode {')+'\n'
 source+=take(backend,'#[derive(Clone, Default)]\npub struct Resources')+'\n'+take(backend,"pub struct Context<'a>")+'\n'+take(backend,"impl<'a> Context<'a>")+'\n'
 source+='trait PrimaryKey:GlobalData+Copy+Ord{}\nimpl PrimaryKey for u8{}\n'
 source+='include!('+json.dumps(str(PROOFS/'kani'/('affine_owners.rs' if suite.startswith('affine') else 'owners.rs')))+');\nimpl Row {\n'
 impl=complete_item(native,'impl<R: NyxusData> RowStorage<Nyxus> for R {')
 for anchor in ("fn edit_with<'a",'fn remove_with<'):
  original=take(impl,anchor)
  specialized=original.replace('Self::Rows<I>','Map<I,Self>').replace("Self::Input<'a>",'Self')
  if suite.startswith('affine'):
   specialized=specialized.replace("<'a, I: PrimaryKey, T>","<'a,T>").replace('<I: PrimaryKey, T>','<T>').replace('Map<I,Self>','EntryImage<Self>').replace('key: I','key: u8').replace('use std::collections::btree_map::Entry;','use crate::entry_law::Entry;')
  source+=specialized+'\n'
 source+='}\n#[cfg(kani)]mod proofs{use super::*;include!('+json.dumps(str(PROOFS/'kani'/SUITES[suite][0]))+');}\nfn main(){}\n'
 return {'main.rs':source.encode()},fragments


CALLBACK_SCOPE=('native64 actual Ashroot Context/Resources Rc-RefCell guard graph and exact with_minima/minima_storage '
 'and PUBLIC TableRead::with_row callback body, actual NodeBuffer4096/Workspace; explicit successful decoded-read '
 'seam and caller-owned one-byte provider with Rc pointer-identity matching replace Minima Root/Storage; no slot '
 'directory/backend/physical Root authority refinement. Actual primitive retains cached RefMut for same-Context reuse; '
 'public wrapper drops it before another Context sharing Resources enters. No Database/Store gate theorem, same-db '
 'read prohibition, write reentry permission, provider teardown, arbitrary callback history or IC rollback; unwind4.')
AFFINE_SCOPE=('native64 exact fused Ashroot edit_with/remove_with algorithm and WriteMode, actual SDK Box body under explicit Global/GlobalData specialization; safe affine standard Entry ownership-law seam over one admitted key-zero Option<Box-row> and independent neighbor, not actual std BTreeMap/SDK Map refinement; arbitrary initialized bytes, concrete supplied owning callbacks, natural input/old/neighbor Drop and owner pointer frame; returned errors frame primary ownership/topology only, not arbitrary callback/context effects or interior mutation. No arbitrary cardinality, retained allocator/admission, database/index/Store, Hylix or IC theorem; unwind4.')
def scope(suite):return CALLBACK_SCOPE if suite.startswith('callback') else AFFINE_SCOPE if suite.startswith('affine') else SCOPE
def unwind(suite):return 4 if suite.startswith(('callback','affine')) else 16

def callback_files(suite):
 fragments={};backend=BACKEND.read_text();minimum=MINIMA.read_text();workspace=WORKSPACE.read_text()
 def take(source,anchor):
  value=complete_item(source,anchor);fragments[anchor]=digest(value.encode());return value
 def feature(code):
  return code.replace('#[cfg(feature = "minima")]','').replace('#[cfg_attr(not(feature = "minima"), allow(dead_code))]','')
 source='#![allow(dead_code,unexpected_cfgs)]\n#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum Error{Resource}\npub type Result<T>=core::result::Result<T,Error>;\n'
 constant=[line for line in (SDK/'crates/cdk-rsx-engine-minima/src/lib.rs').read_text().splitlines() if line.startswith('pub const NODE_BYTES:')]
 require(len(constant)==1,'node geometry declaration changed');source+=constant[0]+'\n';fragments['NODE_BYTES']=digest(constant[0].encode())
 for anchor in ('#[repr(transparent)]\npub struct NodeBuffer','impl NodeBuffer {',"pub struct Workspace<'a>","impl<'a> Workspace<'a>"):
  if anchor=='#[repr(transparent)]\npub struct NodeBuffer':
   item='#[repr(transparent)]\npub struct NodeBuffer(pub [u8; NODE_BYTES]);';require(workspace.count(item)==1,'NodeBuffer tuple declaration changed');fragments[anchor]=digest(item.encode());source+=item+'\n'
  else:source+=take(workspace,anchor)+'\n'
 source+='include!('+json.dumps(str(PROOFS/'kani/decoded.rs'))+');\n'
 for anchor in ('#[derive(Clone, Default)]\npub struct Resources','#[derive(Clone)]\npub(crate) struct MinimaResources','impl Resources {',"pub struct Context<'a>","impl<'a> Context<'a>"):
  item=feature(take(backend,anchor)).replace('cdk_rsx_engine_minima::Root','ProviderIdentity').replace('cdk_rsx_engine_minima::Storage','Provider').replace('cdk_rsx_engine_minima::NodeBuffer','NodeBuffer')
  source+=item+'\n'
 source+="impl<'a> Context<'a>{"+take(minimum,'pub(crate) fn with_minima<').replace('dyn Storage','dyn Provider')+take(minimum,'fn minima_storage(').replace('super::MinimaResources','MinimaResources').replace('dyn Storage','dyn Provider')+'}\n'
 # The public wrapper body is exact after concrete row/key projection and the
 # declared enabled-minima cfg selection. Only its decoded-read producer is supplied.
 item=take(DATABASE.read_text(),'pub fn with_row<R>(')
 item=feature(item).replace('S::Key','u8').replace('S::Row','u8').replace('u8::get','DecodedRows::get')
 source+="impl TableRead<'_>{"+item+'}\n'
 source+='#[cfg(kani)]mod proofs{use super::*;include!('+json.dumps(str(PROOFS/'kani'/SUITES[suite][0]))+');}\nfn main(){}\n'
 return {'main.rs':source.encode()},fragments


def stage(output,suite):
 files,fragments=canonical(suite)
 for name,data in files.items():(output/name).write_bytes(data)
 return {n:kani.sha(output/n) for n in files},fragments

def configuration(cwd,home,allowed=()):
 expected=set(map(str,allowed));found=set()
 for base in (cwd,*cwd.parents):
  for name in ('config','config.toml'):
   path=base/'.cargo'/name
   if path.exists() or path.is_symlink():found.add(str(path))
 for name in ('config','config.toml'):
  path=home/name
  if path.exists() or path.is_symlink():found.add(str(path))
 require(found==expected,'unlisted/missing effective Cargo configuration')
 for name in found:regular(Path(name),Path('/'))
 return {name:kani.sha(Path(name)) for name in sorted(found)}

def physical_stage(output,files,native=False):
 allowed={'target','temp'};source=set(files)
 generated={'inputs.json','checkpoint-seal.json','result.json','process.json','native.json','native-tests.json'}
 for label in ('run','version','metadata','build',*[f'case-{i}' for i in range(6)]):
  generated.update(label+'.'+suffix for suffix in ('stdout','stderr','log','exit','process.json'))
 for path in output.rglob('*'):
  rel=path.relative_to(output).as_posix();top=rel.split('/')[0]
  if top in allowed:
   require(not (output/top).is_symlink(),'symlink generated root');continue
  if path.is_dir():require(not path.is_symlink() and any(n.startswith(rel+'/') for n in source),'unlisted authored source directory: '+rel)
  else:require(rel in source or rel in generated,'unlisted authored source/build/config: '+rel);regular(path,output)
 for name in source:regular(output/name,output)
 configuration(ASH if native else output,kani.TEMP/('product-cargo-home' if native else 'ashroot-adapters-kani-cargo-home'),allowed=[SDK/'.cargo/config.toml'] if native else ())

def verify_stage(output,suite):
 files,_=canonical(suite);manifest();physical_stage(output,files)
 require(all((output/name).read_bytes()==value for name,value in files.items()),'canonical exact-source specialization changed')
 if suite.startswith('callback'):public_projection(complete_item((output/'main.rs').read_text(),'pub fn with_row<R>('))


def environment(output):
 ready=kani.environment();env=dict(BASE)
 for key in ('KANI_HOME','RUSTUP_HOME','RUSTUP_TOOLCHAIN','RUSTC','CARGO'):env[key]=ready[key]
 env.update(PATH=str(kani.KANI/'toolchain/bin')+':'+BASE['PATH'],CARGO_HOME=str(kani.TEMP/'ashroot-adapters-kani-cargo-home'),
  TMPDIR=str(output/'temp'),RUSTFLAGS='--edition=2024 -A dead_code --check-cfg=cfg(test)',CARGO_NET_OFFLINE='true')
 return env

def command(output,suite):return list(map(str,[kani.LAUNCHER/'kani',output/'main.rs','--target-dir',output/'target','-Z','unstable-options',
 '--harness-timeout','90s','--exact','--export-json',output/'result.json','--harness',SUITES[suite][1]]))
def register():
 for suite,(_,name) in SUITES.items():kani.EXPECTED_HARNESSES['ashroot-adapters-'+suite]={name}
 for suite,marker in NEGATIVES.items():kani.NEGATIVE_CONTROLS['ashroot-adapters-'+suite]=marker

def validate(report,suite,code):
 data=manifest();summary=kani.validate_report(report,'ashroot-adapters-'+suite,code,manifest=data)
 if suite in NEGATIVES:
  rows=kani.kani_obligations.required('ashroot-adapters-'+suite,{SUITES[suite][1]},manifest=data)
  required=[o for items in rows.values() for o in items if o.category=='assertion' and o.description==kani.kani_obligations.normalized(json.dumps(NEGATIVES[suite]))]
  failures=[c for row in report['verification_results']['results'] for c in row['checks'] if c['status']=='Failure']
  require(len(required)==len(failures)==1 and kani.kani_obligations.check_identity(failures[0])==required[0],'negative failed away from designated assertion')
 return summary

def directory(label):
 output=kani.TEMP/('ashroot-adapters-'+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')+'-'+label+'-'+uuid.uuid4().hex[:8]);output.mkdir();return output

def execute(output,label,argv,env,cap=180,cwd=ROOT):
 with (output/(label+'.stdout')).open('w') as out,(output/(label+'.stderr')).open('w') as err:
  process=subprocess.Popen(argv,cwd=cwd,env=dict(env),stdout=out,stderr=err,start_new_session=True)
  capped=False
  try:code=process.wait(cap)
  except subprocess.TimeoutExpired:
   capped=True;os.killpg(process.pid,signal.SIGTERM)
   try:code=process.wait(5)
   except subprocess.TimeoutExpired:os.killpg(process.pid,signal.SIGKILL);code=process.wait()
 row={'command':argv,'cwd':str(cwd),'environment':dict(env),'returncode':code,'capped':capped,'timeout_seconds':cap}
 (output/(label+'.process.json')).write_text(json.dumps(row,indent=2)+'\n');(output/(label+'.exit')).write_text(str(code)+'\n')
 (output/(label+'.log')).write_text((output/(label+'.stdout')).read_text()+(output/(label+'.stderr')).read_text());return code,capped

def process_record(output,label,argv,env,cap=180,cwd=ROOT,code=0):
 row=json.loads((output/(label+'.process.json')).read_text())
 require(row=={'command':argv,'cwd':str(cwd),'environment':dict(env),'returncode':code,'capped':False,'timeout_seconds':cap}
  and type(row['returncode']) is int and type(row['capped']) is bool and type(row['timeout_seconds']) is int
  and (output/(label+'.exit')).read_text()==str(code)+'\n','actual process differs from canonical command/environment/cwd/cap/exit')
 require((output/(label+'.log')).read_text()==(output/(label+'.stdout')).read_text()+(output/(label+'.stderr')).read_text(),'actual process log differs')


@controlled
def run(suite):
 register();original=run_receipt.checkout(ROOT);before=snapshot();data=manifest();kani.kani_obligations.required('ashroot-adapters-'+suite,{SUITES[suite][1]},manifest=data)
 tools=kani.kani_install.capture(kani.TEMP);output=directory(suite);files,fragments=stage(output,suite);(output/'temp').mkdir()
 env=environment(output);argv=command(output,suite)
 receipt=run_receipt.write(ROOT,output,{**original,'sources':before,'staged':files,'binaries':tools,'suite':suite,'scope':scope(suite),
  'command':argv,'cwd':str(ROOT),'environment':env,'helper_environment':dict(BASE),'profile':{'target':kani.PIN['target'],'harness_seconds':90,'outer_seconds':180,'unwind':unwind(suite)},'sourceFragments':fragments,'manifest_sha256':kani.sha(MANIFEST),
  'inventory':inventory(suite)})
 verify_stage(output,suite)
 print('ASHROOT_ADAPTERS_RUN',suite,output,flush=True);code,capped=execute(output,'run',argv,env)
 receipt.verify();require(snapshot()==before,'source changed');verify_stage(output,suite);kani.kani_install.verify(tools,kani.TEMP)
 kani.validate_diagnostics((output/'run.log').read_text());require(not capped,'outer process capped');require((output/'result.json').is_file(),'no report; inspect '+str(output/'run.log'));summary=validate(json.loads((output/'result.json').read_text()),suite,code)
 process_record(output,'run',argv,env,code=1 if suite in NEGATIVES else 0);validate_declaration(json.loads((output/'inputs.json').read_text()),output,suite)
 seal=checkpoint_seal.capture(output,kind='ashroot-adapters-kani',qualification={'suite':suite,'summary':summary,'exit':code})
 print('ASHROOT_ADAPTERS_PASS',suite,output,seal,summary,flush=True);return output,seal

def inventory(suite):
 return {h:[o.check() for o in rows] for h,rows in kani.kani_obligations.required('ashroot-adapters-'+suite,{SUITES[suite][1]},manifest=manifest()).items()}

def validate_declaration(data,output,suite):
 files,fragments=canonical(suite)
 require(data['suite']==suite and data['scope']==scope(suite) and data['command']==command(output,suite)
  and data['cwd']==str(ROOT) and data['environment']==environment(output) and data['helper_environment']==BASE
  and data['profile']=={'target':kani.PIN['target'],'harness_seconds':90,'outer_seconds':180,'unwind':unwind(suite)}
  and data['sourceFragments']==fragments and data['manifest_sha256']==kani.sha(MANIFEST) and data['inventory']==inventory(suite)
  and data['staged']=={n:digest(v) for n,v in files.items()},'canonical proof declaration differs')

def public_projection(candidate):
 # Independent body erasure normalizes only the explicit enabled-minima cfg
 # and concrete decoded-read type. Program statements stay source-exact.
 original=complete_item(DATABASE.read_text(),'pub fn with_row<R>(')
 original=original.replace('#[cfg(feature = "minima")]','').replace('S::Row::get','DecodedRows::get')
 def body(value):return re.sub(r'\s+','',value[value.index('{'):])
 require(body(candidate)==body(original),'public callback projection erasure mismatch')

@controlled
def control(kind):
 original=run_receipt.checkout(ROOT);before=snapshot();manifest();output=directory(kind);files,fragments=stage(output,'callback')
 path=output/'main.rs';text=path.read_text()
 old,new=('drop(_context.buffer.take());','let _ = &_context.buffer;') if kind=='erasure' else ('if self.buffer.is_none() {','if true {')
 require(text.count(old)==1,'control anchor changed');path.write_text(text.replace(old,new));files['main.rs']=kani.sha(path)
 receipt=run_receipt.write(ROOT,output,{**original,'sources':before,'staged':files,'binaries':{},'control':kind,'scope':'Exact source/projection admission control, not compiler erasure or a physical backend theorem.',
  'cwd':str(ROOT),'helper_environment':dict(BASE),'sourceFragments':fragments})
 def rejected():
  if kind=='erasure':public_projection(complete_item(path.read_text(),'pub fn with_row<R>('))
  else:verify_stage(output,'callback')
 try:rejected()
 except RuntimeError as error:
  expected='Ashroot adapters: '+('public callback projection erasure mismatch' if kind=='erasure' else 'canonical exact-source specialization changed')
  require(str(error)==expected,'unrelated control rejection');receipt.verify();require(snapshot()==before,'control inputs changed')
  seal=checkpoint_seal.capture(output,kind='ashroot-adapters-control',qualification={'control':kind,'status':'EXPECTED_REJECTION'})
  print('ASHROOT_ADAPTERS_CONTROL',kind,output,seal,flush=True);return output,seal
 raise RuntimeError('altered source/projection admitted')

NATIVE_CASES=(
 ('core_bulk','native::leaf_custom_refusal_preserves_rows_indexes_and_owners'),
 ('core_bulk','native::table_clear_retires_nonclone_owners_and_keeps_other_tables'),
 ('engines','minima::fixed_payloads_use_actual_slots_and_keep_exact_indexes_through_reuse'),
 ('engines','minima::public_row_callback_allows_nested_minima_read_but_keeps_write_gate'),
 ('tables','shared_workspace::batch_producer_can_read_another_database_sharing_its_workspace'),
 ('query','minima::minima_lazy_queries_use_slots_and_release_workspace_before_mapper'))
NATIVE_SCOPE=('six finite original full Ashroot/SDK application tests: actual retained Nyxus owning String rows refusal/replacement/retirement '
 'and unrelated-table survival; actual Minima slots/directories/index reuse, public same-database nested read with mutation-gate refusal, '
 'another database sharing Resources from batch producer, and lazy public mapper release. No arbitrary callback/owning history, '
 'formal retained allocator/slot/Store/backend bridge, Hylix inert-carrier theorem, native image restoration or IC rollback.')

def provisioned():
 common=Path(kani.git(ROOT,'rev-parse','--git-common-dir'))
 if not common.is_absolute():common=ROOT/common
 expected=common.resolve().parent/'cdk-rsx/ver1/.rustup';bridge=SDK/'.rustup'
 require(bridge.is_symlink() and bridge.resolve(strict=True)==expected.resolve(strict=True),'unexpected provisioned SDK Rustup link')
 return {'product_rustup':{'path':str(bridge),'target':str(expected.resolve(strict=True))}}

def physical_native():
 for root,repo,prefix,omit in ((ASH,ROOT,'cdk-rsx/ver1/crates/cdk-rsx-ashroot',None),(SDK,ROOT/'cdk-rsx','ver1',SDK/'.rustup')):
  expected={str(Path(n).relative_to(prefix)) for n in kani.git(repo,'ls-files',prefix).splitlines()}
  actual={str(p.relative_to(root)) for p in root.rglob('*') if (p.is_file() or p.is_symlink()) and p!=omit}
  require(actual==expected,'physical SDK/application authored population changed')
  for name in expected:regular(root/name,root)
 return provisioned()

def native_environment(output,compiler):
 env,imports=native_sdk.native_environment(output,compiler)
 root=compiler.parent.parent
 sysroot={str(p):kani.sha(p) for p in sorted((root/'lib').rglob('*')) if p.is_file()}
 require(sysroot,'missing supplied native sysroot');return env,imports,sysroot

def native_commands(cargo):
 base=['--manifest-path',str(ASH/'Cargo.toml'),'--locked','--offline']
 build=[str(cargo),'test',*base,'--package','cdk-rsx-ashroot','--target',kani.PIN['target'],'--all-features','--no-run','--message-format=json']
 for target in sorted({t for t,_ in NATIVE_CASES}):build+=['--test',target]
 return {'version':[str(cargo),'--version'],'metadata':[str(cargo),'metadata',*base,'--format-version','1'],'build':build}

def native_artifacts(output):
 rows=[json.loads(line) for line in (output/'build.stdout').read_text().splitlines()];artifacts={}
 for name in {t for t,_ in NATIVE_CASES}:
  found=[r for r in rows if r.get('reason')=='compiler-artifact' and r.get('executable') and r.get('manifest_path')==str(ASH/'Cargo.toml')
   and r['target']['name']==name and r['target']['src_path']==str(ASH/'tests'/(name+'.rs')) and r['target']['kind']==['test'] and r['profile']['test'] is True]
  require(len(found)==1,'native exact artifact missing: '+name);path=Path(found[0]['executable']);base=output/'target'/kani.PIN['target']/'debug/build/cdk-rsx-ashroot'
  require(path.is_relative_to(base),'native artifact leaves owned content target');parts=path.relative_to(base).parts
  require(len(parts)==3 and re.fullmatch('[0-9a-f]{16}',parts[0]) and parts[1]=='out' and parts[2]==name+'-'+parts[0],'native content-fingerprint layout differs')
  artifacts[name]=path
 return artifacts

def native_case(output,index,name):
 prefix='case-'+str(index);text=(output/(prefix+'.stdout')).read_text()
 require(not (output/(prefix+'.stderr')).read_text() and '\nrunning 1 test\n' in text and 'test '+name+' ... ok\n' in text
  and re.search(r'^test result: ok\. 1 passed; 0 failed; 0 ignored; 0 measured; \d+ filtered out; finished in [0-9.]+s$',text,re.M),'native case did not execute exactly once')

def validate_native(data,output):
 compiler=native_witness.compiler_identity();cargo=Path(compiler['path']).with_name('cargo');env,imports,sysroot=native_environment(output,Path(compiler['path']));commands=native_commands(cargo)
 require(data['binaries']=={'compiler':compiler,'cargo':{'path':str(cargo),'sha256':native_witness.executable_hash(cargo)}}
  and data['scope']==NATIVE_SCOPE and data['cwd']==str(ASH) and data['target']==kani.PIN['target'] and data['environment']==env
  and data['helper_environment']==BASE and data['commands']==commands and data['imports']==imports and data['sysroot']==sysroot
  and data['provisioned']==physical_native() and data['budgets']=={'version':30,'metadata':120,'build':180,'case':30}
  and data['tests']==[list(c) for c in NATIVE_CASES] and data['staged']=={'native-tests.json':kani.sha(output/'native-tests.json')}
  and json.loads((output/'native-tests.json').read_text())==[list(c) for c in NATIVE_CASES],'native canonical declaration differs')
 physical_stage(output,{'native-tests.json':b''},True)
 for label,cap in (('version',30),('metadata',120),('build',180)):process_record(output,label,commands[label],env,cap,ASH)
 artifacts=native_artifacts(output);record=json.loads((output/'native.json').read_text())
 expected_artifacts={n:{'path':str(p.relative_to(output)),'sha256':native_witness.executable_hash(p)} for n,p in artifacts.items()}
 deps=native_sdk.dependency_snapshot(json.loads((output/'metadata.stdout').read_text()),ASH)
 require(record=={'artifacts':expected_artifacts,'dependencies':deps},'native exact artifact/dependency closure differs')
 for index,(target,name) in enumerate(NATIVE_CASES):
  process_record(output,'case-'+str(index),[str(artifacts[target]),'--exact',name],env,30,ASH);native_case(output,index,name)
 return {**deps,**imports,**sysroot,compiler['path']:compiler['sha256'],str(cargo):data['binaries']['cargo']['sha256']}

@controlled
def native():
 original=run_receipt.checkout(ROOT);manifest();provision=physical_native();before=snapshot(True);compiler=native_witness.compiler_identity();cargo=Path(compiler['path']).with_name('cargo')
 tools={'compiler':compiler,'cargo':{'path':str(cargo),'sha256':native_witness.executable_hash(cargo)}};output=directory('native');(output/'temp').mkdir()
 (output/'native-tests.json').write_text(json.dumps(NATIVE_CASES,indent=2)+'\n');env,imports,sysroot=native_environment(output,Path(compiler['path']));commands=native_commands(cargo)
 metadata={**original,'sources':before,'staged':{'native-tests.json':kani.sha(output/'native-tests.json')},'binaries':tools,'scope':NATIVE_SCOPE,
  'commands':commands,'cwd':str(ASH),'target':kani.PIN['target'],'environment':env,'helper_environment':dict(BASE),'imports':imports,'sysroot':sysroot,
  'provisioned':provision,'budgets':{'version':30,'metadata':120,'build':180,'case':30},'tests':[list(c) for c in NATIVE_CASES]}
 receipt=run_receipt.write(ROOT,output,metadata);external={**imports,**sysroot,compiler['path']:compiler['sha256'],str(cargo):tools['cargo']['sha256']}
 def unchanged():
  receipt.verify();manifest();require(snapshot(True)==before and physical_native()==provision,'native authored inputs changed');physical_stage(output,{'native-tests.json':b''},True)
  require(all(run_receipt.regular(Path(p)) and kani.sha(Path(p))==v for p,v in external.items()),'native external input changed')
 print('ASHROOT_ADAPTERS_NATIVE',output,flush=True);unchanged()
 for label,cap in (('version',30),('metadata',120),('build',180)):
  execute(output,label,commands[label],env,cap,ASH);unchanged();process_record(output,label,commands[label],env,cap,ASH)
  if label=='metadata':external.update(native_sdk.dependency_snapshot(json.loads((output/'metadata.stdout').read_text()),ASH))
 artifacts=native_artifacts(output)
 for index,(target,name) in enumerate(NATIVE_CASES):
  argv=[str(artifacts[target]),'--exact',name];execute(output,'case-'+str(index),argv,env,30,ASH);unchanged();process_record(output,'case-'+str(index),argv,env,30,ASH);native_case(output,index,name)
 record={'artifacts':{n:{'path':str(p.relative_to(output)),'sha256':native_witness.executable_hash(p)} for n,p in artifacts.items()},'dependencies':native_sdk.dependency_snapshot(json.loads((output/'metadata.stdout').read_text()),ASH)}
 (output/'native.json').write_text(json.dumps(record,indent=2)+'\n');require(validate_native(metadata,output)==external,'native reconstructed closure differs')
 seal=checkpoint_seal.capture(output,kind='ashroot-adapters-native',qualification={'cases':len(NATIVE_CASES)},external=external)
 print('ASHROOT_ADAPTERS_NATIVE_PASS',output,seal,flush=True);return output,seal

@controlled
def audit(output,seal):
 output=Path(output).resolve();data=json.loads((output/'inputs.json').read_text());current=run_receipt.checkout(ROOT)
 record=checkpoint_seal.verify(output,seal,factory=current['factory'],sdk=current['sdk'],tools=data['binaries'])
 if record['kind']=='ashroot-adapters-native':
  require(data['sources']==snapshot(True) and record['qualification']=={'cases':len(NATIVE_CASES)},'native source/result closure changed')
  require(record['external']==validate_native(data,output),'native external seal differs')
 elif record['kind']=='ashroot-adapters-control':
  kind=data['control'];require(kind in ('body','erasure') and data['sources']==snapshot() and data['scope']=='Exact source/projection admission control, not compiler erasure or a physical backend theorem.'
   and data['cwd']==str(ROOT) and data['helper_environment']==BASE and data['binaries']=={},'control declaration differs')
  files,fragments=canonical('callback');old,new=('drop(_context.buffer.take());','let _ = &_context.buffer;') if kind=='erasure' else ('if self.buffer.is_none() {','if true {')
  files['main.rs']=files['main.rs'].replace(old.encode(),new.encode());physical_stage(output,files)
  require(data['staged']=={n:digest(v) for n,v in files.items()} and data['sourceFragments']==fragments
   and all((output/n).read_bytes()==v for n,v in files.items()) and record['qualification']=={'control':kind,'status':'EXPECTED_REJECTION'},'exact control source/result differs')
  try:
   if kind=='erasure':public_projection(complete_item((output/'main.rs').read_text(),'pub fn with_row<R>('))
   else:verify_stage(output,'callback')
  except RuntimeError as error:require(str(error)=='Ashroot adapters: '+('public callback projection erasure mismatch' if kind=='erasure' else 'canonical exact-source specialization changed'),'unrelated audited control rejection')
  else:raise RuntimeError('audited mutation admitted')
 else:
  suite=data['suite'];register();require(record['kind']=='ashroot-adapters-kani' and data['sources']==snapshot(),'proof source closure differs')
  validate_declaration(data,output,suite);verify_stage(output,suite);kani.kani_install.verify(data['binaries'],kani.TEMP)
  code=1 if suite in NEGATIVES else 0;process_record(output,'run',command(output,suite),environment(output),code=code);kani.validate_diagnostics((output/'run.log').read_text())
  summary=validate(json.loads((output/'result.json').read_text()),suite,code)
  require(record['qualification']=={'suite':suite,'summary':summary,'exit':code},'proof exact result declaration differs')
 print('ASHROOT_ADAPTERS_AUDIT_PASS',output,seal,flush=True)

def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('suite',choices=('all','native','audit','body','erasure',*SUITES),nargs='?',default='all');p.add_argument('--output',type=Path);p.add_argument('--seal-sha256');a=p.parse_args()
 with (kani.TEMP/'.ashroot-adapters.lock').open('w') as lock:
  fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
  if a.suite=='audit':require(a.output is not None and a.seal_sha256 is not None,'audit needs original output/seal');audit(a.output,a.seal_sha256);return
  artifacts=[]
  if a.suite in ('all','native'):artifacts.append(native())
  for kind in ('body','erasure'):
   if a.suite in ('all',kind):artifacts.append(control(kind))
  for suite in ACTIVE_SUITES if a.suite=='all' else ((a.suite,) if a.suite in SUITES else ()):artifacts.append(run(suite))
  for output,seal in artifacts:audit(output,seal)
  print('ASHROOT_ADAPTERS_COHORT',json.dumps({str(p):s for p,s in artifacts}),flush=True)
if __name__=='__main__':
 try:main()
 except (RuntimeError,ValueError,KeyError,BlockingIOError,subprocess.CalledProcessError) as e:print(e,file=sys.stderr);sys.exit(1)
