from pathlib import Path
import tempfile
import unittest

import buddy_owner as owner


class OwnedAcquireSource(unittest.TestCase):
    def test_existing_arm_preserves_search_and_exact_actual_suffix(self):
        source = owner.allocator.PRODUCT.read_text()
        arm = owner.existing_arm(source)
        self.assertIn('while previous_bin < ORDERS && self.pages[band][previous_bin].is_null()', arm)
        self.assertIn('clear_free(page, offset, found);', arm)
        self.assertIn('self.rebin_page(page, previous_bin);', arm)
        self.assertIn('Some(page.cast::<u8>().add(offset))', arm)
        with self.assertRaisesRegex(RuntimeError, 'Existing-bin arm'):
            owner.existing_arm(source.replace('self.pages[band][previous_bin]\n        };',
                                             'self.pages[band][order]\n        };'))

    def test_same_object_constructor_cannot_be_replaced_by_unrelated_loans(self):
        proof, fixture = owner.PROOF.read_text(), owner.FIXTURE.read_text()
        owner.audit(proof, fixture)
        with self.assertRaisesRegex(RuntimeError, 'constructor'):
            owner.audit(proof.replace('Perm::from_mut(unsafe { &mut (&mut (*parent).payload)[..] })',
                                      'Perm::from_mut(&mut unrelated[..])'), fixture)
        with self.assertRaisesRegex(RuntimeError, 'representation guard'):
            owner.audit(proof, fixture.replace('== 512);', '== 256);'))

    def test_safe_image_reborrows_cannot_replace_parent_raw_field_loans(self):
        proof, fixture = owner.PROOF.read_text(), owner.FIXTURE.read_text()
        for old, new in (
            ('Perm::from_mut(unsafe { &mut *header })', 'Perm::from_mut(&mut image.header)'),
            ('Perm::from_mut(unsafe { &mut (&mut (*parent).payload)[..] })',
             'Perm::from_mut(&mut image.payload[..])'),
        ):
            self.assertIn(old, proof)
            with self.subTest(field=old), self.assertRaisesRegex(RuntimeError, 'constructor'):
                owner.audit(proof.replace(old, new), fixture)
        with self.assertRaisesRegex(RuntimeError, 'parent raw projection'):
            owner.audit(proof, fixture.replace(
                'unsafe { &mut *header } as *mut PageHeader',
                '&mut image.header as *mut PageHeader'))

    def test_parent_raw_origin_and_bin_import_remain_source_bound(self):
        proof, fixture = owner.PROOF.read_text(), owner.FIXTURE.read_text()
        with self.assertRaisesRegex(RuntimeError, 'parent raw projection'):
            owner.audit(proof, fixture.replace('let parent = image as *mut PageImage;',
                'let parent = &mut image.header as *mut PageHeader as *mut PageImage;'))
        with self.assertRaisesRegex(RuntimeError, 'link import contract'):
            owner.audit(proof.replace('unsafe fn link_page_import', 'unsafe fn link_page_import', 1)
                .replace('#[requires(order == 6usize && singleton(*self, page, 8usize))]',
                         '#[requires(order == 6usize)]'), fixture)

    def test_no_new_trusted_algorithm_or_unchecked_target(self):
        proof, fixture = owner.PROOF.read_text(), owner.FIXTURE.read_text()
        with self.assertRaisesRegex(RuntimeError, 'trust leaf'):
            owner.audit(proof + '\n#[trusted]\nfn assumed_acquire(){}', fixture)
        with self.assertRaisesRegex(RuntimeError, 'unchecked source target'):
            owner.audit(proof + '\nfn unchecked(h: &mut Heap, p: *mut PageHeader) { unsafe { h.rebin_page(p,7); } }', fixture)

    def test_independent_controls_keep_original_true_postcondition(self):
        proof = owner.PROOF.read_text()
        for control in owner.CONTROLS:
            changed = owner.mutate(proof, control)
            self.assertNotEqual(changed, proof)
        changed = owner.mutate(proof, 'wrong-origin')
        self.assertIn('offset_logic(32768), None => false', changed)
        self.assertIn('offset_logic(32769), None => false', changed)
        self.assertNotIn('#[ensures(result == None)]', changed)

    def test_adjacent_source_items_retain_only_their_own_complete_attributes(self):
        base=owner.allocator.PROOF.read_text()
        width=owner.decorated_item(base,'width')
        self.assertTrue(width.startswith('#[logic(open(self))]'))
        self.assertIn('fn width(',width)
        self.assertNotIn('fn start(',width)
        set_free=owner.decorated_item(base,'set_free_proof')
        self.assertIn('#[erasure(super::set_free)]',set_free)
        self.assertIn('#[requires(order < 8usize && offset < PAGE)]',set_free)
        self.assertIn('unsafe fn set_free_proof(',set_free)

    def test_real_staging_retains_native_object_and_source_types(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            staged = owner.stage(output)
            self.assertEqual(staged['src/buddy_owner.rs'], owner.creusot.sha(owner.PROOF))
            text = (output / 'src/lib.rs').read_text()
            self.assertIn('#[repr(C, align(65536))]\nstruct PageImage', text)
            self.assertIn('payload: [MaybeUninit<u8>; PAYLOAD_BYTES]', text)
            self.assertIn('type Heap=AllocatorHeap<2,1>;', text)
            self.assertIn('let page = self.pages[band][previous_bin];', text)
            self.assertNotIn('    partial:', text)
            self.assertNotIn('proof_release_', text)
            self.assertNotIn('mod coverage', text)
            base=(output/'src/buddy.rs').read_text()
            self.assertNotIn('free_count_checked',base)
            self.assertNotIn('coalesce',base)
            self.assertNotIn('mod steps',base)
            self.assertNotIn('minimum', (output/'src/numeric.rs').read_text())
            self.assertEqual(len(owner.EXPECTED),15)
            for name in owner.BASE_HELPERS:
                self.assertIn('fn '+name+'_proof(',base)



if __name__ == '__main__':
    unittest.main()
