import tempfile
from pathlib import Path
import unittest

import vec_bounds as bounds


class BoundsStaging(unittest.TestCase):
    def test_extra_original_derive_is_explicit_and_cannot_supply_a_checked_helper(self):
        extra = set(bounds.ORIGINAL) - set(bounds.creusot.ORIGINAL_SOURCE_GOALS)
        self.assertEqual(extra, {'page_pool/impl_Clone_for_VecBounds/clone.coma'})
        self.assertEqual(bounds.ORIGINAL[next(iter(extra))], frozenset(('vc_clone_VecBounds',)))
        self.assertEqual(len(bounds.ORIGINAL), 21)
        self.assertEqual(sum(map(len, bounds.ORIGINAL.values())), 26)
        with self.assertRaisesRegex(RuntimeError, 'Unchecked original-derived.*clone_VecBounds'):
            bounds.creusot_report.audit_checked_coma('let clone_VecBounds = any')

    def test_context_preserves_the_actual_query_receiver_and_targets(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            staged = bounds.stage(output)
            self.assertIn('src/vec_bounds_query.rs', staged)
            source = (output / 'src/page_pool.rs').read_text()
            recovered = __import__('re').sub(r'(?m)^\s*#\[creusot_std::prelude::trusted\]\n', '', source)
            original = bounds.MEMORY.read_text()
            for signature in ('struct VecBounds', 'unsafe impl page_pool::Backing for VecBounds',
                              'impl VecBounds', 'unsafe impl RetainedBounds for VecBounds'):
                self.assertIn(bounds.provider_resource.complete_item(original, signature), recovered)
            self.assertNotIn('impl ResourceBacking for VecBounds', source)
            self.assertIn('target_pointer_width="64"', (output / 'src/lib.rs').read_text())

    def test_extra_trust_and_unchecked_original_calls_are_refused(self):
        source = bounds.QUERY.read_text()
        bounds.audit(source)
        for extra in ('\n#[trusted]\nfn unrelated() {}', '\n#[creusot_std::prelude::trusted] fn extra() {}', '\nfn unchecked() { self.contains(0..1); }',
                      '\nimpl ResourceBacking for VecBounds {}', '\nfn manufactured() { Ghost::conjure(); }'):
            with self.subTest(extra=extra), self.assertRaises(RuntimeError):
                bounds.audit(source + extra)

    def test_raw_bridge_body_is_exact(self):
        source = bounds.QUERY.read_text().replace('ptr::read_unaligned(', 'ptr::read(')
        with self.assertRaisesRegex(RuntimeError, 'Raw read differs'):
            bounds.audit(source)

    def test_erasure_control_changes_only_the_selected_executable_branch(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            bounds.stage(output, 'erasure')
            staged = (output / 'src/vec_bounds_query.rs').read_text()
            self.assertIn('if bytes.end <= page_pool::ROOT_BYTES {\n            return false;', staged)
            self.assertEqual((output / 'src/vec_bounds_witness.rs').read_text(), bounds.WITNESS.read_text())

    def test_derive_control_calls_the_actual_unproved_clone_from_checked_code(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            bounds.stage(output, 'derive')
            self.assertIn('bounds.clone().contains_query(bytes, metadata)',
                          (output / 'src/vec_bounds_query.rs').read_text())
            self.assertEqual((output / 'src/vec_bounds_witness.rs').read_text(), bounds.WITNESS.read_text())
            self.assertIn('page_pool/impl_Clone_for_VecBounds/clone.coma', bounds.ORIGINAL)

    def test_boundary_control_changes_only_the_owning_assertion(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            bounds.stage(output, 'boundary')
            staged = (output / 'src/vec_bounds_query.rs').read_text()
            self.assertEqual(staged, bounds.QUERY.read_text())
            self.assertIn('assert!(!view.contains_query(0..ROOT_BYTES, metadata));',
                          (output / 'src/vec_bounds_witness.rs').read_text())

    def test_frame_control_keeps_the_actual_query_implementation(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            bounds.stage(output, 'frame')
            self.assertEqual((output / 'src/vec_bounds_query.rs').read_text(), bounds.QUERY.read_text())
            self.assertIn('assert!(image[0] == 0x5au8);', (output / 'src/vec_bounds_witness.rs').read_text())

    def test_witness_cannot_assume_its_own_validity(self):
        source = bounds.WITNESS.read_text()
        bounds.audit_witness(source)
        for extra in ('\n#[requires(false)] fn vacuous() {}', '\n#[trusted] fn unproved() {}',
                      '\nfn manufactured() { Ghost::conjure(); }'):
            with self.subTest(extra=extra), self.assertRaises(RuntimeError):
                bounds.audit_witness(source + extra)

    def test_origin_control_uses_the_same_real_image_at_the_wrong_origin(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            bounds.stage(output, 'origin')
            self.assertEqual((output / 'src/vec_bounds_query.rs').read_text(), bounds.QUERY.read_text())
            self.assertIn('let view = VecBounds { pointer: payload_start, pages };',
                          (output / 'src/vec_bounds_witness.rs').read_text())


if __name__ == '__main__':
    unittest.main()
