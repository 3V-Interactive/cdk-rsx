"""Checked bodies must not bypass the qualified Ghost/memory-effect callees."""
import unittest
from pathlib import Path
import tempfile
from unittest.mock import patch

import allocator_refinement as subject


class VerifiedCalleeAudit(unittest.TestCase):
    def test_all_separately_staged_originals_are_rejected(self):
        for body in (
            'unsafe { super::clear_free(page, 512, 1); }',
            'let count = super::coverage::free_count(words, cell);',
            'let operation = super::clear_free; unsafe { operation(page, 512, 1); }',
            'let operation = super::coverage::free_count; operation(words, cell);',
            'unsafe { super::proof_release_metadata(page, offset, order); }',
            'unsafe { (super::set_free)(page, offset, order); }',
            '#[erasure(super::set_free)] unsafe fn same_line() { super::clear_free(page, offset, order); }',
        ):
            with self.subTest(body=body), self.assertRaisesRegex(RuntimeError, 'Original trusted target referenced'):
                subject.audit_checked_source('fn checked() { ' + body + ' }')

    def test_exact_erasure_attribute_is_not_a_runtime_call(self):
        subject.audit_checked_source('#[erasure(super::clear_free)]\nfn checked() { clear::clear_free_import(page, offset, order, own); }')

    def test_checked_and_qualified_names_remain_allowed(self):
        subject.audit_checked_source('fn checked() { tree_index_proof(offset, order); set_free_proof(page, offset, order, own); }')

    def test_proof_cannot_add_a_trusted_helper(self):
        for body in ('#[trusted]\nfn unchecked() {}', '#[\ntrusted\n] fn unchecked() {}',
                     '#[cfg_attr(proof, creusot::trusted)] fn unchecked() {}',
                     'fn unchecked() { Ghost /*same operation*/ :: conjure(); }'):
            with self.subTest(body=body), self.assertRaisesRegex(RuntimeError, 'unchecked assumption'):
                subject.audit_checked_source(body)

    def test_appended_raw_helper_is_rejected_before_staging_or_reports(self):
        for body in ('super::clear_free(page, offset, order);',
                     'super::coverage::free_count(words, cell);'):
            with self.subTest(body=body), tempfile.TemporaryDirectory() as directory:
                root = Path(directory)
                proof = root / 'buddy.rs'
                proof.write_text(subject.PROOF.read_text() + '\nunsafe fn bypass() { ' + body + ' }\n')
                with patch.object(subject, 'PROOF', proof), self.assertRaisesRegex(RuntimeError, 'Original trusted target referenced'):
                    subject.stage(root / 'prospective-green-output', None)
                self.assertFalse((root / 'prospective-green-output').exists())


if __name__ == '__main__':
    unittest.main()
