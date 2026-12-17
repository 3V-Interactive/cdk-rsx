"""Admission checks for the CLI's bid-backing counterexample."""
from pathlib import Path
import shutil
import tempfile
import unittest
from unittest.mock import patch

import checks
import dex_bids as bids


class BidChecks(unittest.TestCase):
    def test_registered_audit_covers_every_design_input(self):
        audit = checks.audit('dex-bids')
        self.assertEqual(audit['componentGuard'], 'dex_bids.audit_source')
        with tempfile.TemporaryDirectory() as temp:
            copy = Path(temp) / 'design'
            shutil.copytree(bids.PROOFS, copy)
            with patch.object(bids, 'PROOFS', copy):
                bids.audit_source()
                for path in copy.iterdir():
                    original = path.read_bytes()
                    with self.subTest(path=path.name):
                        path.write_bytes(original + b' ')
                        with self.assertRaisesRegex(ValueError, 'Unreviewed bid input'):
                            bids.audit_source()
                    path.write_bytes(original)
                (copy / 'Extra.tla').touch()
                with self.assertRaisesRegex(ValueError, 'inventory'):
                    bids.audit_source()

    def test_only_the_expected_complete_refutation_counts(self):
        witness = ''.join(f'State {i}: <Next>\nheld = {i}\n\n' for i in range(1, 5))
        log = ('Error: Invariant Backed is violated.\nError: The behavior up to this point is:\n'
               + witness + 'Finished in 1s\n')
        failure = dict(invariant='Backed', initial=False, actions=['Next'] * 3, log='Safety.log')
        report = dict(status='refuted', results=[], counterexample=failure)
        bids.check_backing_failure(1, report, log, witness)
        for code, result, text in (
            (0, report, log), (2, report, log), (1, dict(report, status='bounded'), log),
            (1, dict(report, counterexample=dict(failure, invariant='PrivateOnly')), log),
            (1, dict(report, counterexample=dict(failure, actions=['Next'])), log),
            (1, report, log.replace('held = 4', 'held = 2')),
            (1, report, log.replace('Backed', 'PrivateOnly')),
            (1, report, log + 'Error: unrelated failure\n'),
            (1, report, log.split('Finished in')[0]),
        ):
            with self.subTest(code=code, report=result, text=text), self.assertRaises(ValueError):
                bids.check_backing_failure(code, result, text, witness)
