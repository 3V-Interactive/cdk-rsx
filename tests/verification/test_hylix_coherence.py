from contextlib import ExitStack
from pathlib import Path
from unittest.mock import patch
import copy,tempfile,tomllib,unittest
import hylix_coherence as subject

class HylixCoherenceAdmission(unittest.TestCase):
 def setUp(self):
  self.enterContext(patch.dict(subject.kani.EXPECTED_HARNESSES));self.enterContext(patch.dict(subject.kani.NEGATIVE_CONTROLS));subject.register()
 def report(self,suite):
  manifest=tomllib.loads(subject.MANIFEST.read_text());rows=subject.kani.kani_obligations.required('hylix-coherence-'+suite,subject.SUITES[suite][1],manifest=manifest)
  results=[];negative=suite in subject.NEGATIVES
  for harness,items in rows.items():
   checks=[item.check() for item in items]
   if negative:next(c for c in checks if subject.NEGATIVES[suite][1] in c['description'])['status']='Failure'
   results.append({'harness_id':harness,'status':'Failure' if negative else 'Success','checks':checks})
  count=len(results)
  return {'tools':{'kani':subject.kani.PIN['version'],'rustc':subject.kani.PIN['rustc_version'],'cbmc':subject.kani.PIN['cbmc_version']+' pinned'},'metadata':{'target':subject.kani.PIN['target']},'verification_results':{'summary':{'status':'completed','executed':count,'total_harnesses':count,'successful':0 if negative else count,'failed':count if negative else 0},'results':results}},manifest
 def test_complete_actual_sources_and_selected_fixture_are_bound(self):
  for suite in (*subject.SUITES,'native'):
   with self.subTest(suite=suite),tempfile.TemporaryDirectory() as name:
    out=Path(name);files,_=subject.stage(out,suite);subject.verify_stage(out,suite)
    self.assertTrue((out/'working_set.rs').read_bytes().startswith(subject.publication.WORKING.read_bytes()))
    self.assertEqual((out/'context.rs').read_bytes(),subject.publication.CONTEXT.read_bytes())
    self.assertIn(str(subject.PROOFS/'support.rs'),(out/'working_set.rs').read_text())
    self.assertEqual(files,{name:subject.kani.sha(out/name) for name in files})
 def test_resealed_actual_body_mutation_is_refused(self):
  with tempfile.TemporaryDirectory() as name:
   out=Path(name);subject.stage(out,'remove');p=out/'working_set.rs';p.write_text(p.read_text().replace('.set(position);','.set(position + 1);'))
   with self.assertRaisesRegex(RuntimeError,'exact source changed'):subject.verify_stage(out,'remove')
 def test_resealed_selected_adapter_mutation_keeps_original_prefix_and_is_refused(self):
  with tempfile.TemporaryDirectory() as name:
   out=Path(name);files,_=subject.stage(out,'remove');p=out/'working_set.rs';source=p.read_text()
   original=subject.publication.WORKING.read_text();tail=source[len(original):]
   method=subject.publication.complete_item(tail,'fn selected_remove_dirty')
   changed=method.replace('.set(position);','.set(position + 1);')
   self.assertNotEqual(method,changed)
   p.write_text(original+tail.replace(method,changed))
   self.assertEqual(p.read_bytes()[:len(original.encode())],original.encode())
   files['working_set.rs']=subject.kani.sha(p)
   subject.run_receipt.verify_staged(out,files)
   with self.assertRaisesRegex(RuntimeError,'exact source changed'):subject.verify_stage(out,'remove')
 def test_same_byte_staged_symlink_is_refused(self):
  with tempfile.TemporaryDirectory() as name:
   out=Path(name);subject.stage(out,'mark');p=out/'working_set.rs';real=out/'real.rs';p.rename(real);p.symlink_to(real)
   with self.assertRaises(RuntimeError):subject.verify_stage(out,'mark')
 def test_complete_independent_inventory_is_mandatory(self):
  for suite in subject.SUITES:
   report,manifest=self.report(suite);subject.validate_report(report,suite,int(suite in subject.NEGATIVES),manifest)
   for i,result in enumerate(report['verification_results']['results']):
    for j in range(len(result['checks'])):
     changed=copy.deepcopy(report);changed['verification_results']['results'][i]['checks'].pop(j)
     with self.subTest(suite=suite,check=j),self.assertRaises(RuntimeError):subject.validate_report(changed,suite,int(suite in subject.NEGATIVES),manifest)
 def test_required_assertion_and_cover_must_be_reached(self):
  for suite in ('mark','remove','finish-research'):
   report,manifest=self.report(suite)
   for i,c in enumerate(report['verification_results']['results'][0]['checks']):
    changed=copy.deepcopy(report);changed['verification_results']['results'][0]['checks'][i]['status']='Unsatisfiable' if c['category']=='cover' else 'Unreachable'
    with self.subTest(suite=suite,check=i),self.assertRaises(RuntimeError):subject.validate_report(changed,suite,0,manifest)
 def test_exact_negative_location_and_only_designated_failure(self):
  for suite in subject.NEGATIVES:
   report,manifest=self.report(suite);subject.validate_report(report,suite,1,manifest)
   changed=copy.deepcopy(report);checks=changed['verification_results']['results'][0]['checks'];target=next(c for c in checks if c['status']=='Failure');target['status']='Success';other=copy.deepcopy(target);other['status']='Failure';other['location']['line']='1';checks.append(other)
   with self.assertRaisesRegex(RuntimeError,'designated source assertion'):subject.validate_report(changed,suite,1,manifest)
   changed=copy.deepcopy(report);changed['verification_results']['results'][0]['checks'].append({'status':'Failure','category':'assertion','description':'unrelated fault'})
   with self.assertRaises(RuntimeError):subject.validate_report(changed,suite,1,manifest)
 def test_detached_phase_and_pin_are_explicit_and_no_pool_seed_is_used(self):
  source=(subject.PROOFS/'kani/remove.rs').read_text();support=(subject.PROOFS/'support.rs').read_text()
  self.assertIn('!coherent_core(&index,None,Some(&right),None) && coherent_core(&index,None,Some(&right),Some((0,&victim)))',source)
  native=(subject.PROOFS/'native/client.rs').read_text()
  self.assertLess(native.index('state.segments.remove(&0)'),native.index('state.remove_dirty(0,&victim)'))
  self.assertLess(source.index('let victim=left'),source.index('selected_remove_dirty(&mut index,0,&victim'))
  self.assertIn('let bytes=pin.bytes()',source);self.assertIn('Buffer::Scoped(words.to_vec())',support)
  self.assertNotIn('Pool::new',support);self.assertNotIn('kani::assume',support)
 def test_only_declared_resident_lookup_seams_are_replaced(self):
  files,_=subject.staged('remove');source=files['working_set.rs'].decode()
  actual=subject.publication.complete_item(subject.publication.WORKING.read_text(),'impl State {')
  selected=subject.publication.complete_item(source,'fn selected_mark_dirty')
  original=subject.publication.complete_item(actual,'fn mark_dirty(')
  binding='        let segment = Rc::get_mut(\n            self.segments\n                .get_mut(&offset)\n                .expect("resident writable segment"),\n        )\n        .expect("exclusive writable segment");'
  expected=original[original.index('{')+1:original.rfind('}')].replace(binding,'        let segment = Rc::get_mut(resident).expect("exclusive writable segment");').replace('self.','index.')
  self.assertEqual(selected[selected.index('{')+1:selected.rfind('}')],expected)
  removed=subject.publication.complete_item(source,'fn selected_remove_dirty')
  original=subject.publication.complete_item(actual,'fn remove_dirty(')
  binding='self.segments\n                .get(&self.dirty[position])\n                .expect("moved dirty segment")'
  expected=original[original.index('{')+1:original.rfind('}')].replace(binding,'moved(index.dirty[position])').replace('self.','index.')
  self.assertEqual(removed[removed.index('{')+1:removed.rfind('}')],expected)
 def test_dirty_checkout_refused_before_tools_or_compile(self):
  with patch.object(subject.run_receipt,'checkout',side_effect=RuntimeError('dirty checkout')),patch.object(subject.kani.kani_install,'capture') as capture:
   with self.assertRaisesRegex(RuntimeError,'dirty checkout'):subject.run('mark')
   capture.assert_not_called()
  with patch.object(subject.run_receipt,'checkout',side_effect=RuntimeError('dirty checkout')),patch.object(subject.native_witness,'compiler_identity') as compiler:
   with self.assertRaisesRegex(RuntimeError,'dirty checkout'):subject.native()
   compiler.assert_not_called()
 def test_input_closure_and_global_manifest_are_preserved(self):
  before=subject.kani.kani_obligations.MANIFEST;subject.register();self.assertEqual(before,subject.kani.kani_obligations.MANIFEST)
  paths=subject.inputs()
  for p in (Path(subject.__file__),subject.MANIFEST,subject.publication.WORKING,subject.PROOFS/'support.rs',subject.PROOFS/'native/client.rs'):self.assertIn(p,paths)

if __name__=='__main__':unittest.main()
