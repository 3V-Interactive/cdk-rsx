"""Admission controls for the downstream ledger model. No Java installation required."""
from pathlib import Path
import shutil
import tempfile
import unittest
from unittest.mock import patch

import icrc_ledger as ledger

SUCCESS = """Model checking completed. No error has been found.
467 states generated, 255 distinct states found, 0 states left on queue.
The depth of the complete state graph search is 4.
Finished in 00s
"""

WRONG_INDEX = """Error: Invariant Dedup is violated.
Error: The behavior up to this point is:
State 1: <Initial predicate>
State 2: <Submit line 1>
State 3: <Submit line 1>
24 states generated, 22 distinct states found, 15 states left on queue.
Finished in 00s
"""


class Ledger(unittest.TestCase):
    def test_inventory_and_cases(self):
        with patch.object(ledger.subprocess, 'run') as invoke:
            modules, cfg, pin, tools = ledger.audit_source()
            invoke.assert_not_called()
        self.assertEqual(set(modules), {'ICRCLedger.tla', 'LedgerDesk.tla'})
        self.assertRegex(pin, r'^[0-9a-f]{64}$')
        self.assertEqual(set(tools), {'icrc_ledger.py', 'icrc_ledger.toml',
                                      'app_kit.py', 'async_delivery.py', 'tlc_result.py'})
        rows = list(ledger.cases(cfg))
        self.assertEqual((len(ledger.WITNESSES), len(ledger.FAULTS), len(rows)), (12, 12, 25))
        self.assertEqual(len({settings for _, settings, _, _ in rows}), len(rows))
        for name, settings, target, _ in rows:
            if name in ledger.FAULTS:
                self.assertIn(f'Fault = "{name}"', settings)
                self.assertIn(target, ledger.INVARIANTS)
            elif name in ledger.WITNESSES:
                self.assertEqual(target, name)
                self.assertEqual(settings, cfg + name + '\n')

    def test_rejects_stale_library_or_unlisted_module(self):
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / 'ledger'
            shutil.copytree(ledger.PROOFS, path)
            with patch.object(ledger, 'PROOFS', path):
                extra = path / 'Surprise.tla'
                extra.touch()
                with self.assertRaisesRegex(ValueError, 'inventory'):
                    ledger.audit_source()
                extra.unlink()
                (path / 'ICRCLedger.tla').write_text('changed')
                with self.assertRaisesRegex(ValueError, 'Unreviewed'):
                    ledger.audit_source()

    def test_missing_account_requires_the_specific_domain_assertion(self):
        self.assertEqual(set(ledger.MISSING_ACCOUNTS), {'MissingPayee', 'MissingSpender', 'MissingPullPayee'})
        for name in ledger.MISSING_ACCOUNTS:
            log = (f'Error: Evaluating assumption line 4, col 8 to line 4, col 106 of module {name} failed.\n'
                   'The first argument of Assert evaluated to FALSE; the second argument was:\n'
                   '"ICRCLedger requires every account in the initial balances"\nFinished in 00s\n')
            ledger.check_domain_error(name, 10, log)
            for code, text in [(0, SUCCESS), (0, log), (10, log.replace(name, 'AnotherCase')),
                               (10, log.replace('ICRCLedger', 'Other')), (10, log + 'Error: broken\n'),
                               (10, log + 'Computing initial states...')]:
                with self.subTest(case=name, code=code, log=text), self.assertRaises(ValueError):
                    ledger.check_domain_error(name, code, text)

    def test_rejects_different_state_space_or_incomplete_search(self):
        self.assertEqual(ledger.check('Safety', None, 0, 0, SUCCESS)['outcome'], 'bounded')
        for original, change in [('255', '254'), ('467', '466'), ('0 states', '1 states'),
                                 ('Finished in', 'stopped')]:
            with self.subTest(original=original), self.assertRaises(ValueError):
                ledger.check('Safety', None, 0, 0, SUCCESS.replace(original, change))

    def test_fault_requires_the_exact_violation_and_schedule(self):
        self.assertEqual(ledger.check('WrongIndex', 'Dedup', 2, 12, WRONG_INDEX)['outcome'], 'control')
        for code, text in [(0, WRONG_INDEX), (12, WRONG_INDEX.replace('Dedup', 'Receipt')),
                           (12, WRONG_INDEX.replace('Submit', 'Pause')),
                           (12, WRONG_INDEX.replace('State 3: <Submit line 1>\n', ''))]:
            with self.subTest(code=code, text=text), self.assertRaises(ValueError):
                ledger.check('WrongIndex', 'Dedup', 2, code, text)

    def test_wrong_jar_stops_before_execution(self):
        with tempfile.TemporaryDirectory() as temp, patch.object(ledger.app_kit, 'execute') as execute:
            jar, output = Path(temp) / 'jar', Path(temp) / 'run'
            jar.write_bytes(b'wrong')
            with self.assertRaisesRegex(ValueError, 'jar digest'):
                ledger.run(jar, output)
            execute.assert_not_called()
            self.assertFalse(output.exists())
