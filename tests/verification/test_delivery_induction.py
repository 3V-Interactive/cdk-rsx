"""Admission and report checks for the inductive Order model."""
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import delivery_induction as model


class DeliveryInduction(unittest.TestCase):
    def test_imports_original_protocol_and_runs_all_controls(self):
        files, _ = model.audit_source()
        self.assertTrue(set(model.pilot.inputs()) <= set(model.inputs()))
        self.assertIn(b'EXTENDS Order', files['DeliveryInduction.tla'])
        cases = {name: (cfg, fail) for name, cfg, fail in model.cases(files)}
        self.assertEqual(len(cases), 13)
        self.assertEqual(cases['Overtake'][1], 'RequestOrder')
        self.assertEqual({name for name, (_, fail) in cases.items() if not fail},
                         {'Base', 'Step', 'Reachable'})
        self.assertEqual({name for name, (_, fail) in cases.items() if name == fail},
                         {'NeverRecoveredShipment'})
        self.assertIn('SPECIFICATION OrderSpec', cases['Reachable'][0])
        self.assertEqual(cases['LostUncertainty'][0].replace('"BlindRetry"', '"None"'),
                         cases['Step'][0])
        for name, failure in model.pilot.MUTANTS.items():
            cfg, expected = cases[name]
            self.assertEqual(expected, failure)
            self.assertIn('SPECIFICATION OrderSpec', cfg)
            self.assertIn(f'Bug = "{name}"', cfg)

    def test_refuse_new_pilot_and_unreviewed_or_weakened_proof(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            for name in model.FILES:
                (root / name).write_bytes((model.PROOFS / name).read_bytes())
            proof = root / 'Step.cfg'
            pin = root / 'pins.toml'
            pin.write_bytes(model.MANIFEST.read_bytes())
            with patch.object(model, 'PROOFS', root), patch.object(model, 'MANIFEST', pin):
                model.audit_source()
                with patch.object(model.pilot, 'MANIFEST', proof):
                    with self.assertRaisesRegex(ValueError, 'changed pilot'):
                        model.audit_source()
                original = model.digest(proof.read_bytes())
                proof.write_text(proof.read_text().replace('Closed', ''))
                with self.assertRaisesRegex(ValueError, 'Unreviewed'):
                    model.audit_source()
                pin.write_text(pin.read_text().replace(original, model.digest(proof.read_bytes())))
                with self.assertRaisesRegex(ValueError, 'obligations'):
                    model.audit_source()

    def test_no_unpinned_execution(self):
        with tempfile.TemporaryDirectory() as d, patch.object(model.subprocess, 'run') as run:
            with self.assertRaisesRegex(ValueError, 'digest mismatch'):
                model.run(Path(__file__), Path(d) / 'new')
            run.assert_not_called()

    def test_census_checks_initial_and_final_states_generation_and_depth(self):
        self.assertEqual(model.PRESTATES, 576)
        for name, (initial, generated, distinct, depth) in model.CENSUS.items():
            ok = (f'Finished computing initial states: {initial} distinct states generated at time\n'
                  'Model checking completed. No error has been found.\n'
                  f'{generated} states generated, {distinct} distinct states found, 0 states left on queue.\n'
                  f'The depth of the complete state graph search is {depth}.\nFinished in 01s\n')
            self.assertEqual(model.validate(name, None, 0, ok)['initialStates'], initial)
            for change in (f'{initial} distinct states generated', f'{distinct} distinct states found',
                           f'{generated} states generated', '0 states left', f'{depth}.', 'Finished in '):
                with self.subTest(case=name, change=change), self.assertRaises(ValueError):
                    model.validate(name, None, 0, ok.replace(change, '9' + change[1:]))
            with self.assertRaises(ValueError):
                model.validate(name, None, 0, ok + 'Error: extra\n')

    def test_induction_control_requires_designated_prestate(self):
        bad = ('Error: Invariant EffectPreserved is violated by the initial state:\n'
               '/\\ call = c\n/\\ tx = t\n/\\ task = r\n/\\ recovery = "none"\n'
               '/\\ rx = [queued |-> TRUE]\n/\\ shipped = FALSE\n/\\ effects = 1\nFinished in 01s\n')
        model.validate('WeakReceipt', 'EffectPreserved', 12, bad)
        for marker in ('EffectPreserved', 'shipped', 'queued |-> TRUE', 'effects = 1', 'Finished in'):
            with self.subTest(marker=marker), self.assertRaises(ValueError):
                model.validate('WeakReceipt', 'EffectPreserved', 12, bad.replace(marker, ''))

    def test_witness_requires_recovery_and_shipment(self):
        witness = (f'Error: Invariant {model.WITNESS} is violated.\n'
                   'Error: The behavior up to this point is:\n'
                   'State 1: <Initial predicate>\nState 2: <OrderNext line 16>\n'
                   'recovery = "cleaned"\nuncertain |-> TRUE\nState 3: <Ship line 11>\n'
                   'recovery = "replayed"\npending |-> FALSE\nresolved |-> TRUE\n'
                   'shipped = TRUE\neffects = 1\n17 states generated, 9 distinct states found, '
                   '3 states left on queue.\n')
        model.validate(model.WITNESS, model.WITNESS, 12, witness)
        for marker in ('cleaned', 'uncertain', 'resolved', 'shipped', 'effects', 'replayed'):
            with self.subTest(marker=marker), self.assertRaises(ValueError):
                model.validate(model.WITNESS, model.WITNESS, 12, witness.replace(marker, ''))


if __name__ == '__main__':
    unittest.main()
