"""Canonical source and inventory checks; not runtime proof results."""
from pathlib import Path
import tempfile,unittest
from unittest.mock import patch
import hylix_coalescing as h

class CoalescingAdmission(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory(dir=h.kani.TEMP);self.addCleanup(self.temp.cleanup);self.output=Path(self.temp.name)
    def test_complete_actual_kernels_are_bound(self):
        parts=h.selected();text=h.sources('rebin')['main.rs'].decode()
        for marker in h.METHODS:self.assertEqual(text.count(parts[marker]),1)
        self.assertIn('allocator.free_mask &= !(1 << bin);',text)
        self.assertIn('self.retire_descriptor(old_at, after);',text)
    def test_wrong_tail_repair_refused_independently_of_receipt(self):
        h.stage(self.output,'tail');p=self.output/'main.rs';text=p.read_text();anchor='allocator.tail = slab.before;'
        self.assertEqual(text.count(anchor),1);p.write_text(text.replace(anchor,'allocator.tail = at;'))
        with self.assertRaisesRegex(RuntimeError,'canonical source differs'):h.verify_stage(self.output,'tail')
    def test_all_authored_support_pins_required(self):
        copied=self.output/'verification/proofs/hylix-coalescing';copied.mkdir(parents=True)
        for p in h.PROOFS.glob('*.rs'):(copied/p.name).write_bytes(p.read_bytes())
        with patch.object(h,'ROOT',self.output),patch.object(h,'PROOFS',copied):h.manifest()
        p=copied/'support.rs';p.write_text(p.read_text()+'\n// changed\n')
        with patch.object(h,'ROOT',self.output),patch.object(h,'PROOFS',copied),self.assertRaisesRegex(RuntimeError,'pin inventory differs'):h.manifest()
    def test_source_inventory_precedes_execution(self):
        data=h.manifest();counts={}
        for suite,(_,hs) in h.SUITES.items():counts[suite]=sum(map(len,h.kani.kani_obligations.required('hylix-coalescing-'+suite,hs,manifest=data).values()))
        self.assertEqual(counts,{'rebin':30,'tail':26,'negative':3})
    def test_tail_fixture_has_no_impossible_preexisting_free_tail(self):
        text=(h.PROOFS/'support.rs').read_text()
        self.assertIn('after:if tail {0}else{4224}',text)
        self.assertIn('end:if tail {8192}else{9216}',text)
        self.assertIn('frees[11]=4480',text)
    def test_normal_caps_and_no_safety_suppression(self):
        command=h.command(self.output,'tail')
        self.assertEqual(command[command.index('--harness-timeout')+1],'90s')
        self.assertNotIn('--no-unwinding-checks',command)
    def test_unknown_stage_refused(self):
        with self.assertRaisesRegex(RuntimeError,'unknown suite'):h.sources('invented')

if __name__=='__main__':unittest.main()
