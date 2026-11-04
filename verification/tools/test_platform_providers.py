"""Guard source-item import and the mandatory platform harness inventory."""
import unittest

import platform_providers as providers


class SourceImports(unittest.TestCase):
    def test_complete_actual_items_are_retained(self):
        text = (providers.SOURCES / 'wasm.rs').read_bytes().decode()
        for signature in ('unsafe impl Backing for WasmBacking',
                          'fn memory_bytes() -> u64',
                          'fn ensure_memory(bytes: u64) -> Result<()>'):
            selected = providers.item(text, signature)
            self.assertIn(selected.encode(), (providers.SOURCES / 'wasm.rs').read_bytes())
            self.assertTrue(selected.endswith('}'))
        self.assertIn('core::ptr::write_bytes', providers.item(text, 'unsafe impl Backing for WasmBacking'))

    def test_duplicate_or_incomplete_items_are_rejected(self):
        for text in ('fn f() {} fn f() {}', 'fn f() {'):
            with self.assertRaises(RuntimeError):
                providers.item(text, 'fn f()')

    def test_harness_membership_is_exact(self):
        self.assertEqual(len(providers.EXPECTED['platform']), 8)
        self.assertEqual(providers.EXPECTED['platform-negative'],
                         {'proofs::negative_success_need_not_grow'})


if __name__ == '__main__':
    unittest.main()
