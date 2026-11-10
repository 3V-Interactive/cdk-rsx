"""Source/obligation admission controls, separate from resource proofs."""
import unittest,tempfile
from pathlib import Path
from unittest.mock import patch
import ashroot_rebuild_owner as h
class RebuildOwnerAdmission(unittest.TestCase):
 def setUp(self):
  tmp=tempfile.TemporaryDirectory(dir=h.kani.TEMP);self.addCleanup(tmp.cleanup);self.out=Path(tmp.name)
 def test_complete_actual_bodies_and_binding_ledger(self):
  source,fragments,ledger=h.checked();self.assertTrue(ledger);self.assertEqual(len(fragments),132)
  self.assertIn('Row::retire_rows(source.rows, context)?;',source)
  self.assertIn('let visited = Row::visit_rows(',source)
  self.assertIn('Indexes::visit_references(row,',source)
  self.assertIn('input.__transfer(|row, _|',source)
 def test_shared_gate_and_reused_physical_carriers_are_inputs(self):
  paths=h.inputs();self.assertTrue(set(h.proof_admission.INPUTS)<=set(paths));self.assertIn(h.stable.PROOFS/'kani/resources.rs',paths);self.assertIn(h.stable.PROOFS/'kani/map_law.rs',paths)
 def test_mutated_actual_source_retirement_cannot_be_resealed(self):
  h.stage(self.out,'join');p=self.out/'main.rs';p.write_bytes(p.read_bytes().replace(b'cdk_rsx_collections::hylix::retire(old);',b'drop(old);'))
  with self.assertRaisesRegex(RuntimeError,'canonical actual source differs'):h.verify_stage(self.out,'join')
 def test_namespace_projection_roundtrips_and_refuses_ambiguity(self):
  self.assertEqual(h.app_names('Result<T,Error>'),'AppResult<T,AppError>')
  with self.assertRaisesRegex(RuntimeError,'already present'):h.app_names('AppResult<T>')
 def test_source_inventory_and_no_disabled_checks(self):
  h.register()
  for suite,name in h.SUITES.items():
   rows=h.kani.kani_obligations.required('ashroot-rebuild-owner-'+suite,{'proofs::'+name},manifest=h.pin());self.assertTrue(rows)
  cmd=h.command(self.out,'join');self.assertEqual(cmd[cmd.index('--output-format')+1],'terse');self.assertEqual(cmd[cmd.index('--harness-timeout')+1],'90s');self.assertFalse(any(x.startswith('--no-') for x in cmd))
  self.assertIn('#[kani::unwind(4)]',(h.PROOFS/'cases.rs').read_text())
 def test_unknown_stage_and_noninteger_exit_reject(self):
  with self.assertRaisesRegex(RuntimeError,'unknown suite'):h.sources('unknown')
  for code in [True,False,2,-15]:
   with self.subTest(code=code),self.assertRaisesRegex(RuntimeError,'real canonical integer'):h.validate(self.out,'join',code)
 def test_each_proof_has_the_complete_declared_semantic_population(self):
  h.register()
  counts={suite:[len(rows) for rows in h.kani.kani_obligations.required('ashroot-rebuild-owner-'+suite,{'proofs::'+name},manifest=h.pin()).values()] for suite,name in h.SUITES.items()}
  self.assertEqual(counts,{'join':[15],'negative':[14]})
 def test_stable_source_pins_cannot_silently_change(self):
  old=h.kani.sha
  with patch.object(h.kani,'sha',side_effect=lambda p:'0'*64 if p==h.stable.STABLE else old(p)):
   with self.assertRaisesRegex(RuntimeError,'product source changed'):h.checked()
if __name__=='__main__':unittest.main()
