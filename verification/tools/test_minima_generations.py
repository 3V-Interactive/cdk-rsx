from contextlib import ExitStack
from pathlib import Path
import tempfile,tomllib,unittest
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
 def test_resealed_mutation_cannot_replace_original_source(self):
  with tempfile.TemporaryDirectory() as name:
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
 def test_default_native_protocol_source_inventory_is_unchanged(self):
  self.assertEqual(stable_authority.native_inputs(),stable_authority.inputs(native=True))
  self.assertEqual(stable_authority.native_sources(),stable_authority.native_sources(stable_authority.NATIVE))
 def test_custom_native_fixture_is_selected_and_bound(self):
  with tempfile.TemporaryDirectory() as name:
   fixture=Path(name)
   for path in stable_authority.NATIVE.iterdir():
    if path.is_file():(fixture/path.name).write_bytes(path.read_bytes())
   (fixture/'main.rs').write_text('// custom fixture\n')
   files=stable_authority.native_sources(fixture);self.assertEqual(files['main.rs'],b'// custom fixture\n')
   paths=stable_authority.native_inputs(fixture,[Path(subject.__file__)])
   self.assertIn(fixture/'main.rs',paths);self.assertIn(Path(subject.__file__),paths)
   self.assertNotIn(stable_authority.NATIVE/'main.rs',paths)
   before={path:subject.kani.sha(path) for path in paths}
   (fixture/'main.rs').write_text('// changed fixture\n')
   self.assertNotEqual(before,{path:subject.kani.sha(path) for path in paths})

if __name__=='__main__':unittest.main()
