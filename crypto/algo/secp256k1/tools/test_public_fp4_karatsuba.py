# SPDX-License-Identifier: Apache-2.0
"""Fault-injection checks for the exact-source Karatsuba proof pass."""
from pathlib import Path
import unittest

from public_fp4_karatsuba import expand


class ExactConvolutionProof(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = (Path(__file__).resolve().parents[1] /
                      'vendor/k256/src/arithmetic/prepared/simd4/field.rs').read_text()

    def test_current_source_has_exact_coefficient_and_signed_bounds(self):
        _, receipt = expand(self.source)
        self.assertTrue(receipt['all19_convolution_coefficients_exact'])
        self.assertEqual(receipt['source_limb_products'], 75)
        self.assertTrue(receipt['all_signed_sums_fit_i64'])
        self.assertTrue(receipt['all_cross_subtractions_exact_nonnegative_u64'])

    def test_schoolbook_square_has_exact_coefficients_and_fixed_wrapper(self):
        _, receipt = expand(self.source, square=True)
        self.assertTrue(receipt['all19_convolution_coefficients_exact'])
        self.assertEqual(receipt['source_limb_products'], 55)
        self.assertEqual(receipt['distinct_symmetric_square_products'], 55)
        self.assertEqual(receipt['signed_difference_products'], 0)
        damaged = self.source.replace('self.mul_inner::<true>(self)', 'self.mul_inner::<false>(self)', 1)
        with self.assertRaises(AssertionError):
            expand(damaged, square=True)

    def test_damaged_schoolbook_coefficient_is_rejected(self):
        import re
        damaged = re.sub(r'(if SQUARE\s*\{\s*)a0x2 \* b9', r'\1a0x2 * b8', self.source, count=1)
        self.assertNotEqual(damaged, self.source)
        with self.assertRaises(AssertionError):
            expand(damaged, square=True)

    def test_incorrect_operand_scale_is_rejected(self):
        original = 'let a0x2 = a0.mul_small(2);'
        self.assertIn(original, self.source)
        damaged = self.source.replace(original, 'let a0x2 = a0.mul_small(3);', 1)
        with self.assertRaises(AssertionError):
            expand(damaged, square=True)

    def test_incorrect_differences_and_convolution_sources_are_rejected(self):
        mutations = [
            ('a0.signed_difference(a1)', 'a0.signed_difference(a0)'),
            ('let e0 = a0 * b0;', 'let e0 = a0 * b1;'),
            ('(e4 + o4).sub_signed(v4)', '(e4 + o4).sub_signed(v0)'),
            ('e1 + o0', 'e1 + o1'),
        ]
        for original, damaged in mutations:
            with self.subTest(damaged=damaged):
                self.assertIn(original, self.source)
                with self.assertRaises((AssertionError, KeyError)):
                    expand(self.source.replace(original, damaged, 1))


if __name__ == '__main__':
    unittest.main()
