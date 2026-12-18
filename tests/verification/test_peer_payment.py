"""Admission checks for optional settlement examples. No solver invocation."""
from copy import deepcopy
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import peer_payment as payment


class PeerPayment(unittest.TestCase):
    def test_examples_are_optional_and_both_libraries_are_reviewed(self):
        inventory = payment.audit_source()
        for path in (payment.PAIRED, payment.PAIRED.with_suffix('.cfg'), payment.CATALOG,
                     payment.RECOVERY, payment.LEDGER):
            self.assertEqual(inventory[path], payment.digest(path.read_bytes()))
        for key in ('PAIRED_WITNESSES', 'PAIRED_FAULTS'):
            with self.subTest(key=key), patch.object(payment, key, ()), self.assertRaisesRegex(
                    ValueError, 'witnesses or controls'):
                payment.audit_source()
        with tempfile.TemporaryDirectory() as tmp:
            empty = Path(tmp) / 'standards.toml'
            empty.write_text('[icrc]\nexamples = []\n')
            with patch.object(payment, 'CATALOG', empty), self.assertRaisesRegex(ValueError, 'Missing optional'):
                payment.audit_source()

    def test_mutation_needs_the_expected_trace_and_its_own_model_and_config(self):
        fault = 'ReuseIndex'
        model = payment.PAIRED
        settings = model.with_suffix('.cfg').read_bytes().replace(b'"None"', b'"ReuseIndex"')
        actions = ['Transfer', 'Handle', 'Transfer', 'Handle']
        report = dict(module=model.stem, target='ic', standards=['icrc'], status='refuted',
                      importable=False, sourceSha256={model.name: payment.digest(model.read_bytes())},
                      configSha256=payment.digest(settings),
                      counterexample=dict(invariant='UniqueReceipt', initial=False,
                                          actions=actions, log='Safety.log'))
        transcript = ('Error: Invariant UniqueReceipt is violated.\n'
                      'Error: The behavior up to this point is:\n'
                      'State 1: <Initial predicate>\n'
                      + ''.join(f'State {i}: <{a}>\n' for i, a in enumerate(actions, 2))
                      + '5 states generated, 5 distinct states found, 0 states left on queue.\n'
                      'Finished in 00s\n')
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp)

            def verify(summary=report, log=transcript, code=1):
                (path / 'summary.json').write_text(json.dumps(summary))
                (path / 'Safety.log').write_text(log)
                payment.check_fault(model, fault, settings, path, code)

            verify()
            for field, value in [('status', 'bounded'), ('module', 'Checkout'), ('importable', True),
                                 ('target', 'portable'), ('standards', []), ('configSha256', 'stale'),
                                 ('sourceSha256', {model.name: 'stale'})]:
                with self.subTest(field=field), self.assertRaises(ValueError):
                    verify({**report, field: value})
            for code in (0, 2, -9):
                with self.subTest(code=code), self.assertRaises(ValueError):
                    verify(code=code)
            for log in ('Error: timeout\n', transcript.replace('UniqueReceipt', 'ExactReceipt'),
                        transcript.replace('Finished in 00s', ''), transcript.replace('Handle', 'Other')):
                with self.subTest(log=log), self.assertRaises(ValueError):
                    verify(log=log)
            short = deepcopy(report)
            short['counterexample']['actions'].pop()
            with self.assertRaises(ValueError):
                verify(short, transcript.replace('State 5: <Handle>\n', ''))
