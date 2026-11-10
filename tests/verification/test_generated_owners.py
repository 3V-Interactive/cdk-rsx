"""Synthetic admission tests; these records are never verifier evidence."""
from unit_fixtures import synthetic_kani_environment
from contextlib import ExitStack
import hashlib
import copy
import json
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import generated_owners as g


class Admission(unittest.TestCase):
 def setUp(self):
  self.enterContext(patch.object(g.kani, "environment", return_value=synthetic_kani_environment(g.kani)))
  self.temp=tempfile.TemporaryDirectory(prefix='generated-owners-admission-',dir=g.kani.TEMP)
  self.addCleanup(self.temp.cleanup);self.out=Path(self.temp.name)
  canonical=g.native_staged()
  for name,data in canonical.items():
   path=self.out/name;path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(data)
  # Synthetic admission records use a private SDK population. They must not
  # depend on ignored build/cache files in the developer's product checkout.
  self.sdk_temp=tempfile.TemporaryDirectory(prefix='generated-owners-sdk-',dir=g.kani.TEMP)
  self.addCleanup(self.sdk_temp.cleanup);sdk_root=Path(self.sdk_temp.name)
  self.sdk=sdk_root/'cdk-rsx/crates';self.sdk.mkdir(parents=True)
  (self.sdk/'lib.rs').write_text('// synthetic authored SDK input\n')
  physical=g.physical_inputs
  def isolated_physical(output,lock_hash=None):
   with patch.object(g,'ROOT',sdk_root),patch.object(g,'SDK',self.sdk),\
     patch.object(g,'native_staged',return_value=canonical),\
     patch.object(g.kani,'git',return_value='crates/lib.rs'):
    return physical(output,lock_hash)
  self.enterContext(patch.object(g,'physical_inputs',side_effect=isolated_physical))
 def test_exact_physical_stage(self):
  self.assertEqual(set(g.physical_inputs(self.out)),{'Cargo.toml','Cargo.lock','src/lib.rs'})
 def test_private_sdk_population_rejects_unlisted_and_symlink_inputs(self):
  extra=self.sdk/'unlisted.pyc';extra.write_bytes(b'ignored cache')
  with self.assertRaisesRegex(RuntimeError,'unlisted SDK'):g.physical_inputs(self.out)
  extra.unlink();source=self.sdk/'lib.rs';source.unlink();source.symlink_to(self.out/'src/lib.rs')
  with self.assertRaisesRegex(RuntimeError,'nonregular/symlink'):g.physical_inputs(self.out)
 def test_unlisted_autodiscovered_sources(self):
  for name in ('src/hidden.rs','tests/hidden.rs','examples/hidden.rs','benches/hidden.rs','build.rs','.cargo/config.toml','rust-toolchain.toml'):
   with self.subTest(name=name):
    path=self.out/name;path.parent.mkdir(parents=True,exist_ok=True);path.write_text('unlisted')
    with self.assertRaises(RuntimeError):g.physical_inputs(self.out)
    path.unlink()
    if name.split('/')[0] not in ('src',name):path.parent.rmdir()
 def test_symlink_source_and_parent(self):
  path=self.out/'src/lib.rs';original=path.read_bytes();path.unlink();path.symlink_to(self.out/'Cargo.toml')
  with self.assertRaisesRegex(RuntimeError,'nonregular/symlink'):g.physical_inputs(self.out)
  path.unlink();path.write_bytes(original);(self.out/'target').mkdir();path.parent.rename(self.out/'target/source');path.parent.symlink_to(self.out/'target/source',target_is_directory=True)
  with self.assertRaisesRegex(RuntimeError,'symlink'):g.physical_inputs(self.out)
 def test_reconstructed_ancestor_configuration(self):
  path=self.out/'.cargo';path.mkdir();(path/'config').write_text('[build]\njobs=2\n')
  with self.assertRaisesRegex(RuntimeError,'configuration'):g.effective_configuration(self.out)
 def test_private_home_configuration(self):
  with tempfile.TemporaryDirectory(dir=g.kani.TEMP) as base:
   home=Path(base)/'product-cargo-home';home.mkdir();(home/'config.toml').write_text('[build]\njobs=2\n')
   with patch.object(g.kani,'TEMP',Path(base)):
    with self.assertRaisesRegex(RuntimeError,'configuration'):g.effective_configuration(self.out)
 def test_symlink_configuration_parent(self):
  (self.out/'.cargo').symlink_to(self.out/'absent',target_is_directory=True)
  with self.assertRaisesRegex(RuntimeError,'configuration parent'):g.effective_configuration(self.out)
 def test_pending_body_control_changes_actual_source(self):
  canonical,_=g.staged('loan');mutated=g.body_files()
  self.assertNotEqual(canonical,mutated)
  self.assertEqual(mutated['main.rs'].count(b'pending.value = None; drop(create());'),1)
 def test_observers_are_complete_and_read_only(self):
  self.assertEqual(len(g.observer_inventory()),8)
  actual=(g.PROOFS/'kani/observations.rs').read_text()
  for extra in ('let _loan=ContextLoan::new();','with_storage(|s|s.frame_finish()).unwrap();','drop(Box::new(1));'):
   changed=actual.replace('fn observe_split_source(){','fn observe_split_source(){'+extra)
   original=Path.read_text
   def read(path,*args,**kwargs):return changed if path==g.PROOFS/'kani/observations.rs' else original(path,*args,**kwargs)
   with patch.object(Path,'read_text',read):
    with self.assertRaisesRegex(RuntimeError,'observer'):g.observer_inventory()
 def test_manifest_independent_obligations(self):
  g.register();manifest=g.tomllib.loads(g.MANIFEST.read_text())
  counts={}
  for suite,(_,name) in g.SUITES.items():
   required=g.kani.kani_obligations.required('generated-owners-'+suite,{'proofs::'+name},manifest=manifest)
   rows=required['proofs::'+name];counts[suite]=(sum(r.category=='assertion' for r in rows),sum(r.category=='cover' for r in rows))
  self.assertEqual(counts,{'loan':(8,1),'emitted-original':(8,1),'emitted':(14,1),'partial':(12,1),'empty':(7,1),'raw-negative':(13,1)})
 def test_fixed_environments_ignore_ambient(self):
  with patch.object(g.kani,'environment',return_value={'PATH':'poison','HOME':'poison'}):
   before=g.selected_environment(self.out)
   with patch.dict(os.environ,{'PATH':'poison','RUSTFLAGS':'poison','RUSTUP_TOOLCHAIN':'poison','CARGO_TARGET_DIR':'poison'}):
    self.assertEqual(before,g.selected_environment(self.out))
  self.assertNotIn('HOME',before);self.assertNotIn('LD_PRELOAD',before)
  fake=self.out/'compiler';(fake/'bin').mkdir(parents=True);(fake/'lib').mkdir();(fake/'lib/std').write_text('immutable')
  with patch.object(g.native_sdk,'native_environment',return_value=({'PATH':'ignored'},{})):
   first=g.native_environment(self.out,fake/'bin/rustc')
   with patch.dict(os.environ,{'PATH':'poison','CARGO_HOME':'poison','RUSTUP_TOOLCHAIN':'poison'}):self.assertEqual(first,g.native_environment(self.out,fake/'bin/rustc'))
  self.assertNotIn('RUSTUP_TOOLCHAIN',first[0])

 def native_fixture(self):
  checkout={'factory':'frozen','sdk':'sdk','factory_status':'','sdk_status':''}
  compiler={'path':'/qualified/bin/rustc','sha256':'c'*64,'version':'qualified'};cargo=Path('/qualified/bin/cargo');env={'FIXED':'true'}
  binary=self.out/'target/x86_64-unknown-linux-gnu/debug/build/generated-owners-native/0123456789abcdef/out/generated_owners_native-0123456789abcdef';binary.parent.mkdir(parents=True);binary.write_text('synthetic native binary')
  commands=g.native_commands(self.out,cargo);graph={'packages':[]}
  data={**checkout,'sources':{},'staged':g.physical_inputs(self.out),'scope':g.NATIVE_SCOPE,'compiler':compiler,
   'cargo':{'path':str(cargo),'sha256':'d'*64},'imports':{},'sysroot':{},'environment':env,
   'commands':commands,'cwd':str(self.out),'tests':list(g.NATIVE_TESTS),'dependencies':{},'effective_configuration':g.effective_configuration(self.out),'execution_profile':g.native_execution_profile()}
  (self.out/'inputs.json').write_text(json.dumps(data))
  labels=('version','resolve','metadata','build','expand','list',*('test-'+str(i) for i in range(len(g.NATIVE_TESTS))))
  for label in labels:
   command=commands.get(label);stdout=''
   if label in ('resolve','metadata'):stdout=json.dumps(graph)
   if label=='build':stdout=json.dumps({'reason':'compiler-artifact','target':{'name':'generated_owners_native'},'executable':str(binary)})
   if label=='list':command=[str(binary),'--list','--format=terse'];stdout='\n'.join(n+': test' for n in g.NATIVE_TESTS)
   if label.startswith('test-'):
    command=[str(binary),'--exact',g.NATIVE_TESTS[int(label[5:])],'--test-threads=1','--format=terse'];stdout='1 passed; 0 failed; 0 ignored; 0 measured; 5 filtered out'
   (self.out/(label+'.stdout')).write_text(stdout);(self.out/(label+'.stderr')).write_text('')
   (self.out/(label+'.process.json')).write_text(json.dumps({'command':command,'cwd':str(self.out),'returncode':0,'environment':env,'timeout_seconds':g.native_timeout(label)}))
  stack=self.enterContext(ExitStack())
  stack.enter_context(patch.object(g.run_receipt,'checkout',return_value=checkout))
  stack.enter_context(patch.object(g,'sources',return_value=[]))
  stack.enter_context(patch.object(g.native_witness,'compiler_identity',return_value=compiler))
  stack.enter_context(patch.object(g.native_witness,'executable_hash',return_value='d'*64))
  stack.enter_context(patch.object(g,'native_environment',return_value=(env,{},{})))
  stack.enter_context(patch.object(g.native_sdk,'dependency_snapshot',return_value={}))
  original_run=g.subprocess.run
  def version_only(command,*args,**kwargs):
   if command==[str(cargo),'--version']:return g.subprocess.CompletedProcess(command,0,'','')
   return original_run(command,*args,**kwargs)
  stack.enter_context(patch.object(g.subprocess,'run',side_effect=version_only))
  record={'kind':'native','status':'FINITE_NATIVE_PASS','binary':str(binary),'binary_sha256':g.kani.sha(binary)}
  return record
 def reseal(self,record):
  seal=self.out/'completed.json'
  if seal.exists():seal.unlink()
  digest=g.seal(self.out,record);return digest
 def test_native_reconsume_constructs_full_admission(self):
  record=self.native_fixture();self.assertEqual(g.reconsume(self.out,self.reseal(record))['tests'],6)
 def test_resealed_unlisted_native_source(self):
  record=self.native_fixture();path=self.out/'src/hidden.rs';path.write_text('fn hidden(){}')
  data=json.loads((self.out/'inputs.json').read_text());data['staged']['src/hidden.rs']=g.kani.sha(path);(self.out/'inputs.json').write_text(json.dumps(data))
  with self.assertRaisesRegex(RuntimeError,'unlisted Cargo/source'):g.reconsume(self.out,self.reseal(record))
 def test_resealed_native_profile_drift(self):
  record=self.native_fixture();original=(self.out/'inputs.json').read_text()
  for field,value in (('environment',{'POISON':'true'}),('scope','expanded theorem'),('cwd','/elsewhere'),('effective_configuration',{}),('execution_profile',{})):
   with self.subTest(field=field):
    data=json.loads(original);data[field]=value;(self.out/'inputs.json').write_text(json.dumps(data))
    with self.assertRaises(RuntimeError):g.reconsume(self.out,self.reseal(record))
 def test_resealed_native_actual_exit(self):
  record=self.native_fixture();path=self.out/'expand.process.json';data=json.loads(path.read_text());data['returncode']=False;path.write_text(json.dumps(data))
  with self.assertRaisesRegex(RuntimeError,'actual process'):g.reconsume(self.out,self.reseal(record))
 def test_resealed_native_expansion_command(self):
  record=self.native_fixture();path=self.out/'inputs.json';data=json.loads(path.read_text());data['commands']['expand'].append('--cfg=altered');path.write_text(json.dumps(data))
  with self.assertRaisesRegex(RuntimeError,'commands'):g.reconsume(self.out,self.reseal(record))
 def test_resealed_native_build_target(self):
  record=self.native_fixture();path=self.out/'build.stdout';path.write_text(json.dumps({'reason':'compiler-artifact','target':{'name':'different'},'executable':record['binary']}))
  with self.assertRaisesRegex(RuntimeError,'build executable'):g.reconsume(self.out,self.reseal(record))

 def report(self,suite):
  g.register();manifest=g.tomllib.loads(g.MANIFEST.read_text());key='generated-owners-'+suite
  required=g.kani.kani_obligations.required(key,g.kani.EXPECTED_HARNESSES[key],manifest=manifest)
  negative=suite in g.NEGATIVES;results=[]
  for name,items in required.items():
   checks=[item.check() for item in items]
   if negative:next(c for c in checks if g.NEGATIVES[suite] in c['description'])['status']='Failure'
   results.append({'harness_id':name,'status':'Failure' if negative else 'Success','checks':checks})
  return {'tools':{'kani':g.kani.PIN['version'],'rustc':g.kani.PIN['rustc_version'],'cbmc':g.kani.PIN['cbmc_version']+' pinned'},'metadata':{'target':g.kani.PIN['target']},'verification_results':{'summary':{'status':'completed','executed':1,'total_harnesses':1,'successful':0 if negative else 1,'failed':1 if negative else 0},'results':results}},manifest
 def test_every_authored_obligation_is_required_reachable_once(self):
  for suite in g.SUITES:
   report,manifest=self.report(suite);code=1 if suite in g.NEGATIVES else 0;g.validate_report(report,suite,code,manifest)
   for i in range(len(report['verification_results']['results'][0]['checks'])):
    for mode in ('omit','unreachable','duplicate'):
     changed=copy.deepcopy(report);rows=changed['verification_results']['results'][0]['checks']
     if mode=='omit':del rows[i]
     elif mode=='unreachable':rows[i]['status']='Unreachable'
     else:rows.append(copy.deepcopy(rows[i]))
     with self.assertRaises(RuntimeError):g.validate_report(changed,suite,code,manifest)
 def test_exact_negative_location_and_only_designated_failure(self):
  report,manifest=self.report('raw-negative');rows=report['verification_results']['results'][0]['checks']
  failed=next(r for r in rows if r['status']=='Failure');failed['location']['line']=str(int(failed['location']['line'])+1)
  with self.assertRaises(RuntimeError):g.validate_report(report,'raw-negative',1,manifest)
  report,manifest=self.report('raw-negative');rows=report['verification_results']['results'][0]['checks'];next(r for r in rows if r['category']=='assertion' and r['status']=='Success')['status']='Failure'
  with self.assertRaises(RuntimeError):g.validate_report(report,'raw-negative',1,manifest)
 def test_proof_resealed_scope_env_command_budget_cwd_target(self):
  report,_=self.report('loan');checkout={'factory':'f','sdk':'s','factory_status':'','sdk_status':''}
  files,fragments=g.stage(self.out,'loan');env=g.selected_environment(self.out)
  data={**checkout,'sources':g.snapshot(g.sources()),'staged':files,'toolIdentity':{},'sourceFragments':[hashlib.sha256(x.encode()).hexdigest() for x in fragments],'scope':g.scope_for('loan'),'suite':'loan','native_expansion':None,'command':g.expected_command(self.out,'loan'),'manifest_sha256':g.kani.sha(g.MANIFEST),'environment':env,'execution_profile':g.execution_profile('loan'),'cwd':str(g.ROOT)}
  # Native fixture files are unrelated to this raw-rustc stage.
  for name in ('Cargo.toml','Cargo.lock'):(self.out/name).unlink()
  (self.out/'run.log').write_text('');(self.out/'result.json').write_text(json.dumps(report));(self.out/'process.json').write_text(json.dumps({'command':data['command'],'cwd':str(g.ROOT),'child_exit_code':0}))
  metadata={'kind':'kani','child_exit_code':0,'status':'PASS','summary':report['verification_results']['summary']}
  with patch.object(g.run_receipt,'checkout',return_value=checkout),patch.object(g.kani.kani_install,'verify'):
   (self.out/'inputs.json').write_text(json.dumps(data));g.reconsume(self.out,self.reseal(metadata))
   changes={'scope':'expanded theorem','environment':{**env,'POISON':'x'},'command':data['command']+['--no-undefined-function-checks'],'cwd':'/elsewhere','execution_profile':{**data['execution_profile'],'harness_timeout':'91s'}}
   for field,value in changes.items():
    changed=copy.deepcopy(data);changed[field]=value;(self.out/'inputs.json').write_text(json.dumps(changed))
    with self.assertRaises(RuntimeError):g.reconsume(self.out,self.reseal(metadata))
 def test_checkout_change_during_authentication_refuses_before_stage(self):
  first={'factory':'a','sdk':'s','factory_status':'','sdk_status':''}
  with patch.object(g.run_receipt,'checkout',side_effect=[first,{**first,'factory':'b'}]),patch.object(g.kani.kani_install,'capture',return_value={}),patch.object(g,'directory') as directory:
   with self.assertRaisesRegex(RuntimeError,'checkout changed during authentication'):g.run('loan')
   directory.assert_not_called()

if __name__=='__main__':unittest.main()
