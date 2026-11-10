"""The alias control must fail at its second mutable permission loan."""
from pathlib import Path
import tempfile
import unittest

import creusot_perm_place as proof


class PermissionAliasDiagnostic(unittest.TestCase):
    def fixture(self, *, exit_code=1, code='E0499', line=3, extra_error=False, leading_warning=False):
        with tempfile.TemporaryDirectory() as directory:
            source = Path(directory) / 'src/lib.rs'
            source.parent.mkdir()
            source.write_text('fn example() {\n    operation[\n        ' + proof.ALIAS_ANCHOR + '\n    ] = 7;\n}\n')
            log = (f'error[{code}]: cannot borrow `*own` as mutable more than once at a time\n'
                   f'  --> src/lib.rs:{line}:17\n'
                   '   | first borrow later used here\n'
                   'error: could not compile `fixture` due to 1 previous error\n')
            if extra_error:
                log += 'error[E0308]: mismatched types\n'
            if leading_warning:
                log = 'warning: unused assignment\n  --> src/lib.rs:1:1\n' + log
            proof.validate_alias_rejection(log, exit_code, source)

    def test_designated_alias_borrow_is_accepted(self):
        self.fixture()

    def test_warning_location_does_not_replace_error_location(self):
        self.fixture(leading_warning=True)

    def test_green_or_wrong_code_is_refused(self):
        with self.assertRaisesRegex(RuntimeError, 'must fail compilation'):
            self.fixture(exit_code=0)
        with self.assertRaisesRegex(RuntimeError, 'overlapping mutable permission loan'):
            self.fixture(code='E0502')

    def test_wrong_location_or_extra_error_is_refused(self):
        with self.assertRaisesRegex(RuntimeError, 'different source location'):
            self.fixture(line=2)
        with self.assertRaisesRegex(RuntimeError, 'unexpected reason'):
            self.fixture(extra_error=True)


if __name__ == '__main__':
    unittest.main()
