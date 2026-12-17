"""Admission checks for the finite transaction expiry model."""
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import transaction_expiry as model


def trace(invariant, time, phase, effects):
    prior = min(effects, 1)
    observed = 'TRUE' if prior else 'FALSE'
    return rf'''Error: Invariant {invariant} is violated.
Error: The behavior up to this point is:
State 1: <Initial predicate>
State 2: <{'Receive' if prior else 'Lost'} line 29>
/\ phase = "Unknown"
State 3: <QueueRetry line 32>
/\ now = 1
/\ phase = "Retry"
/\ effects = {prior}
State 4: <Compete line 55>
/\ phase = "Retry"
/\ effects = {prior}
/\ ring = <<"B", "C">>
State 5: <Receive line 38>
/\ now = {time}
/\ effects = {effects}
/\ phase = "{phase}"
/\ refused = {observed}
/\ suppressed = {observed}
/\ ring = <<"B", "C">>
55 states generated, 29 distinct states found, 2 states left on queue.
Finished in 01s
'''


class TransactionExpiry(unittest.TestCase):
    def test_inventory_and_offline_audit_do_not_require_tlc(self):
        self.assertEqual(set(model.inputs()), {model.MODEL, Path(model.tlc.__file__),
                                               model.tlc.RESULTS, model.tlc.MANIFEST, Path(model.__file__)})
        with patch.object(model.subprocess, 'run') as run:
            source, jar_hash = model.audit_source()
            self.assertEqual(source, model.MODEL.read_bytes())
            self.assertRegex(jar_hash, r'^[0-9a-f]{64}$')
            run.assert_not_called()

    def test_runs_full_induction_and_controls_from_real_initial_state(self):
        cases = {name: (cfg, expected) for name, cfg, expected in model.cases()}
        self.assertEqual(set(cases), {'Reachable', 'Step', 'NeverAtExpiry', 'NeverLate',
                                      'NeverLateUnapplied', 'DropLive', 'SkipExpiry'})
        self.assertEqual(cases.pop('Step'), ('INIT Inductive\nNEXT Hold\nCONSTANT Bug = "None"\n'
                                             'INVARIANTS AtMostOnce Closed NoExpiredEffect\n', None))
        for name, (config, expected) in cases.items():
            bug = name if name in ('DropLive', 'SkipExpiry') else 'None'
            prefix = f'INIT Init\nNEXT Next\nCONSTANT Bug = "{bug}"\n'
            if name == 'Reachable':
                self.assertEqual(config, prefix + 'INVARIANTS AtMostOnce Inductive NoExpiredEffect\n')
                self.assertIsNone(expected)
            else:
                self.assertEqual(expected, name if bug == 'None' else 'AtMostOnce')
                self.assertEqual(config, prefix + f'INVARIANT {expected}\n')

    def test_source_and_jar_must_be_pinned_before_execution(self):
        with tempfile.TemporaryDirectory() as temp, patch.object(model.subprocess, 'run') as run:
            root = Path(temp)
            with self.assertRaisesRegex(ValueError, 'digest mismatch'):
                model.run(Path(__file__), root / 'out')
            modified = root / model.MODEL.name
            modified.write_text(model.MODEL.read_text().replace('now < Expires(id)', 'now <= Expires(id)'))
            with patch.object(model, 'MODEL', modified), self.assertRaisesRegex(ValueError, 'Unreviewed'):
                model.run(Path(__file__), root / 'out')
            run.assert_not_called()

    def test_rejects_partial_search_or_missing_candidate_states(self):
        self.assertEqual(model.PRESTATES, 1000)
        for name, (initial, generated, distinct, depth) in model.CENSUS.items():
            ok = (f'Finished computing initial states: {initial} distinct states generated at time\n'
                  'Model checking completed. No error has been found.\n'
                  f'{generated} states generated, {distinct} distinct states found, 0 states left on queue.\n'
                  f'The depth of the complete state graph search is {depth}.\nFinished in 01s\n')
            self.assertEqual(model.validate(name, None, 0, ok)['initialStates'], initial)
            for marker in ('distinct states generated', 'states generated,', 'distinct states found',
                           '0 states left', 'depth of', 'Finished in'):
                with self.subTest(case=name, marker=marker), self.assertRaises(ValueError):
                    model.validate(name, None, 0, ok.replace(marker, ''))

    def test_witness_requires_live_queue_pressure_eviction_and_correct_time(self):
        for name, time, phase in [('NeverAtExpiry', 2, 'AtExpiry'), ('NeverLate', 3, 'Late')]:
            ok = trace(name, time, phase, 1)
            self.assertEqual(model.validate(name, name, 12, ok)['outcome'], 'witness')
            for marker in ('now = 1', 'QueueRetry', 'ring = <<"B", "C">>', 'suppressed', 'refused',
                           'effects = 1', f'now = {time}', f'phase = "{phase}"'):
                with self.subTest(case=name, marker=marker), self.assertRaises(ValueError):
                    model.validate(name, name, 12, ok.replace(marker, '', 1))

    def test_same_late_rejection_without_an_original_effect(self):
        name = 'NeverLateUnapplied'
        ok = trace(name, 3, 'Late', 0)
        self.assertEqual(model.validate(name, name, 12, ok)['outcome'], 'witness')
        for bad in (ok.replace('Lost', 'Receive'), ok.replace('effects = 0', 'effects = 1')):
            with self.assertRaises(ValueError):
                model.validate(name, name, 12, bad)

    def test_mutants_must_duplicate_at_the_designated_time(self):
        for name, time in [('DropLive', 1), ('SkipExpiry', 2)]:
            ok = trace('AtMostOnce', time, 'Unknown', 2)
            self.assertEqual(model.validate(name, 'AtMostOnce', 12, ok)['outcome'], 'counterexample')
            for bad in (ok.replace('effects = 2', 'effects = 1'), ok.replace('AtMostOnce', 'Closed'),
                        trace('AtMostOnce', 3, 'Unknown', 2), ok + 'Error: extra\n'):
                with self.assertRaises(ValueError):
                    model.validate(name, 'AtMostOnce', 12, bad)


if __name__ == '__main__':
    unittest.main()
