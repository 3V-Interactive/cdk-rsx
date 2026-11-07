"""Admission controls for the actual final-slab/page resource join; no solvers."""
from pathlib import Path
import copy
import shutil
import tempfile
import unittest
from unittest.mock import patch

import final_slab_return as lane


class FinalSlabAdmission(unittest.TestCase):
    def test_composition_keeps_the_complete_checked_lower_producer(self):
        lane.audit_source()
        lower=lane.lower.proof_files(); joined=lane.proof_files()
        self.assertEqual(set(joined),set(lower))
        self.assertTrue(joined['src/return.rs'].startswith(lower['src/return.rs']))
        for name in lower:
            if name not in ('src/lib.rs','src/return.rs'):self.assertEqual(joined[name],lower[name])
        self.assertEqual(set(lane.EXPECTED)-set(lane.lower.EXPECTED),{
            'release/owned/impl_AllocatorHeap_0/unlink_last_slab_proof/proof.json',
            'release/owned/impl_AllocatorHeap_0/release_last_slab_prefix_proof/proof.json',
            'release/owned/owning_slab_return/proof.json'})

    def test_prefix_refuses_changed_actual_final_dispatch(self):
        source=lane.lower.PRODUCT.read_text()
        for replacement in ('','self.release_span(source, slab.cast(), 1);'):
            changed=source.replace('self.release_span(source, slab.cast(), span_order(class));',replacement)
            with self.subTest(replacement=replacement),self.assertRaisesRegex(RuntimeError,'Actual final dispatch changed'):
                lane.prefix_source(changed)

    def test_rehashed_hidden_assumption_or_unregistered_helper_is_refused(self):
        for case in ('assumption','helper'):
            with self.subTest(case=case),tempfile.TemporaryDirectory() as directory:
                proofs=Path(directory)/'proofs';shutil.copytree(lane.PROOFS,proofs)
                cfg=copy.deepcopy(lane.pin());path=proofs/'creusot/slab_return.rs';text=path.read_text()
                text += ('\nfn hidden() { assert!(true); }\n' if case=='helper' else '\nfn hidden() { kani::assume(true); }\n')
                path.write_text(text);cfg['files']['creusot/slab_return.rs']=lane.creusot.sha(path)
                with patch.object(lane,'PROOFS',proofs),patch.object(lane,'pin',return_value=cfg):
                    with self.assertRaisesRegex(RuntimeError,'Authored helper/function|Unchecked premise'):
                        lane.audit_source()

    def test_changed_trusted_rejoin_contract_still_rejects_after_file_rehash(self):
        with tempfile.TemporaryDirectory() as directory:
            proofs=Path(directory)/'proofs';shutil.copytree(lane.PROOFS,proofs)
            cfg=copy.deepcopy(lane.pin());path=proofs/'creusot/slab_projection.rs'
            path.write_text(path.read_text().replace('#[trusted]','#[trusted]\n#[ensures(false)]',1))
            cfg['files']['creusot/slab_projection.rs']=lane.creusot.sha(path)
            with patch.object(lane,'PROOFS',proofs),patch.object(lane,'pin',return_value=cfg):
                with self.assertRaisesRegex(RuntimeError,'Complete trusted contract/body changed'):
                    lane.audit_source()

    def test_rehashed_call_to_unchecked_original_cannot_bypass_checked_import(self):
        with tempfile.TemporaryDirectory() as directory:
            proofs=Path(directory)/'proofs';shutil.copytree(lane.PROOFS,proofs)
            cfg=copy.deepcopy(lane.pin());path=proofs/'creusot/slab_return.rs';source=path.read_text()
            anchor='fn owning_slab_return(mut image: SlabPageImage, neighbor: &mut [u8], value: u8) {'
            self.assertEqual(source.count(anchor),1)
            path.write_text(source.replace(anchor,anchor+'\n    let bypass = slots(0);'))
            cfg['files']['creusot/slab_return.rs']=lane.creusot.sha(path)
            with patch.object(lane,'PROOFS',proofs),patch.object(lane,'pin',return_value=cfg):
                with self.assertRaisesRegex(RuntimeError,'Unchecked original allocator call'):
                    lane.audit_source()

    def test_resealed_changed_body_same_content_symlink_and_extra_source_refuse(self):
        for case in ('body','symlink','extra'):
            with self.subTest(case=case),tempfile.TemporaryDirectory() as directory:
                out=Path(directory);lane.stage(out,'positive');lane.verify_stage(out,'positive')
                path=out/'src/return.rs'
                if case=='body':path.write_bytes(path.read_bytes().replace(b').live -= 1;',b').live -= 2;'))
                elif case=='symlink':
                    same=out/'same.rs';same.write_bytes(path.read_bytes());path.unlink();path.symlink_to(same)
                else:(out/'src/extra.rs').write_text('fn unreviewed(){}\n')
                with self.assertRaises(RuntimeError):lane.verify_stage(out,'positive')

    def test_every_geometry_assertion_and_cover_is_mandatory(self):
        for suite in ('origin','origin-negative'):
            key,manifest=lane.origin_manifest(suite);name='transient::proofs::'+('origin_negative' if suite.endswith('negative') else 'origin')
            required=lane.kani_obligations.required(key,{name},manifest=manifest)[name]
            self.assertEqual(len(required),8);self.assertEqual(sum(o.category=='cover' for o in required),2)
            checks=[o.check() for o in required];lane.kani_obligations.validate(checks,required,name)
            for index in range(len(checks)):
                with self.subTest(suite=suite,index=index),self.assertRaises(RuntimeError):
                    lane.kani_obligations.validate(checks[:index]+checks[index+1:],required,name)

    def test_staged_layout_assertions_have_explicit_const_dispositions(self):
        key,manifest=lane.origin_manifest('origin')
        filename='final-slab-return/slab_layout.rs'
        self.assertEqual(manifest['files'][filename],lane.pin()['files']['slab_layout.rs'])
        policy=lane.kani_obligations.proof_admission.parse_policy(
            lane.kani_obligations.proof_admission.POLICY.read_text())
        found=lane.kani_obligations.source_obligations(lane.PROOFS/'slab_layout.rs')
        permits=policy['assertion_exclusions'][filename]
        self.assertEqual(len(found),8)
        self.assertEqual({lane.kani_obligations._descriptor(item) for item in found},
            {row[2] for row in permits})
        self.assertTrue(all(row[0]=='compile-time' and not row[1] for row in permits))
        lane.kani_obligations.required(key,set(manifest['suites'][key]),manifest=manifest)

    def test_controls_retain_the_positive_parent_rejoin_and_lower_body(self):
        positive=lane.proof_files()['src/return.rs']
        lower=lane.lower.proof_files()['src/return.rs']
        for control,false in lane.SEMANTICS.items():
            code=lane.proof_files(control)['src/return.rs']
            self.assertTrue(code.startswith(lower));self.assertEqual(code.count(false.encode()),1)
            self.assertEqual(code.replace(('\n    '+false).encode(),b''),positive)
        for control in lane.ERASURES:
            code=lane.checked_slab(control)
            self.assertEqual(code.split('struct SoleSlab',1)[1],lane.checked_slab().split('struct SoleSlab',1)[1])

    def test_lower_inventory_requires_the_supplied_complete_union(self):
        # The extra raw Coma must be checked against the caller's union, not
        # silently accepted under the original producer's five-file inventory.
        with tempfile.TemporaryDirectory() as directory:
            out=Path(directory);root=out/'verif/page_pool_creusot_rlib';root.mkdir(parents=True)
            (out/'inventory.json').write_text('{"goals":{},"originals":{},"hashes":{}}\n')
            for name in lane.lower.EXPECTED:
                p=root/('proof/'+name.removesuffix('/proof.json')+'.coma');p.parent.mkdir(parents=True,exist_ok=True);p.write_text('')
            for name in lane.lower.ORIGINALS:
                p=root/name;p.parent.mkdir(parents=True,exist_ok=True);p.write_text('')
            with self.assertRaisesRegex(RuntimeError,'Unexpected complete translation population'):
                lane.lower.load_inventory(out,expected=lane.EXPECTED)


if __name__=='__main__':unittest.main()
