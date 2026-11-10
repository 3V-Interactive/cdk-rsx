"""Unchecked ordinary oracle bodies may only identify checked erasure targets."""
import unittest
from types import SimpleNamespace
from unittest.mock import patch

import creusot


class OracleTargets(unittest.TestCase):
    def test_current_proofs_and_explicit_erasure_paths_are_allowed(self):
        creusot.audit_proof()
        creusot.audit_oracle_calls('''
            #[erasure(super::super::count_model::bit_count)]
            fn bit_count_checked() {}
            #[erasure(super::super::count_model::ceil32_model)]
            fn ceil32_model_checked() {}
        ''')

    def test_calls_and_import_aliases_fail_the_actual_source_audit(self):
        cases = (
            'fn bad() { bit_count(0); }',
            'fn bad() { ceil32_model(0); }',
            'fn bad() { super::super::count_model::bit_count(0); }',
            'use super::super::count_model::bit_count as hidden; fn bad() { hidden(0); }',
            'use super::super::count_model as hidden; fn bad() { hidden::ceil32_model(0); }',
            'use super::super::count_model::*; fn bad() { bit_count(0); }',
            'fn bad() { let hidden = super::super::count_model::bit_count; hidden(0); }',
        )
        for code in cases:
            with self.subTest(code=code):
                injected = SimpleNamespace(read_text=lambda: code)
                with patch.object(creusot, 'PROOF_FILES', (*creusot.PROOF_FILES, injected)):
                    with self.assertRaisesRegex(RuntimeError, 'unchecked oracle|Unchecked oracle'):
                        creusot.audit_proof()


if __name__ == '__main__':
    unittest.main()
