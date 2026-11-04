"""Rustc warning summaries must not hide unrelated negative-control failures."""
import unittest
import creusot


class CompilerSummaries(unittest.TestCase):
    def test_one_error_with_optional_warnings(self):
        line = 'error: could not compile `page-pool-creusot` (lib) due to 1 previous error'
        for suffix in ('', '; 1 warning emitted', '; 4 warnings emitted'):
            with self.subTest(suffix=suffix):
                self.assertTrue(creusot.one_error_compiler_summary(line + suffix))

    def test_unrelated_errors_remain_rejected(self):
        for line in (
            'error: unrelated compiler failure',
            'error: could not compile `x` due to 2 previous errors',
            'error: could not compile `x` due to 1 previous error; 0 warnings emitted',
            'error: could not compile `x` due to 1 previous error; another error',
            'error: could not compile `x` due to 1 previous error\nerror: unrelated',
        ):
            with self.subTest(line=line):
                self.assertFalse(creusot.one_error_compiler_summary(line))


if __name__ == '__main__':
    unittest.main()
