#!/usr/bin/env python3
"""Actual owning Ashroot row Entry adapters with explicit allocator/admission seams."""
from pathlib import Path
import argparse,datetime,fcntl,functools,hashlib,json,os,re,signal,subprocess,sys,tomllib,uuid
import checkpoint_seal,kani,run_receipt
from provider_resource import complete_item
ROOT=kani.ROOT
PROOFS=ROOT/'verification/proofs/ashroot-adapters'
MANIFEST=Path(__file__).with_suffix('.toml')
ASH=ROOT/'ashroot';SDK=ROOT/'cdk-rsx/ver1'
NATIVE=ASH/'src/backend/native.rs';BACKEND=ASH/'src/backend/mod.rs'
COLLECTIONS=SDK/'crates/cdk-rsx-collections/src/nyxus/collections.rs'
DATA=SDK/'crates/cdk-rsx-engine-nyxus/src/data.rs'
MINIMA=ASH/'src/backend/minima.rs';DATABASE=ASH/'src/database.rs'
WORKSPACE=SDK/'crates/cdk-rsx-engine-minima/src/workspace.rs'
SUITES={n:(file,'proofs::'+name) for n,file,name in (
 ('replace','replace.rs','actual_entry_replaces_owned_box_after_approval'),
 ('refusal','refusal.rs','actual_entry_refusal_preserves_rows_and_disposes_captured_input'),
 ('remove','remove.rs','actual_entry_remove_borrows_then_disposes_one_owner'),
 ('negative','negative.rs','negative_approved_replacement_keeps_displaced_owner_live'))}
SUITES.update({'callback':('callback.rs','proofs::actual_public_callback_releases_shared_buffer_after_primitive_reuse'),
 'callback-negative':('callback_negative.rs','proofs::negative_primitive_get_releases_the_cached_buffer_guard')})
SUITES.update({
 'affine-replace':('affine_replace.rs','proofs::fused_affine_entry_replaces_owned_box_after_approval'),
 'affine-insert':('affine_insert.rs','proofs::fused_affine_entry_vacant_mode_and_install_transfer_one_box'),
 'affine-refusal':('affine_refusal.rs','proofs::fused_affine_entry_refusal_preserves_rows_and_disposes_captured_input'),
 'affine-remove':('affine_remove.rs','proofs::fused_affine_entry_remove_borrows_then_disposes_one_owner'),
 'affine-negative':('affine_negative.rs','proofs::negative_affine_approved_replacement_keeps_displaced_owner_live')})
ACTIVE_SUITES=('affine-replace','affine-insert','affine-refusal','affine-remove','affine-negative','callback','callback-negative')
NEGATIVES={'negative':'NEGATIVE_CONTROL_DISPLACED_OWNER_NOT_DISPOSED','callback-negative':'NEGATIVE_CONTROL_PRIMITIVE_RELEASES_CACHED_BUFFER','affine-negative':'NEGATIVE_CONTROL_DISPLACED_OWNER_NOT_DISPOSED'}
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

def inputs():
 paths=[NATIVE,BACKEND,COLLECTIONS,DATA,MINIMA,DATABASE,WORKSPACE,SDK/'crates/cdk-rsx-engine-minima/src/lib.rs',ASH/'src/lib.rs',SDK/'rust-toolchain.toml',MANIFEST,
  *[p for p in (ROOT/'verification/tools').iterdir() if p.is_file() and p.suffix in ('.py','.toml','.patch','.nix')],
  *[p for p in PROOFS.rglob('*') if p.is_file()]]
 return list(dict.fromkeys(paths))
def snapshot():return {str(p.relative_to(ROOT)):kani.sha(p) for p in inputs()}
def manifest():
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
 source='#![allow(dead_code,unexpected_cfgs)]\n#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum Error{Resource}\npub type Result<T>=core::result::Result<T,Error>;\nconst NODE_BYTES:usize=4096;\n'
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

def verify_stage(output,suite):
 files,_=canonical(suite)
 require({p.name for p in output.iterdir() if p.is_file() and p.suffix=='.rs'}==set(files)
  and all(run_receipt.regular(output/n) and (output/n).read_bytes()==v for n,v in files.items()),'canonical exact-source specialization changed')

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

def child(output,argv,env):
 with (output/'run.stdout').open('w') as out,(output/'run.stderr').open('w') as err:
  process=subprocess.Popen(argv,cwd=ROOT,env=dict(env),stdout=out,stderr=err,start_new_session=True)
  capped=False
  try:code=process.wait(180)
  except subprocess.TimeoutExpired:
   capped=True;os.killpg(process.pid,signal.SIGTERM)
   try:code=process.wait(5)
   except subprocess.TimeoutExpired:os.killpg(process.pid,signal.SIGKILL);code=process.wait()
 row={'command':argv,'cwd':str(ROOT),'environment':env,'returncode':code,'capped':capped,'timeout_seconds':180}
 (output/'process.json').write_text(json.dumps(row,indent=2)+'\n');(output/'run.exit').write_text(str(code)+'\n')
 (output/'run.log').write_text((output/'run.stdout').read_text()+(output/'run.stderr').read_text());return code,capped

@controlled
def run(suite):
 register();original=run_receipt.checkout(ROOT);before=snapshot();data=manifest();kani.kani_obligations.required('ashroot-adapters-'+suite,{SUITES[suite][1]},manifest=data)
 tools=kani.kani_install.capture(kani.TEMP);output=directory(suite);files,fragments=stage(output,suite);(output/'temp').mkdir()
 env=environment(output);argv=command(output,suite)
 receipt=run_receipt.write(ROOT,output,{**original,'sources':before,'staged':files,'binaries':tools,'suite':suite,'scope':scope(suite),
  'command':argv,'cwd':str(ROOT),'environment':env,'helper_environment':dict(BASE),'profile':{'target':kani.PIN['target'],'harness_seconds':90,'outer_seconds':180,'unwind':unwind(suite)},'sourceFragments':fragments})
 print('ASHROOT_ADAPTERS_RUN',suite,output,flush=True);code,capped=child(output,argv,env)
 receipt.verify();require(snapshot()==before,'source changed');verify_stage(output,suite);kani.kani_install.verify(tools,kani.TEMP)
 require(not capped,'outer process capped');require((output/'result.json').is_file(),'no report; inspect '+str(output/'run.log'));summary=validate(json.loads((output/'result.json').read_text()),suite,code)
 seal=checkpoint_seal.capture(output,kind='ashroot-adapters-kani',qualification={'suite':suite,'summary':summary,'exit':code})
 print('ASHROOT_ADAPTERS_PASS',suite,output,seal,summary,flush=True);return output,seal

def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('suite',choices=('all',*SUITES),nargs='?',default='all');a=p.parse_args()
 with (kani.TEMP/'.ashroot-adapters.lock').open('w') as lock:
  fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
  for suite in ACTIVE_SUITES if a.suite=='all' else (a.suite,):run(suite)
if __name__=='__main__':
 try:main()
 except (RuntimeError,ValueError,KeyError,BlockingIOError,subprocess.CalledProcessError) as e:print(e,file=sys.stderr);sys.exit(1)
