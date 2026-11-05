import copy
from pathlib import Path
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


class IterationCoverTests(unittest.TestCase):
    def report(self):
        return {'verification_results': {'results': [
            {'harness_id': 'transient::proofs::' + name, 'checks': [
                {'category': 'cover', 'description': label, 'status': 'Satisfied'} for label in labels]}
            for name, labels in buddy_induction.COVERS.items()]}}

    def test_exact_membership_passes(self):
        buddy_induction.check_covers(self.report(), 'buddy-iteration')

    def test_deleted_cover_rejects_even_if_remaining_covers_pass(self):
        value = self.report()
        value['verification_results']['results'][0]['checks'].pop()
        with self.assertRaises(RuntimeError):
            buddy_induction.check_covers(value, 'buddy-iteration')

    def test_duplicate_and_renamed_covers_reject(self):
        for duplicate in (False, True):
            value = self.report()
            checks = value['verification_results']['results'][0]['checks']
            if duplicate:
                checks.append(copy.deepcopy(checks[0]))
            else:
                checks[0]['description'] = 'different witness'
            with self.assertRaises(RuntimeError):
                buddy_induction.check_covers(value, 'buddy-iteration')


if __name__ == '__main__':
    unittest.main()
