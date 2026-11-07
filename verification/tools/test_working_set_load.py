"""Source/admission checks, separate from executed runtime proof claims."""
from pathlib import Path
import tempfile, unittest
from unittest.mock import patch
import working_set_load as w

class LoadAdmission(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory(dir=w.kani.TEMP);self.addCleanup(self.temp.cleanup)
        self.output=Path(self.temp.name)
    def test_complete_actual_fifo_load_and_finish_are_preserved(self):
        projected,items=w.selected();text=w.sources('failure')['working_set.rs'].decode()
        for n in ('finish','abort','discard','view_method'):self.assertEqual(text.count(items[n]),1)
        self.assertEqual(text.count(w.load_projection(items['load'])),1)
        self.assertNotIn('fn load(&self, offset:',text)
        self.assertNotIn('fn refill_selected(',text);self.assertNotIn('fn evict_selected(',text)
        for fragment in ('for _ in 0..state.fifo.len()', 'Rc::strong_count(state.segments.get(&candidate).unwrap()) == 1',
                         'state.fifo.push_back(candidate);','cacheable = false;',
                         'let segment = state.segments.remove(&victim)', 'self.memory.borrow().read(offset, refill.bytes_mut())?;'):
            self.assertIn(fragment,w.load_projection(items['load']))
        self.assertIn('ResidentMap',projected)
    def test_exclusive_state_seam_has_an_exact_inverse_and_rejects_ambiguous_loans(self):
        original=w.selected()[1]['load'];body=w.load_projection(original)
        restored=body.replace('fn load_into(&self, state: &mut State, offset: u64)','fn load(&self, offset: u64)')
        restored=restored.replace('        if let Some(segment)','        let mut state = self.state.borrow_mut();\n        if let Some(segment)',1)
        self.assertEqual(restored,original)
        loan='        let mut state = self.state.borrow_mut();\n'
        for changed in (original.replace(loan,''),original.replace(loan,loan+loan),original.replace('offset: u64','offset: usize',1)):
            with self.subTest(changed=changed),self.assertRaisesRegex(RuntimeError,'exclusive State seam changed'):
                w.load_projection(changed)
    def test_body_guard_rejects_ignored_actual_read_error(self):
        w.stage(self.output,'failure');p=self.output/'working_set.rs';anchor='self.memory.borrow().read(offset, refill.bytes_mut())?;'
        s=p.read_text();self.assertEqual(s.count(anchor),1);p.write_text(s.replace(anchor,'let _ = self.memory.borrow().read(offset, refill.bytes_mut());'))
        with self.assertRaisesRegex(RuntimeError,'canonical source differs'):w.verify_stage(self.output,'failure')
    def test_all_support_and_caller_pins_are_enforced(self):
        copied=self.output/'verification/proofs/working-set-load';copied.mkdir(parents=True)
        for p in w.PROOFS.glob('*.rs'):(copied/p.name).write_bytes(p.read_bytes())
        with patch.object(w,'PROOFS',copied),patch.object(w,'ROOT',self.output):w.manifest()
        p=copied/'support.rs';p.write_text(p.read_text()+'\n// changed\n')
        with patch.object(w,'PROOFS',copied),patch.object(w,'ROOT',self.output),self.assertRaisesRegex(RuntimeError,'pins differ'):w.manifest()
    def test_inventory_precedes_execution(self):
        data=w.manifest();counts={}
        for s,(_,hs) in w.SUITES.items():
            rows=w.kani.kani_obligations.required('working-set-load-'+s,hs,manifest=data)
            counts[s]=sum(map(len,rows.values()))
        self.assertEqual(counts,{'failure':13,'retry':14,'all-pinned':12,'all-pinned-retry':11,
                                 'negative':2,'pin-negative':3,'admission-negative':2})
    def test_source_known_bounds_retain_unwinding_checks(self):
        argv=w.command(self.output,'failure')
        self.assertEqual(argv[argv.index('--harness-timeout')+1],'90s')
        self.assertEqual(argv[-3:],['--cbmc-args','--unwindset','memcmp.0:9'])
        self.assertNotIn('--no-unwinding-checks',argv)
    def test_unknown_stage_is_not_silently_accepted(self):
        with self.assertRaisesRegex(RuntimeError,'unknown suite'):w.sources('invented')
    def test_each_pin_rotation_and_refill_control_changes_only_its_declared_source(self):
        for label,(anchor,replacement) in w.CONTROLS.items():
            with self.subTest(label=label):
                original=w.sources('failure')['working_set.rs']
                changed=w.mutated_source(label)
                self.assertEqual(changed.replace(replacement.encode(),anchor.encode()),original)
                w.stage(self.output,'failure');(self.output/'working_set.rs').write_bytes(changed)
                with self.assertRaisesRegex(RuntimeError,'canonical source differs'):w.verify_stage(self.output,'failure')
    def test_full_native_and_formal_input_closures_are_captured(self):
        self.assertLessEqual(set(w.prior.inputs()),set(w.inputs()))
        self.assertIn(w.prior.PROOFS/'native.rs',w.inputs())
        self.assertLessEqual(set(w.run_receipt.INPUTS),set(w.inputs()))
        w.prior.manifest()
        fixture=(w.prior.PROOFS/'native.rs').read_text()
        self.assertIn('all_pinned_bypass_then_rotated_victim_retry_finish();',fixture)
        self.assertIn('segment_bytes: 512, max_segments: 2',fixture)
    def test_no_assumed_victim_or_unsupported_new_premise_is_added(self):
        for path in w.PROOFS.glob('*.rs'):
            self.assertNotIn('kani::assume',path.read_text())
            self.assertNotIn('evict_selected(',path.read_text())
            self.assertNotIn('refill_selected(',path.read_text())
        support=(w.PROOFS/'support.rs').read_text()
        self.assertIn('views:Cell::new(0)',support)
        self.assertEqual(len(w.NEGATIVES),3)

if __name__=='__main__':unittest.main()
