"""Native reachability qualification keeps the actual Pool and clean checkout in scope."""
from contextlib import ExitStack, redirect_stdout
import io
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import claim_completeness_native as suite


class ClaimNativeQualification(unittest.TestCase):
    def setUp(self):
        self.stack = ExitStack()
        self.addCleanup(self.stack.close)
        directory = self.stack.enter_context(tempfile.TemporaryDirectory())
        self.stack.enter_context(patch.object(suite.creusot, 'TEMP', Path(directory)))
        self.checkout = self.stack.enter_context(patch.object(suite.run_receipt, 'checkout',
            return_value={'factory': 'factory', 'sdk': 'sdk', 'factory_status': '', 'sdk_status': ''}))
        self.snapshot = self.stack.enter_context(patch.object(suite.native_witness, 'snapshot', return_value={'source': 'hash'}))
        self.qualify = self.stack.enter_context(patch.object(suite.native_witness, 'qualify', return_value={'ticket': 'native'}))
        self.verify = self.stack.enter_context(patch.object(suite.native_witness, 'verify'))
        self.stack.enter_context(redirect_stdout(io.StringIO()))

    def test_actual_pool_and_all_qualification_helpers_are_source_inputs(self):
        suite.run()
        paths = self.snapshot.call_args.args[0]
        self.assertIn(suite.creusot.PRODUCT, paths)
        self.assertIn(suite.FIXTURE, paths)
        self.assertIn(Path(suite.__file__), paths)
        self.assertIn(Path(suite.run_receipt.__file__), paths)
        self.assertTrue(set(suite.native_witness.INPUTS) <= set(paths))
        output, witnesses, actual_paths, sources = self.qualify.call_args.args
        self.assertEqual(witnesses, ((suite.FIXTURE, suite.SENTINEL),))
        self.assertEqual(actual_paths, paths)
        self.assertEqual(sources, {'source': 'hash'})
        self.verify.assert_called_once_with({'ticket': 'native'}, witnesses, paths, sources)
        self.assertEqual(self.checkout.call_count, 2)

    def test_dirty_checkout_is_refused_before_compilation(self):
        self.checkout.side_effect = RuntimeError('Factory must be clean')
        with self.assertRaisesRegex(RuntimeError, 'Factory must be clean'):
            suite.run()
        self.qualify.assert_not_called()
        self.verify.assert_not_called()

    def test_checkout_change_after_native_run_is_refused(self):
        self.checkout.side_effect = ({'factory': 'before'}, {'factory': 'after'})
        with self.assertRaisesRegex(RuntimeError, 'checkout changed'):
            suite.run()
        self.qualify.assert_called_once()
        self.verify.assert_not_called()

    def test_failed_native_qualification_cannot_be_reported_as_success(self):
        self.qualify.side_effect = RuntimeError('Native witness failed')
        with self.assertRaisesRegex(RuntimeError, 'Native witness failed'):
            suite.run()
        self.verify.assert_not_called()


if __name__ == '__main__':
    unittest.main()
