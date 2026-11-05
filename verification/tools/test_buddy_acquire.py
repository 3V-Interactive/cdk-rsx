"""Admission regressions for the exact SDK split/counter fragment."""
import tempfile
import unittest
from pathlib import Path

import buddy_acquire as subject


class SplitCorrespondenceTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = subject.allocator.PRODUCT.read_bytes()

    def test_complete_loop_and_counter_are_retained_without_selection_or_bins(self):
        wrapper = subject.split_fragment(self.source)
        self.assertIn(b'while found > order {', wrapper)
        self.assertIn(b'found -= 1;', wrapper)
        self.assertIn(b'set_free(page, offset + block_bytes(found), found);', wrapper)
        self.assertIn(b'(*page).live_spans += 1;', wrapper)
        self.assertNotIn(b'trailing_zeros', wrapper)
        self.assertNotIn(b'clear_free(', wrapper)
        self.assertNotIn(b'rebin_page', wrapper)

    def test_changed_loop_or_counter_boundary_is_rejected(self):
        for old, new in ((b'while found > order {', b'while found >= order {'),
                         (b'(*page).live_spans += 1;', b'(*page).live_spans += 2;')):
            with self.subTest(old=old), self.assertRaises(RuntimeError):
                subject.split_fragment(self.source.replace(old, new))

    def test_ambiguous_source_anchor_is_rejected(self):
        with self.assertRaises(RuntimeError):
            subject.split_fragment(self.source + b'    unsafe fn acquire_span(')

    def test_interior_instruction_is_never_silently_dropped(self):
        changed = self.source.replace(b'                found -= 1;',
                                     b'                found -= 1;\n                (*page).band = 0;')
        self.assertIn(b'(*page).band = 0;', subject.split_fragment(changed))

    def test_original_algorithm_cannot_be_used_as_a_checked_callee(self):
        proof = subject.PROOF.read_text()
        for body in ('proof_split_metadata(page, offset, found, order);',
                     'let f = super::super::proof_split_metadata;',
                     'super::super::set_free(page, offset, order);',
                     '#[trusted] fn assumed_split() {}'):
            with self.subTest(body=body), self.assertRaises(RuntimeError):
                subject.audit(proof + '\nunsafe fn bypass() { ' + body + ' }')

    def test_control_changes_checked_shadow_only(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            positive, negative = root / 'positive', root / 'negative'
            positive.mkdir(); negative.mkdir()
            subject.stage(positive, None)
            subject.stage(negative, 'erasure')
            self.assertEqual((positive / 'src/lib.rs').read_bytes(), (negative / 'src/lib.rs').read_bytes())
            self.assertIn('found -= 1;', (positive / 'src/acquire.rs').read_text())
            self.assertIn('found -= 2;', (negative / 'src/acquire.rs').read_text())


if __name__ == '__main__':
    unittest.main()
