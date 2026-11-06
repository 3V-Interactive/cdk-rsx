from pathlib import Path
from unittest.mock import patch
import copy,tempfile,tomllib,unittest
import migration_values as subject

class MigrationAdmission(unittest.TestCase):
 def setUp(self):
  self.enterContext(patch.dict(subject.kani.EXPECTED_HARNESSES));self.enterContext(patch.dict(subject.kani.NEGATIVE_CONTROLS));subject.register()
 def report(self,suite):
  manifest=tomllib.loads(subject.MANIFEST.read_text());required=subject.kani.kani_obligations.required('migration-values-'+suite,subject.SUITES[suite][1],manifest=manifest)
  results=[];negative=suite in subject.NEGATIVES
  for harness,items in required.items():
   checks=[o.check() for o in items]
   if negative:next(c for c in checks if subject.NEGATIVES[suite] in c['description'])['status']='Failure'
   results.append({'harness_id':harness,'status':'Failure' if negative else 'Success','checks':checks})
  n=len(results)
  return {'tools':{'kani':subject.kani.PIN['version'],'rustc':subject.kani.PIN['rustc_version'],'cbmc':subject.kani.PIN['cbmc_version']+' pinned'},'metadata':{'target':subject.kani.PIN['target']},'verification_results':{'summary':{'status':'completed','executed':n,'total_harnesses':n,'successful':0 if negative else n,'failed':n if negative else 0},'results':results}},manifest
 def test_exact_sdk_bodies_and_explicit_mutant(self):
  original=subject.BUILD.read_bytes().replace(b'use super::{EncodedNode, Key, Map, Node, must};',b'use crate::std;\nuse super::{EncodedNode, Key, Map, Node, must};')
  for suite in subject.SUITES:
   with tempfile.TemporaryDirectory() as d:
    out=Path(d);files,_=subject.stage(out,suite);subject.verify_stage(out,suite)
    self.assertEqual((out/'transform.rs').read_bytes(),subject.TRANSFORM.read_bytes())
    self.assertEqual((out/'map/build.rs').read_bytes(),original.replace(b'(key, convert(value))',b'(K::unpack([0;6]), convert(value))') if suite=='key-body-negative' else original)
    self.assertEqual(files,{n:subject.kani.sha(out/n) for n in files})
 def test_selected_actual_ownership_bodies_are_unchanged(self):
  staged,fragments=subject.ownership_source();original=subject.OWNERSHIP.read_text()
  for marker in ('pub(super) fn transfer<','pub unsafe fn __transfer<',"impl<T: HylixValue> Drop for Owned<'_, T> {",'pub(super) fn produce<','fn pending<'):
   self.assertIn(subject.complete_item(original,marker),staged)
   self.assertTrue(marker in fragments or "Owned::"+marker in fragments or "Owners::"+marker in fragments)
 def test_resealed_body_and_same_byte_symlink_refused(self):
  for symlink in (False,True):
   with tempfile.TemporaryDirectory() as d:
    out=Path(d);subject.stage(out,'values');p=out/'map/build.rs'
    if symlink:
     other=out/'other.rs';p.rename(other);p.symlink_to(other)
    else:p.write_bytes(p.read_bytes().replace(b'(key, convert(value))',b'(K::unpack([0;6]), convert(value))'))
    with self.assertRaisesRegex(RuntimeError,'exact source changed'):subject.verify_stage(out,'values')
 def test_all_obligations_and_reachability_required(self):
  for suite in subject.SUITES:
   report,manifest=self.report(suite);code=int(suite in subject.NEGATIVES);subject.validate_report(report,suite,code,manifest)
   for i,row in enumerate(report['verification_results']['results']):
    for j,c in enumerate(row['checks']):
     removed=copy.deepcopy(report);removed['verification_results']['results'][i]['checks'].pop(j)
     with self.assertRaises(RuntimeError):subject.validate_report(removed,suite,code,manifest)
     unreachable=copy.deepcopy(report);unreachable['verification_results']['results'][i]['checks'][j]['status']='Unsatisfiable' if c['category']=='cover' else 'Unreachable'
     with self.assertRaises(RuntimeError):subject.validate_report(unreachable,suite,code,manifest)
 def test_negatives_require_exact_location_and_single_failure(self):
  for suite in subject.NEGATIVES:
   report,manifest=self.report(suite);checks=report['verification_results']['results'][0]['checks'];failure=next(c for c in checks if c['status']=='Failure');failure['location']['line']='999'
   with self.assertRaises(RuntimeError):subject.validate_report(report,suite,1,manifest)
   report,manifest=self.report(suite);report['verification_results']['results'][0]['checks'].append({'status':'Failure','category':'assertion','description':'unrelated'})
   with self.assertRaises(RuntimeError):subject.validate_report(report,suite,1,manifest)
 def test_dirty_checkout_refused_before_tools(self):
  with patch.object(subject.run_receipt,'checkout',side_effect=RuntimeError('dirty')),patch.object(subject.kani.kani_install,'capture') as tool:
   with self.assertRaises(RuntimeError):subject.run('values')
   tool.assert_not_called()
  with patch.object(subject.run_receipt,'checkout',side_effect=RuntimeError('dirty')),patch.object(subject.native_witness,'compiler_identity') as compiler:
   with self.assertRaises(RuntimeError):subject.native()
   compiler.assert_not_called()
 def test_native_inventory_and_input_closure(self):
  self.assertEqual(len(subject.NATIVE_TESTS),6)
  paths=subject.inputs()
  for p in (Path(subject.__file__),subject.MANIFEST,subject.BUILD,subject.TRANSFORM,subject.OWNERSHIP,subject.PROOFS/'native/client.rs',subject.BASE/'tests/hylix_named.rs',subject.ROOT/'cdk-rsx/ver1/tools/env.sh'):
   self.assertIn(p,paths)
 def test_model_limits_and_no_vacuous_seed(self):
  support=(subject.PROOFS/'support.rs').read_text();proof=(subject.PROOFS/'kani/values.rs').read_text()
  self.assertNotIn('kani::assume',support);self.assertIn('native-only general map',support)
  self.assertIn('root.children.push(l);root.children.push(r)',support);self.assertIn('kani::cover!',proof)
  self.assertIn('source.next().is_none() && source.remaining == 0',subject.BUILD.read_text())
 def test_audit_rejects_changed_seal_missing_or_added_artifacts(self):
  import json
  for mutation in ('seal','missing','added','changed'):
   with self.subTest(mutation=mutation),tempfile.TemporaryDirectory() as d:
    out=Path(d);(out/'process.json').write_text('{"returncode":0}');subject.seal(out,{'suite':'values'})
    seal_hash=subject.kani.sha(out/'result-seal.json')
    if mutation=='seal':(out/'result-seal.json').write_text('{}')
    if mutation=='missing':(out/'process.json').unlink()
    if mutation=='added':(out/'extra').write_text('unlisted')
    if mutation=='changed':(out/'process.json').write_text('{"returncode":1}')
    with self.assertRaises(RuntimeError):subject.audit(out,seal_hash)
 def test_audit_formal_consumer_rechecks_child_exit_independently(self):
  # Synthetic validator input only; never generated verifier evidence.
  import json
  report,manifest=self.report('values')
  identities={'factory':'f'*40,'sdk':'d'*40,'factory_status':'','sdk_status':''}
  with tempfile.TemporaryDirectory() as d,patch.object(subject.run_receipt,'checkout',return_value=identities),patch.object(subject,'snapshot',return_value={'synthetic':'only'}),patch.object(subject.kani.kani_install,'verify'):
   out=Path(d);files,_=subject.stage(out,'values');argv=subject.command(out,'values')
   inventory=subject.kani.kani_obligations.required('migration-values-values',subject.SUITES['values'][1],manifest=manifest)
   subject.run_receipt.write(subject.ROOT,out,{'sources':{'synthetic':'only'},'staged':files,'toolIdentity':{},'sourceFragments':subject.ownership_source()[1],'command':argv,'inventory':{h:[o.check() for o in rows] for h,rows in inventory.items()}})
   (out/'run.log').write_text('Synthetic admission fixture, not evidence.\n');(out/'result.json').write_text(json.dumps(report));(out/'process.json').write_text(json.dumps({'command':argv,'returncode':0}))
   metadata={'suite':'values','child_exit':0,'summary':subject.validate_report(report,'values',0,manifest),'status':subject.kani.result_status('migration-values-values')}
   subject.seal(out,metadata);subject.audit(out,subject.kani.sha(out/'result-seal.json'))
   (out/'process.json').write_text(json.dumps({'command':argv,'returncode':1}));subject.seal(out,metadata)
   with self.assertRaisesRegex(RuntimeError,'actual child exit/command'):subject.audit(out,subject.kani.sha(out/'result-seal.json'))
 def test_solver_command_is_exact_and_checks_are_not_weakened(self):
  args=subject.command(Path('/tmp/model'),'values')
  self.assertIn('90s',args);self.assertIn('--exact',args)
  self.assertEqual(args.count('--harness'),2)
  self.assertFalse(any('no-pointer' in a or 'no-unwind' in a or 'no-overflow' in a for a in args))
if __name__=='__main__':unittest.main()
