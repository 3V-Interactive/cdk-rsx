from pathlib import Path
import tempfile
import unittest
from unittest import mock

import slab_embedding as slab
import slab_embedding_native as native


class SlabEmbeddingSource(unittest.TestCase):
    def test_exact_trusted_leaves_and_parent_raw_projection(self):
        proof,fixture=slab.PROOF.read_text(),slab.FIXTURE.read_text()
        slab.audit(proof,fixture)
        for old,new in (
            ('Perm::from_mut(unsafe { &mut *header })','Perm::from_mut(&mut image.header)'),
            ('Perm::from_mut(unsafe { &mut (&mut (*parent).payload)[..] })','Perm::from_mut(&mut image.payload[..])'),
            ('result.2.bytes.inner.val_unsized()@.len() == 480','result.2.bytes.inner.val_unsized()@.len() == 479')):
            with self.assertRaisesRegex(RuntimeError,'complete body'):
                slab.audit(proof.replace(old,new),fixture)
        with self.assertRaisesRegex(RuntimeError,'fixture'):
            slab.audit(proof,fixture.replace('let parent = image as *mut SlabImage;',
                'let parent = &mut image.header as *mut Slab as *mut SlabImage;'))

    def test_no_additional_trust_or_unchecked_algorithm(self):
        proof,fixture=slab.PROOF.read_text(),slab.FIXTURE.read_text()
        with self.assertRaisesRegex(RuntimeError,'premise'):
            slab.audit(proof+'\n#[trusted] fn assumed_history(){}',fixture)
        with self.assertRaisesRegex(RuntimeError,'unchecked source target'):
            slab.audit(proof+'\nfn bad(h:&mut Heap,p:*mut Slab) {unsafe{h.unlink_slab(p,0);}}',fixture)

    def test_selected_pop_overwrites_lexical_parameter(self):
        with tempfile.TemporaryDirectory() as directory:
            output=Path(directory);staged=slab.stage(output)
            target=(output/'src/lib.rs').read_text()
            self.assertEqual(staged['src/slab_embedding.rs'],slab.creusot.sha(slab.PROOF))
            pop=slab.complete_item(target,'    unsafe fn pop_allocate(')
            self.assertIn('mut index: u16',pop)
            self.assertLess(pop.index('index = (*slab).free;'),pop.index('index as usize'))
            self.assertIn('(*slab).free = cell.cast::<u16>().read();',pop)
            self.assertIn('self.unlink_slab(slab, class);',pop)
            self.assertNotIn('(*slab).bump +=',pop)
            release=slab.complete_item(target,'    unsafe fn nonfinal_release(')
            self.assertIn('pointer.cast::<u16>().write((*slab).free);',release)
            self.assertNotIn('release_span',release)
            self.assertEqual(len(slab.EXPECTED),8)
            self.assertNotIn('link_slab_import/proof.json',slab.EXPECTED)

    def test_linear_release_happens_after_request_and_padding_loans_end(self):
        proof=slab.PROOF.read_text()
        caller=slab.complete_item(proof,'fn embedded_cells_witness(')
        release=caller.index('heap.nonfinal_release_proof(')
        for loan in ('user2','user2_token','request2','padding2'):
            self.assertLess(caller.index('drop('+loan+');'),release)
        self.assertIn('class: usize,\n        mut live: Ghost<LiveTicket',proof)
        self.assertNotIn('derive(Clone',proof)
        self.assertIn('outside.inner.val_unsized()@ == *outside_before',caller)
        self.assertIn('rest.inner.val_unsized()@ == *rest_before',caller)

    def test_controls_retain_true_offset_and_real_neighbor_frame(self):
        proof=slab.PROOF.read_text()
        for control in slab.CONTROLS:self.assertNotEqual(slab.mutate(proof,control),proof)
        wrong=slab.mutate(proof,'wrong-cell')
        self.assertIn(' + 32 + selected@ * cell_width(class)@',wrong)
        self.assertIn(' + 33 + selected@ * cell_width(class)@',wrong)
        neighbor=slab.mutate(proof,'neighbor')
        self.assertIn('neighbor_view[0]@ == Some(0xa5u8)',neighbor)
        self.assertIn('neighbor_view[0]@ == Some(0u8)',neighbor)

    def test_closed_exact_import_family_and_independent_word_inventory(self):
        self.assertEqual(set(native.SUITES),{'slab-links','slab-links-negative','slab-chain-geometry',
            'slab-embedding-words','slab-embedding-word-read-negative','slab-embedding-word-write-negative'})
        sources={str(p.relative_to(native.ROOT)):native.kani.sha(p) for p in native.inputs()}
        captured=native.capture_manifests(sources)
        for suite,(_,harnesses) in native.WORDS.items():
            inventory=native.kani.kani_obligations.required(suite,harnesses,manifest=captured.words.data)
            self.assertEqual(set(inventory),harnesses)
            self.assertTrue(all(any(o.category=='cover' for o in items) for items in inventory.values()))
        with self.assertRaisesRegex(RuntimeError,'family'):
            native.verify({}, {}, {}, {}, captured)
        with self.assertRaisesRegex(RuntimeError,'family'):
            native.verify({s:{} for s in (*native.SUITES,'extra')}, {}, {}, {}, captured)

    def test_actual_producer_staging_and_metadata_protocols_stay_distinct(self):
        for suite in native.SUITES:
            staged,_,_=native.staging(suite)
            self.assertIn('main.rs',staged)
            if suite not in native.WORDS:
                self.assertTrue(staged['transient.rs'].startswith((native.kani.PLATFORM/'transient.rs').read_bytes()))
            else:
                self.assertNotIn('transient.rs',staged)
                self.assertIn(b'target_endian="little"',staged['main.rs'])
        checkout={'factory':'f','sdk':'s','factory_status':'','sdk_status':''}
        old=native.expected_metadata('slab-links',checkout,{}, {},{})
        current=native.expected_metadata('slab-chain-geometry',checkout,{}, {},{})
        self.assertIn('sdkStatus',old);self.assertNotIn('sdk_status',old)
        self.assertIn('sdk_status',current);self.assertNotIn('sdkStatus',current)


if __name__=='__main__':unittest.main()
