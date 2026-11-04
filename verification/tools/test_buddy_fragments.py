"""Production fragment identity, boundaries and fail-closed staging checks."""
from pathlib import Path
import unittest

import buddy_fragments


SOURCE = Path(__file__).resolve().parents[2] / 'cdk-rsx/ver1/crates/cdk-rsx-platform/src/transient.rs'


class BuddyFragmentTests(unittest.TestCase):
    def test_full_contiguous_source_bytes_and_no_high_level_stub(self):
        source = SOURCE.read_bytes()
        wrapper, manifest = buddy_fragments.stage(source)
        begin = source.index(b'            let mut found = ((*page).available')
        end = source.index(b'            self.rebin_page(page, previous_bin);', begin)
        fragment = source[begin:end]
        self.assertEqual(wrapper.count(fragment), 1)
        self.assertEqual(manifest['acquireMetadata']['bytes'], len(fragment))
        for operation in (b'clear_free(page, offset, found);',
                          b'while found > order {',
                          b'set_free(page, offset + block_bytes(found), found);',
                          b'(*page).live_spans += 1;'):
            self.assertIn(operation, fragment)
        self.assertNotIn(b'rebin_page', wrapper)

    def test_missing_or_ambiguous_anchor_is_rejected(self):
        source = SOURCE.read_bytes()
        for broken in (source.replace(b'    unsafe fn acquire_span(', b'    unsafe fn renamed('),
                       source + b'    unsafe fn acquire_span('):
            with self.subTest(broken=broken[-60:]):
                with self.assertRaises(RuntimeError):
                    buddy_fragments.stage(broken)

    def test_added_selected_instruction_is_preserved_and_reidentified(self):
        source = SOURCE.read_bytes()
        anchor = b'            (*page).live_spans += 1;'
        altered = source.replace(anchor, b'            (*page).band = 1;\n' + anchor)
        original_wrapper, original_manifest = buddy_fragments.stage(source)
        wrapper, manifest = buddy_fragments.stage(altered)
        self.assertIn(b'            (*page).band = 1;\n', wrapper)
        self.assertNotEqual(original_wrapper, wrapper)
        self.assertNotEqual(original_manifest, manifest)

    def test_truncated_counter_boundary_is_rejected(self):
        source = SOURCE.read_bytes().replace(b'            (*page).live_spans += 1;\n', b'')
        with self.assertRaises(RuntimeError):
            buddy_fragments.stage(source)

    def test_coalesce_complete_loop_and_final_insert_are_preserved(self):
        source = SOURCE.read_bytes()
        wrapper, manifest = buddy_fragments.stage(source, 'coalesce')
        begin = source.index(b'            while order + 1 < ORDERS {')
        end = source.index(b'            self.rebin_page(page, previous_bin);', begin)
        fragment = source[begin:end]
        self.assertEqual(wrapper.count(fragment), 1)
        self.assertEqual(manifest['releaseMetadata']['bytes'], len(fragment))
        self.assertIn(b'clear_free(page, buddy_offset, order);', fragment)
        self.assertIn(b'offset = offset.min(buddy_offset);', fragment)
        self.assertTrue(fragment.endswith(b'            set_free(page, offset, order);\n'))
        self.assertNotIn(b'page_base', wrapper)
        self.assertNotIn(b'live_spans', wrapper)
        self.assertNotIn(b'rebin_page', wrapper)

    def test_coalesce_truncation_and_unknown_fragment_are_rejected(self):
        source = SOURCE.read_bytes()
        truncated = source.replace(b'            set_free(page, offset, order);\n', b'')
        with self.assertRaises(RuntimeError):
            buddy_fragments.stage(truncated, 'coalesce')
        with self.assertRaises(RuntimeError):
            buddy_fragments.stage(source, 'invented')


if __name__ == '__main__':
    unittest.main()
