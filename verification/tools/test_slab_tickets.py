from pathlib import Path
import tempfile
import unittest

import slab_tickets as slab


class SlabTicketsSource(unittest.TestCase):
    def test_exact_projection_and_complete_trust_contracts(self):
        proof,fixture=slab.PROOF.read_text(),slab.FIXTURE.read_text()
        slab.audit(proof,fixture)
        for old,new in (
            ('Perm::from_mut(unsafe { &mut *header })','Perm::from_mut(&mut image.header)'),
            ('val_unsized()@.len() == 224','val_unsized()@.len() == 480'),
            ('count < 256usize','count < 512usize')):
            with self.assertRaisesRegex(RuntimeError,'contract/body'):
                slab.audit(proof.replace(old,new),fixture)
        for changed in (fixture.replace('224','480'),fixture.replace('align(256)','align(512)')):
            with self.assertRaisesRegex(RuntimeError,'fixture'):
                slab.audit(proof,changed)

    def test_no_extra_trust_or_unchecked_algorithm_calls(self):
        proof,fixture=slab.PROOF.read_text(),slab.FIXTURE.read_text()
        with self.assertRaisesRegex(RuntimeError,'trust leaf'):
            slab.audit(proof+'\n#[trusted] fn assumed_ownership(){}',fixture)
        for target in ('pop_allocate','bump_allocate','nonfinal_release','link_slab','unlink_slab'):
            with self.assertRaisesRegex(RuntimeError,'unchecked source target'):
                slab.audit(proof+'\nfn bad(){unsafe{Heap::'+target+'();}}',fixture)
        with self.assertRaisesRegex(RuntimeError,'correspondence'):
            slab.audit(proof.replace('#[erasure(super::Heap::bump_allocate)]',''),fixture)

    def test_selected_bump_and_exact_typed_span_staging(self):
        with tempfile.TemporaryDirectory() as name:
            output=Path(name);staged=slab.stage(output)
            text=(output/'src/lib.rs').read_text()
            self.assertEqual(staged['src/slab_embedding.rs'],slab.creusot.sha(slab.PROOF))
            self.assertIn('payload: [core::mem::MaybeUninit<u8>; 224]',text)
            self.assertNotIn('payload: [core::mem::MaybeUninit<u8>; 480]',text)
            bump=slab.complete_item(text,'unsafe fn bump_allocate(')
            self.assertIn('index = (*slab).bump;',bump)
            self.assertIn('(*slab).bump += 1;',bump)
            self.assertIn('(*slab).live += 1;',bump)
            self.assertIn('self.unlink_slab(slab, class);',bump)
            self.assertNotIn('read()',bump)
            self.assertEqual(len(slab.EXPECTED),11)
            self.assertNotIn('impl_AllocatorHeap/link_import/proof.json',slab.EXPECTED)

    def test_consuming_move_and_user_loan_end_precede_release(self):
        proof=slab.PROOF.read_text()
        call=slab.complete_item(proof,'fn owning_tickets_witness(')
        release=call.index('heap.release_checked(p2,')
        for loan in ('user2','token2','r2','pad2'):
            self.assertLess(call.index('drop('+loan+');'),release)
        take=slab.complete_item(proof,"fn take_cell<'a>")
        self.assertIn('owner.cells[index].take().unwrap()',take)
        returned=slab.complete_item(proof,"unsafe fn release_checked<'a>")
        self.assertIn('mut live:Ghost<LiveTicket',returned)
        self.assertLess(returned.index('release_step_checked('),returned.index('return_cell('))
        self.assertIn('live.into_inner()',returned)
        self.assertNotIn('derive(Clone',proof)
        self.assertIn('Some(c2.into_inner())',call)
        self.assertIn('drop(owner)',call)
        self.assertIn('image.payload@.subsequence(40,224)',call)

    def test_semantic_controls_retain_true_claims_and_valid_references(self):
        proof=slab.PROOF.read_text()
        for control in slab.CONTROLS:
            changed=slab.mutate(proof,control)
            self.assertNotEqual(changed,proof)
            if control not in slab.ERASURE:
                self.assertIn('proof_assert!(key(owner.cells[2]) == None);',changed)
                self.assertIn('proof_assert!(encoded(contents(owner.cells[3]),NO_SLOT));',changed)
                self.assertIn('neighbor_view[0]@ == Some(0xa5u8)',changed)
        self.assertIn('key(owner.cells[2]) != None',slab.mutate(proof,'issued-slot'))
        self.assertIn('encoded(contents(owner.cells[3]),0u16)',slab.mutate(proof,'chain-tail'))
        self.assertIn('neighbor_view[0]@ == Some(0u8)',slab.mutate(proof,'neighbor'))
        self.assertIn('ghost!{drop(ticket2.into_inner());};',slab.mutate(proof,'consumed-ticket'))

    def test_body_controls_touch_only_designated_checked_method(self):
        proof=slab.PROOF.read_text()
        for control,name in slab.ERASURE.items():
            changed=slab.mutate(proof,control)
            old=slab.complete_item(proof,'unsafe fn '+name)
            new=slab.complete_item(changed,'unsafe fn '+name)
            self.assertNotEqual(old,new)
            self.assertEqual(proof.replace(old,''),changed.replace(new,''))

    def test_full_sdk_native_complement_keeps_class0_extent_and_live_neighbor(self):
        native=slab.NATIVE.read_text()
        self.assertIn('include!("source.rs")',native)
        self.assertIn('(Some(0),8,28,256)',native)
        self.assertIn('payload:[MaybeUninit::new(fill);224]',native)
        self.assertIn('payload.add(40),184',native)
        self.assertIn('heap.allocate(&mut NoPages',native)
        self.assertIn('heap.release(&mut NoPages',native)
        self.assertIn('for fill in [0u8,0x93,0xff]',native)
        self.assertNotIn('heap.release(&mut NoPages,neighbor',native)


if __name__=='__main__':unittest.main()
