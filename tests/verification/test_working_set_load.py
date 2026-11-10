"""Source/admission checks, separate from executed runtime proof claims."""
from pathlib import Path
import tempfile, unittest
from unittest.mock import patch
import working_set_load as w

class LoadAdmission(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory(dir=w.kani.TEMP);self.addCleanup(self.temp.cleanup)
        self.output=Path(self.temp.name)
    def test_actual_fifo_and_load_kernel_phases_are_preserved(self):
        projected,items=w.selected();text=w.sources('failure')['working_set.rs'].decode()
        for n in ('selection_phase','evict_phase','refill_phase','finish','abort','discard','view_method'):self.assertEqual(text.count(items[n]),1)
        self.assertNotIn('fn load(&self, offset:',text)
        for fragment in ('for _ in 0..state.fifo.len()', 'Rc::strong_count(state.segments.get(&candidate).unwrap()) == 1',
                         'state.fifo.push_back(candidate);'):
            self.assertIn(fragment,items['selection_phase'])
        self.assertIn('let segment = state.segments.remove(&victim)',items['evict_phase'])
        self.assertIn('self.memory.borrow().read(offset, refill.bytes_mut())?;',items['refill_phase'])
        self.assertIn('ResidentMap',projected)
    def test_selected_return_flows_into_eviction_without_a_supplied_fifo_result(self):
        items=w.selected()[1]
        self.assertLess(items['load'].index(items['selection_phase']),items['load'].index(items['evict_phase']))
        self.assertLess(items['load'].index(items['evict_phase']),items['load'].index(items['refill_phase']))
        positive=(w.PROOFS/'positive.rs').read_text()
        self.assertIn('let victim_key=select_victim(&mut state).unwrap();',positive)
        self.assertIn('cache.evict_selected(&mut state,victim_key)',positive)
        self.assertIn('state.segments.len()<cache.config.max_segments',positive)
        self.assertNotIn('state.fifo.pop_front()',positive)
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
        self.assertEqual(counts,{'select':9,'refuse':9,'failure':12,'retry':15,'all-pinned':13,'all-pinned-retry':13,
                                 'negative':2,'pin-negative':3,'admission-negative':3})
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
            self.assertNotIn('state.fifo.pop_front()',path.read_text())
        support=(w.PROOFS/'support.rs').read_text()
        self.assertIn('views:Cell::new(0)',support)
        self.assertEqual(len(w.NEGATIVES),3)

if __name__=='__main__':unittest.main()
