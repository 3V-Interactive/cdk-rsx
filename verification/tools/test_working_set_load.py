"""Source/admission checks, separate from executed runtime proof claims."""
from pathlib import Path
import tempfile, unittest
from unittest.mock import patch
import working_set_load as w

class LoadAdmission(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory(dir=w.kani.TEMP);self.addCleanup(self.temp.cleanup)
        self.output=Path(self.temp.name)
    def test_actual_phases_and_complete_finish_are_preserved(self):
        projected,items=w.selected();text=w.sources('failure')['working_set.rs'].decode()
        for n in ('evict_phase','refill_phase','finish','abort','discard'):self.assertEqual(text.count(items[n]),1)
        self.assertNotIn('fn load(&self, offset:',text)
        self.assertIn('fn refill_selected(&self,offset:u64,state:&mut State',text)
        self.assertIn('ResidentMap',projected)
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
        self.assertEqual(counts,{'failure':12,'retry':15,'negative':2})
    def test_source_known_bounds_retain_unwinding_checks(self):
        argv=w.command(self.output,'failure')
        self.assertEqual(argv[argv.index('--harness-timeout')+1],'90s')
        self.assertEqual(argv[-3:],['--cbmc-args','--unwindset','memcmp.0:9'])
        self.assertNotIn('--no-unwinding-checks',argv)
    def test_unknown_stage_is_not_silently_accepted(self):
        with self.assertRaisesRegex(RuntimeError,'unknown suite'):w.sources('invented')

if __name__=='__main__':unittest.main()
