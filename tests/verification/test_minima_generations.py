from contextlib import ExitStack
from pathlib import Path
import copy,tempfile,tomllib,unittest
from unittest.mock import patch
import minima_generations as subject
import stable_authority

class GenerationSourceAdmission(unittest.TestCase):
 def test_complete_methods_and_selected_reservation_stop_before_clear(self):
  source=subject.minima_owner.PRODUCT.read_text();context,fragments=subject.context()
  self.assertIn(subject.complete_item(source,'impl Drop for Block'),context)
  self.assertIn(subject.complete_item(source,'impl Drop for Collection {'),context)
  self.assertIn('authority.free = authority.slots[(physical - 1) as usize].next_free;',context)
  self.assertNotIn('fn claim_pages(',context)
  self.assertNotIn('Self::clear(',context)
  self.assertIn('selected_claim_prefix',context)
  self.assertIn('fn selected_owner(authority: &mut Authority, domain:u64)',context)
  self.assertIn('fn selected_release(authority: &mut Authority, page:Page)',context)
 def test_only_named_borrow_and_domain_seams_are_erased(self):
  source=subject.complete_item(subject.minima_owner.PRODUCT.read_text(),'impl Root {')
  context,_=subject.context()
  for name,mutable in (('owner',True),('validate',False),('release',True),('retire_owner',True)):
   actual=subject.complete_item(source,'fn '+name+'(')
   body=actual[actual.index('{')+1:actual.rfind('}')]
   binding='        let '+('mut ' if mutable else '')+'authority = self.inner.authority.borrow'+('_mut' if mutable else '')+'();\n'
   expected=body.replace(binding,'').replace('self.inner.domain','domain')
   selected=subject.complete_item(context,'fn selected_'+name+'(')
   self.assertEqual(selected[selected.index('{')+1:selected.rfind('}')],expected)
 def test_resealed_mutation_cannot_replace_original_source(self):
  with tempfile.TemporaryDirectory(dir=subject.kani.TEMP) as name:
   output=Path(name);subject.stage(output,'slots');subject.verify_stage(output,'slots')
   path=output/'main.rs';path.write_text(path.read_text().replace('.checked_add(1)','.checked_add(2)',1))
   with self.assertRaisesRegex(RuntimeError,'exact selected source changed'):subject.verify_stage(output,'slots')
 def test_staged_same_byte_symlink_is_refused(self):
  with tempfile.TemporaryDirectory() as name:
   output=Path(name);subject.stage(output,'owners');path=output/'main.rs';real=output/'same.rs';path.rename(real);path.symlink_to(real)
   with self.assertRaises(RuntimeError):subject.verify_stage(output,'owners')
 def test_every_suite_requires_its_assertions_and_covers(self):
  with ExitStack() as stack:
   stack.enter_context(patch.dict(subject.kani.EXPECTED_HARNESSES));stack.enter_context(patch.dict(subject.kani.NEGATIVE_CONTROLS));subject.register()
   manifest=tomllib.loads(subject.MANIFEST.read_text())
   for name,(_,harnesses) in subject.SUITES.items():
    required=subject.kani.kani_obligations.required('minima-generations-'+name,harnesses,manifest=manifest)
    for harness,items in required.items():
     checks=[item.check() for item in items];subject.kani.kani_obligations.validate(checks,items,harness)
     with self.subTest(suite=name),self.assertRaises(RuntimeError):subject.kani.kani_obligations.validate(checks[1:],items,harness)
 def test_negative_failure_is_bound_to_exact_authored_assertion(self):
  with ExitStack() as stack:
   stack.enter_context(patch.dict(subject.kani.EXPECTED_HARNESSES));stack.enter_context(patch.dict(subject.kani.NEGATIVE_CONTROLS));subject.register()
   manifest=tomllib.loads(subject.MANIFEST.read_text())
   for suite,(_,marker) in subject.NEGATIVES.items():
    rows=subject.kani.kani_obligations.required('minima-generations-'+suite,subject.SUITES[suite][1],manifest=manifest)
    results=[]
    for harness,items in rows.items():
     checks=[item.check() for item in items]
     target=next(check for check in checks if marker in check['description']);target['status']='Failure'
     results.append({'harness_id':harness,'status':'Failure','checks':checks})
    report={'tools':{'kani':subject.kani.PIN['version'],'rustc':subject.kani.PIN['rustc_version'],'cbmc':subject.kani.PIN['cbmc_version']+' pinned'},'metadata':{'target':subject.kani.PIN['target']},'verification_results':{'summary':{'status':'completed','executed':1,'total_harnesses':1,'successful':0,'failed':1},'results':results}}
    subject.validate_report(report,suite,1,manifest)
    changed=copy.deepcopy(report);checks=changed['verification_results']['results'][0]['checks']
    target=next(check for check in checks if marker in check['description']);target['status']='Success'
    false=copy.deepcopy(target);false['status']='Failure';false['location']['line']='1';checks.append(false)
    with self.subTest(suite=suite),self.assertRaisesRegex(RuntimeError,'designated source assertion'):
     subject.validate_report(changed,suite,1,manifest)
 def test_default_native_protocol_source_inventory_is_unchanged(self):
  self.assertEqual(stable_authority.native_inputs(),stable_authority.inputs(native=True))
  self.assertEqual(stable_authority.native_sources(),stable_authority.native_sources(stable_authority.NATIVE))
 def test_custom_native_fixture_is_selected_and_bound(self):
  with tempfile.TemporaryDirectory(dir=subject.kani.TEMP) as name:
   fixture=Path(name)
   for path in stable_authority.NATIVE.iterdir():
    if path.is_file():(fixture/path.name).write_bytes(path.read_bytes())
   (fixture/'main.rs').write_text('// custom fixture\n')
   files=stable_authority.native_sources(fixture);self.assertEqual(files['main.rs'],b'// custom fixture\n')
   paths=stable_authority.native_inputs(fixture,[Path(subject.__file__)])
   self.assertIn(fixture/'main.rs',paths);self.assertIn(Path(subject.__file__),paths)
   self.assertNotIn(stable_authority.NATIVE/'main.rs',paths)
   before=stable_authority.snapshot(paths)
   stable_authority.verify_native_inputs(paths,before)
   (fixture/'main.rs').write_text('// changed fixture\n')
   with self.assertRaisesRegex(RuntimeError,'Native authority source changed'):
    stable_authority.verify_native_inputs(paths,before)

if __name__=='__main__':unittest.main()
