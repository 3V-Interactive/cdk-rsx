from pathlib import Path
import tempfile
import unittest

import buddy_slab_span as span


class SmallOrderSpanAdmission(unittest.TestCase):
    def test_unchanged_complete_trust_leaves_are_the_only_imports(self):
        proof = span.PROOF.read_text()
        span.audit(proof)
        with self.assertRaisesRegex(RuntimeError, 'trust leaf'):
            span.audit(proof + '\n#[trusted]\nfn arbitrary_allocator() {}')
        with self.assertRaisesRegex(RuntimeError, 'complete contract/body'):
            span.audit(proof.replace('#[trusted]\n#[erasure(<*mut u8>::add)]',
                                    '#[ensures(false)]\n#[trusted]\n#[erasure(<*mut u8>::add)]'))

    def test_ignored_or_external_checked_code_is_refused(self):
        proof = span.PROOF.read_text()
        for annotation in ('#[ignore]', '#[external_body]'):
            with self.subTest(annotation=annotation), self.assertRaisesRegex(RuntimeError,'Unchecked'):
                span.audit(proof + '\n' + annotation + '\nfn unchecked() {}')

    def test_both_orders_have_actual_constructed_callers(self):
        proof = span.PROOF.read_text()
        self.assertIn('owning_transition(image, 0)', proof)
        self.assertIn('owning_transition(image, 1)', proof)
        self.assertEqual(len(span.EXPECTED), 16)
        with self.assertRaisesRegex(RuntimeError, 'Both small-order'):
            span.audit(proof.replace('owning_minimum_witness', 'renamed'))

    def test_exact_stage_uses_new_owned_module_and_keeps_actual_source(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            staged = span.stage(output)
            self.assertEqual((output/'src/buddy_owner.rs').read_bytes(), span.PROOF.read_bytes())
            self.assertEqual(staged['src/buddy_owner.rs'], span.creusot.sha(span.PROOF))
            self.assertIn(span.buddy_owner.existing_arm(span.allocator.PRODUCT.read_text()),
                          (output/'src/lib.rs').read_text())
            self.assertNotIn('owning_exhaust_witness', (output/'src/buddy_owner.rs').read_text())
            self.assertIn('split_word(found,i)', (output/'src/buddy_owner.rs').read_text())

    def test_order_controls_are_independent_valid_context_assertions(self):
        proof = span.PROOF.read_text()
        for control, order in (('order0-origin','0'),('order1-origin','1')):
            changed = span.mutate(proof, control)
            self.assertIn('#[requires(order == 0usize || order == 1usize)]', changed)
            self.assertIn('order != '+order+'usize || result', changed)
            self.assertIn('offset_logic(32768), None => false', changed)
            self.assertIn('offset_logic(32769)', changed)
            self.assertEqual(changed.count('owning_transition(image, 0)'),1)
            self.assertEqual(changed.count('owning_transition(image, 1)'),1)

    def test_complement_control_keeps_true_exact_extent(self):
        changed = span.mutate(span.PROOF.read_text(),'wrong-complement')
        self.assertIn('len() == 32768 - span_bytes@',changed)
        self.assertIn('len() == 1',changed)
        self.assertNotIn('#[requires(false)]',changed)

    def test_body_control_changes_only_live_count_increment(self):
        proof = span.PROOF.read_text()
        changed = span.mutate(proof,'erasure')
        self.assertEqual(changed.replace(').live_spans += 2;',').live_spans += 1;'),proof)

    def test_header_frontend_contains_exact_actual_write(self):
        proof = span.HEADER.read_text()
        item = span.complete_item(proof, 'unsafe fn header_initializer_probe(')
        body = '{\n    unsafe {\n' + span.header_source() + '\n    }\n}'
        self.assertEqual(item[item.index('{'):],body)
        self.assertIn('reserved: [0; SLAB_RESERVED]',body)
        self.assertNotIn('Perm::from_mut',proof)


if __name__ == '__main__':
    unittest.main()
