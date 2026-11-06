import tempfile
from pathlib import Path
import unittest
from unittest.mock import patch
import sparse_payload as payload

class SparsePayloadStaging(unittest.TestCase):
    def test_independent_complete_report_scope(self):
        self.assertEqual(len(payload.EXPECTED),22)
        self.assertEqual(len(payload.ORIGINAL),21)
        self.assertEqual(sum(map(len,payload.ORIGINAL.values())),26)
        self.assertEqual(payload.EXPECTED['claim/owner/write_window/proof.json'],'vc_write_window_T')
        self.assertNotIn('initialize/impl_Pool_B/initialize_proof/proof.json',payload.EXPECTED)

    def test_source_exact_transitive_helpers_retain_all_attributes(self):
        with tempfile.TemporaryDirectory() as directory:
            out=Path(directory);payload.stage(out)
            proof=(out/'src/proof.rs').read_text()
            self.assertEqual(proof.count('fn div32('),1)
            self.assertEqual(proof.count('fn mod32('),1)
            for name in ('owner_step_geometry','owner_bits','control_words'):
                self.assertIn(payload.annotated_item((payload.CORE/'control.rs').read_text(),name),proof)
            for name in ('chunk_matches','first_set_bit'):
                self.assertIn(payload.annotated_item((payload.CORE/'bit_queries.rs').read_text(),name),
                    (out/'src/bit_queries.rs').read_text())
            self.assertNotIn('mod initialize;',proof)
            self.assertNotIn('ResourceBacking',proof)
            self.assertIn('Perm::from_ref(&image[..])',(out/'src/owner.rs').read_text())
            self.assertNotIn('Perm::from_mut(', (out/'src/owner.rs').read_text())

    def test_only_reviewed_raw_query_leaf_is_trusted(self):
        with tempfile.TemporaryDirectory() as directory:
            out=Path(directory);payload.stage(out)
            query=(out/'src/vec_bounds_query.rs').read_text()
            self.assertEqual(payload.trusted_items.trusted_functions(query),['read_query'])
            self.assertEqual(payload.creusot.function_body(query,'read_query'),
                payload.creusot.function_body(payload.POOL.read_text(),'read'))
            self.assertNotIn('installation_owner_frame',query)

    def test_owner_validity_and_permissions_cannot_be_assumed(self):
        source=payload.OWNER.read_text();payload.audit_owner(source)
        for mutation in ('#[trusted]\n'+source,source.replace('fn owned_payload(', '#[requires(false)]\nfn owned_payload('),
                         source+'\nfn invented(){ Ghost::conjure(); }',source+'\nfn assumed(){ assume!(true); }'):
            with self.subTest(mutation=mutation[-60:]),self.assertRaises(RuntimeError):payload.audit_owner(mutation)
        with self.assertRaises(RuntimeError):
            payload.audit_owner(source.replace('drop(metadata);','let late = metadata;'))

    def test_all_semantic_controls_keep_actual_query_and_target_owner(self):
        with tempfile.TemporaryDirectory() as directory:
            base=Path(directory)/'base';payload.stage(base)
            query=(base/'src/vec_bounds_query.rs').read_bytes()
            for control,(old,new) in payload.CONTROLS.items():
                out=Path(directory)/control;payload.stage(out,control)
                self.assertEqual((out/'src/vec_bounds_query.rs').read_bytes(),query)
                self.assertIn(new,(out/'src/owner.rs').read_text())
                self.assertEqual((out/'src/owner.rs').read_text(),payload.OWNER.read_text().replace(old,new))

    def test_body_control_mutates_the_actual_checked_query(self):
        with tempfile.TemporaryDirectory() as directory:
            out=Path(directory);payload.stage(out,'erasure')
            self.assertIn('if bytes.end <= page_pool::ROOT_BYTES {\n            return false;',
                (out/'src/vec_bounds_query.rs').read_text())
            self.assertEqual((out/'src/owner.rs').read_text(),payload.OWNER.read_text())

    def test_stage_reconsumption_refuses_mutation_and_symlink(self):
        with tempfile.TemporaryDirectory() as directory:
            out=Path(directory);payload.stage(out)
            target=out/'src/owner.rs';original=target.read_bytes()
            target.write_bytes(original+b'\n')
            with self.assertRaisesRegex(RuntimeError,'Staged input changed'):payload.verify_stage(out)
            target.unlink();reference=out/'owner-ref.rs';reference.write_bytes(original);target.symlink_to(reference)
            with self.assertRaisesRegex(RuntimeError,'symlinked'):payload.verify_stage(out)

    def test_native_fixture_erases_only_proof_attributes_and_macro_spelling(self):
        source=payload.native_fixture()
        self.assertNotIn('#[',source)
        self.assertNotIn('creusot_std',source)
        self.assertIn('pub fn sparse_payload_supplied_image()',source)
        self.assertIn('vec![0u8; PAGE_BYTES * 5]',source)
        with patch.object(type(payload.OWNER),'read_text',return_value=payload.OWNER.read_text().replace('#[invariant(i@ <= image@.len())]','#[trusted]')):
            with self.assertRaisesRegex(RuntimeError,'fixture attribute'):payload.native_fixture()

if __name__=='__main__':unittest.main()
