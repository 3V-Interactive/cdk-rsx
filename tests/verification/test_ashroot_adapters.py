"""Synthetic admission records are never verifier or application evidence."""
from unit_fixtures import synthetic_kani_environment
from pathlib import Path
from unittest.mock import patch
from contextlib import ExitStack
import copy,json,tempfile,unittest
import ashroot_adapters as g

class Admission(unittest.TestCase):
 def setUp(self):
  self.enterContext(patch.object(g.kani, "environment", return_value=synthetic_kani_environment(g.kani)))
  self.temp=tempfile.TemporaryDirectory(prefix='ashroot-adapters-admission-',dir=g.kani.TEMP);self.addCleanup(self.temp.cleanup);self.out=Path(self.temp.name)
  self.enterContext(patch.dict(g.kani.EXPECTED_HARNESSES));self.enterContext(patch.dict(g.kani.NEGATIVE_CONTROLS));g.register()
 def report(self,suite):
  negative=suite in g.NEGATIVES;results=[]
  for name,items in g.inventory(suite).items():
   checks=copy.deepcopy(items)
   if negative:next(c for c in checks if g.NEGATIVES[suite] in c['description'])['status']='Failure'
   results.append({'harness_id':name,'status':'Failure' if negative else 'Success','checks':checks})
  return {'tools':{'kani':g.kani.PIN['version'],'rustc':g.kani.PIN['rustc_version'],'cbmc':g.kani.PIN['cbmc_version']+' pinned'},
   'metadata':{'target':g.kani.PIN['target']},'verification_results':{'summary':{'status':'completed','executed':1,'total_harnesses':1,'successful':0 if negative else 1,'failed':1 if negative else 0},'results':results}}
 def reseal(self,data,kind,qualification,external=None):
  identity={k:data[k] for k in ('factory','sdk','factory_status','sdk_status')}
  for name in ('inputs.json','checkpoint-seal.json'):
   if (self.out/name).exists():(self.out/name).unlink()
  with patch.object(g.run_receipt,'checkout',return_value=identity):g.run_receipt.write(g.ROOT,self.out,data)
  return g.checkpoint_seal.capture(self.out,kind=kind,qualification=qualification,external=external)
 def proof_fixture(self,suite='callback'):
  files,fragments=g.stage(self.out,suite);env=g.environment(self.out);argv=g.command(self.out,suite);code=int(suite in g.NEGATIVES)
  data={'factory':'a'*40,'sdk':'b'*40,'factory_status':'','sdk_status':'','sources':g.snapshot(),'staged':files,'binaries':{},'suite':suite,
   'scope':g.scope(suite),'command':argv,'cwd':str(g.ROOT),'environment':env,'helper_environment':dict(g.BASE),
   'profile':{'target':g.kani.PIN['target'],'harness_seconds':90,'outer_seconds':180,'unwind':g.unwind(suite)},'sourceFragments':fragments,
   'manifest_sha256':g.kani.sha(g.MANIFEST),'inventory':g.inventory(suite)}
  report=self.report(suite);(self.out/'result.json').write_text(json.dumps(report))
  for suffix,value in (('stdout',''),('stderr',''),('log',''),('exit',str(code)+'\n')):(self.out/('run.'+suffix)).write_text(value)
  row={'command':argv,'cwd':str(g.ROOT),'environment':env,'returncode':code,'capped':False,'timeout_seconds':180}
  (self.out/'run.process.json').write_text(json.dumps(row))
  qualification={'suite':suite,'summary':g.validate(report,suite,code),'exit':code}
  identity={k:data[k] for k in ('factory','sdk','factory_status','sdk_status')}
  self.enterContext(patch.object(g.run_receipt,'checkout',return_value=identity));self.enterContext(patch.object(g.kani.kani_install,'verify'))
  return data,qualification
 def test_source_projection_keeps_exact_callback_body_and_real_buffer(self):
  source=g.canonical('callback')[0]['main.rs'].decode();g.public_projection(g.complete_item(source,'pub fn with_row<R>('))
  self.assertEqual(source.count('pub struct NodeBuffer('),1);self.assertEqual(source.count('impl NodeBuffer {'),1)
  self.assertIn('pub const NODE_BYTES: usize = 4096;',source)
  self.assertIn('std::cell::RefMut',source);self.assertIn('drop(_context.buffer.take());',source)
  self.assertIn('if self.buffer.is_none() {',source)
 def test_public_projection_independently_rejects_guard_omission(self):
  source=g.canonical('callback')[0]['main.rs'].decode();method=g.complete_item(source,'pub fn with_row<R>(')
  with self.assertRaisesRegex(RuntimeError,'projection erasure'):g.public_projection(method.replace('drop(_context.buffer.take());','let _ = &_context.buffer;'))
 def test_fused_bodies_differ_only_in_explicit_header_and_entry_seam(self):
  source=g.canonical('affine-replace')[0]['main.rs'].decode();original=g.complete_item(g.NATIVE.read_text(),'impl<R: NyxusData> RowStorage<Nyxus> for R {')
  for anchor in ("fn edit_with<'a",'fn remove_with<'):
   a=g.complete_item(source,anchor);b=g.complete_item(original,anchor)
   a=a[a.index('{'):].replace('use crate::entry_law::Entry;','use std::collections::btree_map::Entry;');b=b[b.index('{'):]
   self.assertEqual(a,b)
  self.assertNotIn('pub struct Map<',source);self.assertIn('pub struct Box<',source)
  law=(g.PROOFS/'kani/entry_law.rs').read_text();self.assertNotIn('unsafe',law);self.assertIn('assert!(key==0',law)
 def test_every_authored_assertion_and_cover_is_required_reachable_once(self):
  for suite in g.ACTIVE_SUITES:
   report=self.report(suite);code=int(suite in g.NEGATIVES);g.validate(report,suite,code)
   for i in range(len(report['verification_results']['results'][0]['checks'])):
    for mode in ('omit','duplicate','dead'):
     changed=copy.deepcopy(report);checks=changed['verification_results']['results'][0]['checks']
     if mode=='omit':checks.pop(i)
     elif mode=='duplicate':checks.append(copy.deepcopy(checks[i]))
     else:checks[i]['status']='Unsatisfiable' if checks[i]['category']=='cover' else 'Unreachable'
     with self.subTest(suite=suite,i=i,mode=mode),self.assertRaises(RuntimeError):g.validate(changed,suite,code)
 def test_negative_fails_only_at_designated_source_claim(self):
  for suite in g.NEGATIVES:
   report=self.report(suite);failed=next(c for c in report['verification_results']['results'][0]['checks'] if c['status']=='Failure');failed['location']['line']='1'
   with self.subTest(suite=suite),self.assertRaises(RuntimeError):g.validate(report,suite,1)
   report=self.report(suite);report['verification_results']['results'][0]['checks'].append({'category':'pointer','description':'foreign','status':'Failure'})
   with self.assertRaises(RuntimeError):g.validate(report,suite,1)
 def test_resealed_full_canonical_proof_is_consumed(self):
  data,q=self.proof_fixture();seal=self.reseal(data,'ashroot-adapters-kani',q);g.audit(self.out,seal)
 def test_resealed_scope_environment_commands_cwd_target_and_budget_drift(self):
  data,q=self.proof_fixture();original=copy.deepcopy(data)
  for field in ('scope','environment','command','cwd','profile','inventory'):
   data=copy.deepcopy(original)
   if field=='environment':data[field]['LD_PRELOAD']='foreign'
   elif field=='command':data[field]=data[field]+['--no-default-checks']
   elif field=='profile':data[field]['harness_seconds']=91
   elif field=='inventory':data[field]={}
   else:data[field]='foreign'
   row=json.loads((self.out/'run.process.json').read_text())
   for key in ('environment','command','cwd'):row[key]=data[key]
   (self.out/'run.process.json').write_text(json.dumps(row))
   seal=self.reseal(data,'ashroot-adapters-kani',q)
   with self.subTest(field=field),self.assertRaises(RuntimeError):g.audit(self.out,seal)
 def test_resealed_unlisted_source_build_and_config_are_rejected(self):
  data,q=self.proof_fixture()
  for extra in ('extra.rs','src/extra.rs','build.rs','.cargo/config.toml'):
   path=self.out/extra;path.parent.mkdir(exist_ok=True);path.write_text('// unlisted\n');changed=copy.deepcopy(data);changed['staged'][extra]=g.kani.sha(path)
   seal=self.reseal(changed,'ashroot-adapters-kani',q)
   with self.subTest(extra=extra),self.assertRaisesRegex(RuntimeError,'canonical proof declaration|unlisted authored'):g.audit(self.out,seal)
   path.unlink()
   if path.parent!=self.out:path.parent.rmdir()
 def test_symlinked_source_parent_is_rejected(self):
  g.stage(self.out,'callback');file=self.out/'main.rs';data=file.read_bytes();file.unlink();(self.out/'temp').mkdir();target=self.out/'temp/other';target.write_bytes(data);file.symlink_to(target)
  with self.assertRaisesRegex(RuntimeError,'nonregular'):g.verify_stage(self.out,'callback')
 def test_control_guards_accept_original_and_reject_independent_mutations(self):
  source=g.canonical('callback')[0]['main.rs'];(self.out/'main.rs').write_bytes(source);g.verify_stage(self.out,'callback')
  for old,new in ((b'if self.buffer.is_none() {',b'if true {'),(b'drop(_context.buffer.take());',b'let _ = &_context.buffer;')):
   (self.out/'main.rs').write_bytes(source.replace(old,new))
   with self.assertRaisesRegex(RuntimeError,'specialization changed'):g.verify_stage(self.out,'callback')
 def test_complete_environment_passed_to_real_child_and_recorded(self):
  env=dict(g.BASE);argv=['/usr/bin/env'];code,capped=g.execute(self.out,'run',argv,env,10)
  self.assertEqual((code,capped),(0,False));actual=dict(line.split('=',1) for line in (self.out/'run.stdout').read_text().splitlines());self.assertEqual(actual,env)
  g.process_record(self.out,'run',argv,env,10)
  for key,value in (('returncode',False),('capped',0),('environment',{}),('cwd','foreign'),('timeout_seconds',11)):
   row={'command':argv,'cwd':str(g.ROOT),'environment':env,'returncode':0,'capped':False,'timeout_seconds':10};row[key]=value;(self.out/'run.process.json').write_text(json.dumps(row))
   with self.subTest(key=key),self.assertRaises(RuntimeError):g.process_record(self.out,'run',argv,env,10)
 def test_fixed_environment_ignores_ambient_hooks(self):
  before=g.environment(self.out)
  with patch.dict(g.os.environ,{'LD_PRELOAD':'foreign','BASH_ENV':'foreign','CARGO_ENCODED_RUSTFLAGS':'foreign','RUSTC_WRAPPER':'foreign'}):self.assertEqual(g.environment(self.out),before)
  self.assertNotIn('LD_PRELOAD',before);self.assertNotIn('HOME',before)
 def test_physical_sdk_guard_names_only_exact_provisioned_link(self):
  with tempfile.TemporaryDirectory() as temp:
   base=Path(temp);root=base/'work';sdk=root/'cdk-rsx';ash=sdk/'crates/cdk-rsx-ashroot';master=base/'master';real=master/'cdk-rsx/.rustup';real.mkdir(parents=True);(master/'.git').mkdir()
   (ash/'src').mkdir(parents=True);(ash/'src/lib.rs').write_text('application');sdk.mkdir(parents=True,exist_ok=True);(sdk/'Cargo.toml').write_text('sdk');(sdk/'.rustup').symlink_to(real,target_is_directory=True)
   def git(path,*args):
    if args==('rev-parse','--git-common-dir'):return str(master/'.git')
    return 'cdk-rsx/crates/cdk-rsx-ashroot/src/lib.rs' if args==('ls-files','cdk-rsx/crates/cdk-rsx-ashroot') else 'Cargo.toml\ncrates/cdk-rsx-ashroot/src/lib.rs'
   with patch.object(g,'ROOT',root),patch.object(g,'ASH',ash),patch.object(g,'SDK',sdk),patch.object(g.kani,'git',side_effect=git):
    self.assertEqual(g.physical_native()['product_rustup']['target'],str(real))
    (sdk/'build.rs').write_text('unlisted')
    with self.assertRaisesRegex(RuntimeError,'population'):g.physical_native()
    (sdk/'build.rs').unlink();(sdk/'.rustup').unlink();wrong=base/'wrong';wrong.mkdir();(sdk/'.rustup').symlink_to(wrong,target_is_directory=True)
    with self.assertRaisesRegex(RuntimeError,'Rustup link'):g.physical_native()
    (sdk/'.rustup').unlink();(sdk/'.rustup').symlink_to(real,target_is_directory=True);(sdk/'Cargo.toml').unlink();external=base/'external';external.write_text('foreign');(sdk/'Cargo.toml').symlink_to(external)
    with self.assertRaisesRegex(RuntimeError,'nonregular'):g.physical_native()
 def test_effective_configuration_rejects_unlisted_private_and_ancestor_inputs(self):
  with tempfile.TemporaryDirectory() as temp:
   home=Path(temp);(home/'config.toml').write_text('[build]')
   with self.assertRaisesRegex(RuntimeError,'configuration'):g.configuration(self.out,home)
  path=self.out/'.cargo';path.mkdir();(path/'config').write_text('[build]')
  with self.assertRaisesRegex(RuntimeError,'configuration'):g.configuration(self.out,self.out/'empty-home')
 def test_dirty_checkout_stops_before_any_authentication(self):
  with patch.object(g.run_receipt,'checkout',side_effect=RuntimeError('dirty')),patch.object(g.kani.kani_install,'capture') as tool,patch.object(g.native_witness,'compiler_identity') as compiler:
   for fn,args in ((g.run,('callback',)),(g.native,())):
    with self.assertRaisesRegex(RuntimeError,'dirty'):fn(*args)
   tool.assert_not_called();compiler.assert_not_called()
 def test_complete_native_authored_source_closure(self):
  paths=set(g.inputs(True))
  for repo,prefix in ((g.ROOT,'cdk-rsx/crates/cdk-rsx-ashroot'),(g.ROOT/'cdk-rsx','.')):
   self.assertTrue({repo/n for n in g.kani.git(repo,'ls-files',prefix).splitlines()}<=paths)

 def native_fixture(self):
  identity={'factory':'a'*40,'sdk':'b'*40,'factory_status':'','sdk_status':''};env=dict(g.BASE)
  tool=self.out/'target/qualified/bin';tool.mkdir(parents=True)
  for name in ('rustc','cargo'):(tool/name).write_text('synthetic '+name);(tool/name).chmod(0o755)
  compiler={'path':str(tool/'rustc'),'sha256':g.kani.sha(tool/'rustc'),'version':'mocked qualified compiler'};cargo=tool/'cargo'
  commands=g.native_commands(cargo);binaries={'compiler':compiler,'cargo':{'path':str(cargo),'sha256':g.kani.sha(cargo)}}
  artifacts={};rows=[]
  for index,target in enumerate(sorted({t for t,_ in g.NATIVE_CASES})):
   token=f'{index:016x}';binary=self.out/'target'/g.kani.PIN['target']/'debug/build/cdk-rsx-ashroot'/token/'out'/(target+'-'+token);binary.parent.mkdir(parents=True);binary.write_text('synthetic '+target);binary.chmod(0o755)
   artifacts[target]=binary;rows.append({'reason':'compiler-artifact','executable':str(binary),'manifest_path':str(g.ASH/'Cargo.toml'),
    'target':{'name':target,'src_path':str(g.ASH/'tests'/(target+'.rs')),'kind':['test']},'profile':{'test':True}})
  def process(label,command,cap,stdout):
   for suffix,value in (('stdout',stdout),('stderr',''),('log',stdout),('exit','0\n')):(self.out/(label+'.'+suffix)).write_text(value)
   (self.out/(label+'.process.json')).write_text(json.dumps({'command':command,'cwd':str(g.ASH),'environment':env,'returncode':0,'capped':False,'timeout_seconds':cap}))
  process('version',commands['version'],30,'synthetic cargo\n');process('metadata',commands['metadata'],120,json.dumps({'packages':[]}));process('build',commands['build'],180,'\n'.join(json.dumps(r) for r in rows))
  for index,(target,name) in enumerate(g.NATIVE_CASES):process('case-'+str(index),[str(artifacts[target]),'--exact',name],30,'\nrunning 1 test\ntest '+name+' ... ok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s\n')
  (self.out/'native-tests.json').write_text(json.dumps(g.NATIVE_CASES));(self.out/'native.json').write_text(json.dumps({'artifacts':{n:{'path':str(p.relative_to(self.out)),'sha256':g.kani.sha(p)} for n,p in artifacts.items()},'dependencies':{}}))
  data={**identity,'sources':{},'staged':{'native-tests.json':g.kani.sha(self.out/'native-tests.json')},'binaries':binaries,'scope':g.NATIVE_SCOPE,
   'commands':commands,'cwd':str(g.ASH),'target':g.kani.PIN['target'],'environment':env,'helper_environment':dict(g.BASE),'imports':{},'sysroot':{},
   'provisioned':{'mocked-provisioned-boundary':True},'budgets':{'version':30,'metadata':120,'build':180,'case':30},'tests':[list(c) for c in g.NATIVE_CASES]}
  self.enterContext(patch.object(g.run_receipt,'checkout',return_value=identity));self.enterContext(patch.object(g,'snapshot',return_value={}))
  self.enterContext(patch.object(g.native_witness,'compiler_identity',return_value=compiler));self.enterContext(patch.object(g,'native_environment',return_value=(env,{},{})))
  self.enterContext(patch.object(g,'physical_native',return_value=data['provisioned']));self.enterContext(patch.object(g.native_sdk,'dependency_snapshot',return_value={}))
  external={compiler['path']:compiler['sha256'],str(cargo):binaries['cargo']['sha256']}
  return data,external
 def test_native_fixture_mocks_setup_boundaries_but_reconstructs_admission(self):
  data,external=self.native_fixture();seal=self.reseal(data,'ashroot-adapters-native',{'cases':6},external);g.audit(self.out,seal)
 def test_resealed_native_environment_scope_cwd_and_command_drift(self):
  data,external=self.native_fixture()
  for field in ('scope','environment','cwd','target','budgets','commands','provisioned'):
   changed=copy.deepcopy(data)
   if field=='environment':changed[field]['LD_AUDIT']='foreign'
   elif field=='commands':changed[field]['build'].append('--foreign')
   else:changed[field]='foreign'
   seal=self.reseal(changed,'ashroot-adapters-native',{'cases':6},external)
   with self.subTest(field=field),self.assertRaises(RuntimeError):g.audit(self.out,seal)
 def test_resealed_native_actual_exit_and_artifact_target_drift(self):
  data,external=self.native_fixture();path=self.out/'case-0.process.json';original=path.read_text();row=json.loads(original);row['returncode']=False;path.write_text(json.dumps(row))
  seal=self.reseal(data,'ashroot-adapters-native',{'cases':6},external)
  with self.assertRaisesRegex(RuntimeError,'actual process'):g.audit(self.out,seal)
  path.write_text(original);path=self.out/'build.stdout';rows=[json.loads(x) for x in path.read_text().splitlines()];rows[0]['target']['name']='foreign';path.write_text('\n'.join(json.dumps(r) for r in rows));(self.out/'build.log').write_text(path.read_text()+(self.out/'build.stderr').read_text())
  seal=self.reseal(data,'ashroot-adapters-native',{'cases':6},external)
  with self.assertRaisesRegex(RuntimeError,'artifact missing'):g.audit(self.out,seal)
 def test_resealed_body_and_projection_controls_are_independently_rejected(self):
  for kind in ('body','erasure'):
   for path in self.out.iterdir():
    if path.is_file():path.unlink()
   files,fragments=g.stage(self.out,'callback');path=self.out/'main.rs';old,new=('drop(_context.buffer.take());','let _ = &_context.buffer;') if kind=='erasure' else ('if self.buffer.is_none() {','if true {');path.write_text(path.read_text().replace(old,new))
   data={'factory':'a'*40,'sdk':'b'*40,'factory_status':'','sdk_status':'','sources':g.snapshot(),'staged':{'main.rs':g.kani.sha(path)},'binaries':{},'control':kind,
    'scope':'Exact source/projection admission control, not compiler erasure or a physical backend theorem.','cwd':str(g.ROOT),'helper_environment':dict(g.BASE),'sourceFragments':fragments}
   with patch.object(g.run_receipt,'checkout',return_value={k:data[k] for k in ('factory','sdk','factory_status','sdk_status')}):
    seal=self.reseal(data,'ashroot-adapters-control',{'control':kind,'status':'EXPECTED_REJECTION'});g.audit(self.out,seal)
    if kind=='erasure':
     with patch.object(g,'public_projection'),self.assertRaisesRegex(RuntimeError,'audited mutation admitted'):g.audit(self.out,seal)

if __name__=='__main__':unittest.main()
