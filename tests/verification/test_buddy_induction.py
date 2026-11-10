import unittest

import buddy_induction


class IterationSourceTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = (buddy_induction.kani.PLATFORM / 'transient.rs').read_bytes()

    def test_body_is_exactly_inside_actual_release_loop(self):
        wrapper, manifest = buddy_induction.stage(self.source)
        loop = self.source.split(b'            while order + 1 < ORDERS {\n')[1]
        body = loop.split(b'            }\n            set_free(page, offset, order);')[0]
        self.assertIn(body, wrapper)
        self.assertEqual(manifest['bytes'], len(body))
        self.assertNotIn(b'set_free(page, offset, order)', wrapper)
        self.assertIn(b'break;', wrapper)

    def test_changed_loop_guard_rejects(self):
        with self.assertRaises(RuntimeError):
            buddy_induction.stage(self.source.replace(b'while order + 1 < ORDERS {', b'while order < ORDERS {'))

    def test_changed_accounting_boundary_rejects(self):
        with self.assertRaises(RuntimeError):
            buddy_induction.stage(self.source.replace(b'                order += 1;\n', b'                order += 0;\n'))

    def test_duplicate_source_anchor_rejects(self):
        with self.assertRaises(RuntimeError):
            buddy_induction.stage(self.source + b'    unsafe fn release_span(')

    def test_inserted_executable_statement_is_not_dropped(self):
        old, manifest = buddy_induction.stage(self.source)
        changed = self.source.replace(b'                order += 1;\n',
                                     b'                order += 1;\n                offset = 0;\n')
        # The added statement changes the required final boundary and fails closed.
        with self.assertRaises(RuntimeError):
            buddy_induction.stage(changed)

    def test_interior_instruction_is_retained_and_rehashed(self):
        _, old = buddy_induction.stage(self.source)
        changed = self.source.replace(b'                clear_free(page, buddy_offset, order);',
                                     b'                clear_free(page, buddy_offset, order);\n                offset = 0;')
        wrapper, new = buddy_induction.stage(changed)
        self.assertIn(b'offset = 0;', wrapper)
        self.assertNotEqual(old['sha256'], new['sha256'])



if __name__ == '__main__':
    unittest.main()
