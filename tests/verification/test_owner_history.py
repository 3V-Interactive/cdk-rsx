"""Admission tests for the shipped collection history checks. No solver runs."""
from copy import deepcopy
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import induct
import owner_history as history


class OwnerHistory(unittest.TestCase):
    def test_pins_and_runner_closure(self):
        history.audit_source()
        inventory = history.snapshot()
        for filename, digest in history.FILES.items():
            self.assertEqual(inventory[f'proofs/owner-collections/{filename}'], digest)
            with self.subTest(filename=filename), patch.dict(history.FILES, {filename: 'other'}):
                with self.assertRaisesRegex(ValueError, 'Unreviewed history input'):
                    history.audit_source()
        for tool in ('owner_history', 'owner_collections', 'app_kit', 'induct', 'tlc_result'):
            self.assertIn(f'tools/{tool}.py', inventory)

    def test_checks_every_induction_obligation_and_reachable_path(self):
        for name, proof in history.PROOFS.items():
            obligations = [(label, answer) for label, answer, _ in
                           induct.obligations(induct.cover_goals(proof.covers), proof.composition)]
            obligations.extend((f'path:{path}', 'sat') for path in proof.composition.paths)
            self.assertEqual(len(obligations), {'point': 10, 'ledger': 18}[name])
            self.assertIn(('enabled', 'sat'), obligations)
            self.assertIn(('inputCoverage', 'unsat'), obligations)
            self.assertEqual(('expectedSuccessor', 'unsat') in obligations, name == 'ledger')
            self.assertEqual([len(path.split(',')) for path in proof.composition.paths],
                             {'point': [11], 'ledger': [5, 3]}[name])
            results = [dict(name=label, actual=answer, expected=answer, passed=True, witness={})
                       for label, answer in obligations]
            inputs = [dict(sha256=history.FILES[file]) for file in proof.files]
            report = dict(status='inductive', importable=False, solver={}, target='portable',
                          inputs=inputs, results=results)

            def validate(candidate):
                history.validate(candidate, proof, {}, 'portable')

            validate(report)
            for change in (dict(status='error'), dict(importable=True), dict(solver={'changed': True}),
                           dict(target='ic'), dict(inputs=inputs[::-1]), dict(results=results[1:]),
                           dict(results=results + results[-1:]), dict(results=results[::-1])):
                with self.assertRaises(ValueError):
                    validate({**report, **change})
            for index in range(len(results)):
                altered = deepcopy(report)
                row = altered['results'][index]
                if row['actual'] == 'sat':
                    row.pop('witness')
                else:
                    row['actual'] = 'unknown'
                with self.subTest(index=index), self.assertRaises(ValueError):
                    validate(altered)

    def test_omitted_transfer_must_only_refute_input_coverage(self):
        proof = history.PROOFS['ledger']
        obligations = [(label, answer) for label, answer, _ in
                       induct.obligations(induct.cover_goals(proof.covers), proof.composition)]
        obligations.extend((f'path:{path}', 'sat') for path in proof.composition.paths)
        inputs = [dict(sha256=history.FILES[file]) for file in proof.files]
        inputs[-1]['sha256'] = 'edited'
        report = dict(status='refuted', importable=False, solver={}, target='ic', inputs=inputs,
                      results=[dict(name=label, actual=answer, expected=answer, passed=True, witness={})
                               for label, answer in obligations])
        row = next(item for item in report['results'] if item['name'] == 'inputCoverage')
        row.update(passed=False, actual='sat', counterexample={})

        def validate(candidate):
            history.validate(candidate, proof, {}, 'ic', omitted='edited')

        validate(report)
        for label in ('inputCoverage', 'preservation', 'enabled', 'expectedSuccessor'):
            bad = deepcopy(report)
            next(item for item in bad['results'] if item['name'] == label)['actual'] = 'unknown'
            with self.subTest(name=label), self.assertRaises(ValueError):
                validate(bad)
        row.pop('counterexample')
        with self.assertRaises(ValueError):
            validate(report)

    def test_controls_share_the_same_path_and_only_refute_the_final_claim(self):
        self.assertEqual(len(history.CONTROLS), 9)
        with tempfile.TemporaryDirectory() as name:
            for label, fault in history.CONTROLS.items():
                with self.subTest(label=label), patch.object(induct, 'check', side_effect=[
                        dict(actual='unsat'), dict(actual='sat', counterexample={})]) as check:
                    history.control(Path(name) / label, {}, fault)
                    original, changed = [call.args for call in check.call_args_list]
                    self.assertNotEqual(original[2], changed[2])
                    self.assertEqual(original[4:], changed[4:])
                    declarations, terms, names = induct.path_query(fault.path)
                    self.assertTrue(original[2].endswith(declarations))
                    self.assertEqual(original[4:6], (fault.claim, 'unsat'))
                    self.assertEqual(original[7], names)
                    terms.extend(f'(Invariant {pre})' for pre in names[:-1:2])
                    args = names[-1:] if fault.claim == 'Invariant' else names[-3:]
                    terms.append(f'({induct.NEGATE} ({fault.claim} {" ".join(args)}))')
                    self.assertEqual(original[6], terms)

    def test_invalid_or_inconclusive_control_refused(self):
        fault = history.CONTROLS['neighbor']
        proof = history.PROOFS[fault.proof]
        for old in ('missing', 'OCEmpty', fault.new):
            with self.assertRaisesRegex(ValueError, 'Ambiguous history mutation'):
                history.definitions(proof, fault._replace(old=old))
        for before, after in [('sat', 'sat'), ('unsat', 'unsat'), ('unsat', 'unknown'), ('unsat', 'sat')]:
            with tempfile.TemporaryDirectory() as name, patch.object(induct, 'check', side_effect=[
                    dict(actual=before), dict(actual=after)]), self.assertRaisesRegex(ValueError, 'altered'):
                history.control(Path(name) / 'failure', {}, fault)

    def test_refuses_stale_output_directory(self):
        with tempfile.TemporaryDirectory() as name:
            path = Path(name) / 'summary.json'
            path.write_text('stale')
            with self.assertRaises(FileExistsError):
                history.run(path.parent)
            self.assertEqual(path.read_text(), 'stale')
