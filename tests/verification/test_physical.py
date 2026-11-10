"""Fail-closed source-selection checks; no verifier launch or tool installation."""
import unittest

import physical


READ = '    fn read(&self, offset: usize) -> u64 {\n        unsafe { ptr::read_unaligned(self.backing.control_ptr().add(offset).cast::<u64>()) }\n    }'
WRITE = '    fn write(&mut self, offset: usize, value: u64) {\n        unsafe {\n            ptr::write_unaligned(self.backing.control_ptr().add(offset).cast::<u64>(), value);\n        }\n    }'


class SourceSelectionTests(unittest.TestCase):
    def test_complete_items_preserve_all_bytes(self):
        source = 'impl Fixture {\n' + READ + '\n\n' + WRITE + '\n}\n'
        self.assertEqual(physical.raw_methods(source), READ + '\n' + WRITE)

    def test_actual_source_complete_items(self):
        source = physical.PRODUCT.read_text()
        selected = physical.raw_methods(source)
        self.assertEqual(selected, READ + '\n' + WRITE)

    def test_missing_item_is_rejected(self):
        with self.assertRaisesRegex(RuntimeError, 'not unique'):
            physical.raw_methods(READ)

    def test_duplicate_item_is_rejected(self):
        with self.assertRaisesRegex(RuntimeError, 'not unique'):
            physical.raw_methods(READ + READ + WRITE)

    def test_unterminated_item_is_rejected(self):
        with self.assertRaisesRegex(RuntimeError, 'Unterminated'):
            physical.raw_methods(READ + WRITE[:-1])

    def test_changed_signature_is_rejected(self):
        with self.assertRaisesRegex(RuntimeError, 'not unique'):
            physical.raw_methods(READ.replace('offset: usize', 'position: usize') + WRITE)

    def test_string_syntax_requires_review(self):
        with self.assertRaisesRegex(RuntimeError, 'parser update'):
            physical.raw_methods(READ.replace('unsafe {', 'unsafe { let _ = "word";') + WRITE)

    def test_comment_syntax_requires_review(self):
        with self.assertRaisesRegex(RuntimeError, 'parser update'):
            physical.raw_methods(READ.replace('unsafe {', 'unsafe { /* reviewed? */') + WRITE)

    def test_anchor_must_end_at_brace(self):
        with self.assertRaisesRegex(RuntimeError, 'opening brace'):
            physical.source_item(READ, '    fn read')


if __name__ == '__main__':
    unittest.main()
