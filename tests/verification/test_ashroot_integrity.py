"""Synthetic admission tests; their reports are never verifier evidence."""
from unit_fixtures import synthetic_kani_environment
from pathlib import Path
from unittest.mock import patch
import copy,json,tempfile,unittest
import ashroot_integrity as subject

class Admission(unittest.TestCase):
 def setUp(self):
  self.enterContext(patch.object(subject.kani, "environment", return_value=synthetic_kani_environment(subject.kani)))
  self.enterContext(patch.dict(subject.kani.EXPECTED_HARNESSES));self.enterContext(patch.dict(subject.kani.NEGATIVE_CONTROLS));subject.register()
 def report(self,suite,out=None):
  required=subject.obligations(suite);negative=suite in subject.NEGATIVES or suite in subject.FATALS
  results=[]
  for h,rows in required.items():
   checks=[o.check() for o in rows]
   if suite in subject.NEGATIVES:
    next(c for c in checks if subject.NEGATIVES[suite] in c['description'])['status']='Failure'
   if suite in subject.FATALS:
    next(c for c in checks if 'UNEXPECTED_RETURN_AFTER_APPROVED_FAILURE' in c['description'])['status']='Unreachable'
    designated=subject.fatal_obligation(out,suite)
    if 'open' in suite:checks.append(designated.check('Failure'))
    else:next(c for c in checks if subject.inventory.check_identity(c)==designated)['status']='Failure'
   results.append({'harness_id':h,'status':'Failure' if negative else 'Success','checks':checks})
  n=len(results)
  return {'tools':{'kani':subject.kani.PIN['version'],'rustc':subject.kani.PIN['rustc_version'],'cbmc':subject.kani.PIN['cbmc_version']+' pinned'},'metadata':{'target':subject.kani.PIN['target']},'verification_results':{'summary':{'status':'completed','executed':n,'total_harnesses':n,'successful':0 if negative else n,'failed':n if negative else 0},'results':results}}
 def test_actual_selected_bodies_and_metadata_retained(self):
  files,fragments=subject.canonical();protocol=files['protocol.rs'].decode();index=files['index.rs'].decode()
  for anchor in ('gate.begin();','gate.finish();','Row::edit_with','Row::get','Row::put','if table == TABLE && key == id','panic!("Ashroot commit failed")'):
   self.assertIn(anchor,protocol)
  for anchor in ('if true','storage.conflict(key, Some(id)).is_some()','!check(TargetPosition::<SELF>::INDEX, key)?','pub(crate) const fn has_target','Foreign::<SELF>::TARGET'):
   self.assertIn(anchor,index)
  for name,path in subject.SOURCES.items():self.assertEqual(files['original/'+name],path.read_bytes())
  for anchor in ('Database::mutate_locked','RowStorage::edit_with','Unique::prepare','Foreign::prepare','Pair::prepare','ForeignTail::prepare','Nil::prepare','schema::has_target'):self.assertIn(anchor,fragments)
 def test_resealed_changed_body_and_same_byte_symlink_refused(self):
  for kind in ('changed','symlink'):
   with self.subTest(kind=kind),tempfile.TemporaryDirectory() as d:
    out=Path(d);subject.stage(out);subject.verify_stage(out);p=out/'protocol.rs'
    if kind=='changed':p.write_bytes(p.read_bytes().replace(b'gate.begin();',b'gate.finish();',1))
    else:q=out/'other.rs';p.rename(q);p.symlink_to(q)
    with self.assertRaisesRegex(RuntimeError,'exact specialization changed'):subject.verify_stage(out)
 def test_concrete_macro_and_mode_population_are_checked(self):
  original=subject.SOURCES['index.rs'].read_text();subject.unique_macro(original)
  with self.assertRaisesRegex(RuntimeError,'macro invocation changed'):subject.unique_macro(original.replace('ordered!(Unique, true);','ordered!(Unique, false);'))
  with self.assertRaisesRegex(RuntimeError,'macro invocation changed'):subject.unique_macro(original+'\nordered!(Unique, false);\n')
  original=subject.SOURCES['backend/mod.rs'].read_text();subject.mode_declaration(original)
  with self.assertRaisesRegex(RuntimeError,'mode population changed'):subject.mode_declaration(original.replace('    Upsert,','    Upsert,\n    NewMode,',1))
 def test_every_declared_obligation_is_required_and_reachable(self):
  for suite in subject.SUITES:
   with self.subTest(suite=suite),tempfile.TemporaryDirectory() as d:
    out=Path(d);subject.stage(out);report=self.report(suite,out);code=int(suite in subject.NEGATIVES or suite in subject.FATALS)
    subject.validate_report(report,suite,code,out)
    checks=report['verification_results']['results'][0]['checks']
    for i,c in enumerate(checks):
     altered=copy.deepcopy(report);altered['verification_results']['results'][0]['checks'].pop(i)
     with self.assertRaises(RuntimeError):subject.validate_report(altered,suite,code,out)
     altered=copy.deepcopy(report);altered['verification_results']['results'][0]['checks'][i]['status']='Unknown'
     with self.assertRaises(RuntimeError):subject.validate_report(altered,suite,code,out)
 def test_negative_and_fatal_location_and_single_failure(self):
  for suite in (*subject.NEGATIVES,*subject.FATALS):
   with self.subTest(suite=suite),tempfile.TemporaryDirectory() as d:
    out=Path(d);subject.stage(out);report=self.report(suite,out)
    next(c for c in report['verification_results']['results'][0]['checks'] if c['status']=='Failure')['location']['column']='999'
    with self.assertRaises(RuntimeError):subject.validate_report(report,suite,1,out)
    report=self.report(suite,out);report['verification_results']['results'][0]['checks'].append({'category':'pointer','status':'Failure','description':'unrelated'})
    with self.assertRaises(RuntimeError):subject.validate_report(report,suite,1,out)
 def test_fatal_return_must_remain_unreachable(self):
  for suite in subject.FATALS:
   with tempfile.TemporaryDirectory() as d:
    out=Path(d);subject.stage(out);report=self.report(suite,out)
    next(c for c in report['verification_results']['results'][0]['checks'] if 'UNEXPECTED_RETURN' in c['description'])['status']='Success'
    with self.assertRaisesRegex(RuntimeError,'returned normally'):subject.validate_report(report,suite,1,out)
 def test_dirty_checkout_refused_before_tools(self):
  with patch.object(subject.run_receipt,'checkout',side_effect=RuntimeError('dirty')),patch.object(subject.kani.kani_install,'capture') as capture:
   with self.assertRaises(RuntimeError):subject.run('write')
   capture.assert_not_called()
 def test_tool_authentication_cannot_change_producer_identity(self):
  original={'factory':'f'*40,'sdk':'d'*40,'factory_status':'','sdk_status':''};current=dict(original)
  def authenticate(_):current['factory']='a'*40;return {}
  with tempfile.TemporaryDirectory() as d,patch.object(subject,'directory',return_value=Path(d)),patch.object(subject,'snapshot',return_value={}),patch.object(subject.run_receipt,'checkout',side_effect=lambda _:dict(current)),patch.object(subject.kani.kani_install,'capture',side_effect=authenticate),patch.object(subject.subprocess,'run') as process:
   with self.assertRaisesRegex(RuntimeError,'Recorded checkout identity/status differs'):subject.run('write')
   process.assert_not_called()
 def test_fixed_environment_and_unmodified_safety_command(self):
  with tempfile.TemporaryDirectory() as d:
   out=Path(d);env=subject.environment(out);argv=subject.command(out,'write')
   self.assertEqual(env['RUSTUP_AUTO_INSTALL'],'0');self.assertIn('PATH',subject.ENV_KEYS)
   self.assertIn('LD_PRELOAD',subject.ENV_KEYS);self.assertIn('CARGO_ENCODED_RUSTFLAGS',subject.ENV_KEYS)
   self.assertEqual(argv[argv.index('--harness-timeout')+1],'90s')
   for x in ('--no-unwinding-checks','--no-overflow-checks','--no-pointer-checks','--no-assertions'):self.assertNotIn(x,argv)
 def fixture(self,out,suite):
  staged,fragments=subject.stage(out);env=subject.environment(out);identities=subject.run_receipt.checkout(subject.ROOT)
  subject.run_receipt.write(subject.ROOT,out,{'sources':subject.snapshot(),'staged':staged,'binaries':{},'sourceFragments':fragments,'scope':subject.SCOPE,'suite':suite,'command':subject.command(out,suite),'environment':{k:env.get(k) for k in subject.ENV_KEYS},'inventory':{h:[o.check() for o in rows] for h,rows in subject.obligations(suite).items()}})
  report=self.report(suite,out);code=int(suite in subject.NEGATIVES or suite in subject.FATALS)
  (out/'result.json').write_text(json.dumps(report));(out/'run.log').write_text('Synthetic validator fixture only\n');(out/'process.json').write_text(json.dumps({'command':subject.command(out,suite),'returncode':code}))
  return subject.checkpoint_seal.capture(out,kind='ashroot-integrity',qualification={'suite':suite,'child_exit':code,'summary':subject.validate_report(report,suite,code,out)})
 def test_audit_reconstructs_environment_command_exit_and_inventory(self):
  identities={'factory':'f'*40,'sdk':'d'*40,'factory_status':'','sdk_status':''}
  for kind in ('environment-subset','environment-value','command','exit','inventory','scope','stage-inventory'):
   with self.subTest(kind=kind),tempfile.TemporaryDirectory() as d,patch.object(subject.run_receipt,'checkout',return_value=identities),patch.object(subject.kani.kani_install,'verify'):
    out=Path(d);seal=self.fixture(out,'write');subject.audit(out,seal)
    meta=json.loads((out/'inputs.json').read_text());process=json.loads((out/'process.json').read_text())
    if kind=='environment-subset':meta['environment'].pop('PATH')
    elif kind=='environment-value':meta['environment']['RUSTFLAGS']='changed'
    elif kind=='command':meta['command'].append('--no-pointer-checks')
    elif kind=='inventory':meta['inventory']={}
    elif kind=='scope':meta['scope']='Unconditional actual SDK backend theorem'
    elif kind=='stage-inventory':meta['staged'].pop('protocol.rs')
    else:process['returncode']=1
    (out/'inputs.json').write_text(json.dumps(meta));(out/'process.json').write_text(json.dumps(process));(out/subject.checkpoint_seal.NAME).unlink()
    qualification={'suite':'write','child_exit':0,'summary':self.report('write')['verification_results']['summary']}
    seal=subject.checkpoint_seal.capture(out,kind='ashroot-integrity',qualification=qualification)
    with self.assertRaises(RuntimeError):subject.audit(out,seal)
 def test_checkpoint_inventory_addition_and_content_changes_reject(self):
  identities={'factory':'f'*40,'sdk':'d'*40,'factory_status':'','sdk_status':''}
  for kind in ('extra','changed','missing'):
   with tempfile.TemporaryDirectory() as d,patch.object(subject.run_receipt,'checkout',return_value=identities):
    out=Path(d);seal=self.fixture(out,'write')
    if kind=='extra':(out/'extra').write_text('unreviewed')
    elif kind=='changed':(out/'run.log').write_text('different')
    else:(out/'result.json').unlink()
    with self.assertRaises(RuntimeError):subject.audit(out,seal)
 def test_body_control_scope_is_reconstructed_too(self):
  identities={'factory':'f'*40,'sdk':'d'*40,'factory_status':'','sdk_status':''}
  with tempfile.TemporaryDirectory() as d,patch.object(subject.run_receipt,'checkout',return_value=identities):
   out=Path(d);files,fragments=subject.stage(out);path=out/'protocol.rs';path.write_bytes(path.read_bytes().replace(b'Row::put(&mut state.rows, id, input, context);',b'let _ = (&mut state.rows, id, input, context);'));files['protocol.rs']=subject.kani.sha(path)
   subject.run_receipt.write(subject.ROOT,out,{'sources':subject.snapshot(),'staged':files,'binaries':{},'sourceFragments':fragments,'scope':subject.SCOPE,'suite':'body-control'})
   qualification={'suite':'body-control','status':'EXPECTED_CANONICAL_BODY_REJECTION'}
   seal=subject.checkpoint_seal.capture(out,kind='ashroot-integrity',qualification=qualification);subject.audit(out,seal)
   meta=json.loads((out/'inputs.json').read_text());meta['scope']='No assumptions';(out/'inputs.json').write_text(json.dumps(meta));(out/subject.checkpoint_seal.NAME).unlink()
   seal=subject.checkpoint_seal.capture(out,kind='ashroot-integrity',qualification=qualification)
   with self.assertRaisesRegex(RuntimeError,'scope changed'):subject.audit(out,seal)

if __name__=='__main__':unittest.main()
