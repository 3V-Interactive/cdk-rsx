"""Application-step admission, connected histories and solver controls without a prover."""
import json
from pathlib import Path
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

import induct
import reducer_graph as rg
import step_check as sc


COMPOSITION = induct.Composition(components=('Cash', 'Escrow'), cases=('Reserve', 'Debit'),
                                 guarantees=('Conserved',))
COMMIT = dict(before=[0], action=[1], kind='commit', reply=[], after=[1])
DENIED = dict(before=[0], action=[2], kind='refusal', reply=[3], after=[0])
PAID = dict(before='Open', after='Closed', actions=['(Hold 115)', 'Send'], reply=[],
            projection='balances', operation='pay', cases=['Reserve', 'Debit'])
REFUSED = dict(before='Open', after='Open', actions=[], reply=[3], stutter='insufficient',
               projection='balances', operation='pay')


def select(rows, projections, *, entry='initial', required=(), phase='installed'):
    return sc.select(phase, rows, {sc.key(r): m for r, m in zip(rows, projections, strict=True)},
                     {}, COMPOSITION, [0], entry, required)


class StepTests(unittest.TestCase):
    def test_exact_input_and_joint_predicates_across_hidden_send(self):
        stats, selected, ledger = select([DENIED, COMMIT], [REFUSED, PAID], required=['Debit'])
        self.assertEqual(stats['actions'], 2)
        self.assertEqual(stats['stutters'], {'insufficient': 1})
        self.assertEqual(stats['outcomes'], {'refusal': 1, 'commit': 1})
        self.assertEqual(ledger[1]['index'], 2)
        script = ''.join(sc.assertions(selected, COMPOSITION, [0], 'initial'))
        middle = 'rsxInduct_middle1_0'
        self.assertIn('(Initial Open)', script)
        for state in ('Open', middle, 'Closed'):
            for predicate in ('Cash', 'Escrow', 'Invariant', 'Safety'):
                self.assertIn(f'({predicate} {state})', script)
        self.assertIn(f'(Next Open ( Hold 115 ) {middle})', script)
        self.assertIn(f'(Next {middle} Send Closed)', script)
        self.assertIn(f'(Debit {middle} Send Closed)', script)
        self.assertEqual(script.count('(Conserved '), 2)
        self.assertEqual(script.count('(Next '), 2)

    def test_entry_after_setup_does_not_assert_initial_or_skip_middle_rows(self):
        setup = dict(COMMIT, before=[-1], after=[0])
        skip = dict(exclude='already funded')
        with self.assertRaisesRegex(ValueError, 'setup requires'):
            select([setup, COMMIT], [skip, PAID])
        stats, selected, _ = select([setup, COMMIT], [skip, PAID], entry='invariant')
        self.assertEqual(stats['exclusions'], {'already funded': 1})
        self.assertEqual(stats['first'], 2)
        script = ''.join(sc.assertions(selected, COMPOSITION, [0], 'invariant'))
        self.assertNotIn('(Initial ', script)
        self.assertIn('(Escrow Open)', script)
        with self.assertRaisesRegex(ValueError, 'Gap'):
            select([DENIED, dict(DENIED, action=[3]), COMMIT], [REFUSED, skip, PAID], entry='invariant')
        with self.assertRaisesRegex(ValueError, 'disconnected'):
            select([dict(COMMIT, before=[2])], [PAID], phase='native')

    def test_stutter_refusal_reply_state_splice_and_vacuity(self):
        for mapping, reason in [
            (dict(REFUSED, reply=[4]), 'reply'), (dict(REFUSED, reply=[3.0]), 'reply'),
            (dict(REFUSED, after='Closed'), 'splice'), (dict(REFUSED, stutter=''), 'reason'),
            (dict(exclude=' '), 'exclusion'), (None, 'projection')]:
            with self.subTest(mapping=mapping), self.assertRaisesRegex(ValueError, reason):
                select([DENIED, COMMIT], [mapping, PAID])
        with self.assertRaisesRegex(ValueError, 'splice'):
            select([DENIED, COMMIT], [REFUSED, dict(PAID, before='Other')])
        with self.assertRaisesRegex(ValueError, 'unchanged'):
            select([COMMIT], [dict(REFUSED, reply=[])])
        with self.assertRaisesRegex(ValueError, 'no selected commit'):
            select([DENIED, COMMIT], [REFUSED, dict(exclude='uninteresting')])
        with self.assertRaisesRegex(ValueError, 'required cases'):
            select([COMMIT], [dict(PAID, cases=['Reserve', None])], required=['Debit'])
        with self.assertRaisesRegex(ValueError, 'proved case'):
            select([COMMIT], [dict(PAID, cases=['Reserve', 'Withdraw'])])

    def test_reject_command_or_runner_variable_injection(self):
        for value in ('', 'Send Send', 'Send) (assert true) (Exit', 'Send ; ignore closing',
                      '(Hold |rsxInduct_middle0_0|)', '(Hold 1)) (check-sat) ('):
            with self.subTest(value=value), self.assertRaises(ValueError):
                sc.term(value)
        self.assertEqual(sc.term('(Hold (- 1))'), '( Hold ( - 1 ) )')
        with self.assertRaisesRegex(ValueError, 'Duplicate'):
            sc.decode('{"action":[1],"action":[2]}')

    def test_adapter_cannot_rewrite_source_identity(self):
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / 'projection.py'
            path.write_text("ABSTRACTIONS=[]\ndef project(row):\n"
                            "    row['action']=[2]\n    return dict(exclude='unknown')\n")
            with self.assertRaisesRegex(ValueError, 'changed'):
                sc.project(path, [COMMIT])
            path.write_text(f"ABSTRACTIONS=['history']\ndef project(row): return {PAID!r}\n")
            omissions, mappings = sc.project(path, [COMMIT])
            self.assertEqual(omissions, ['history'])
            self.assertEqual(mappings[sc.key(COMMIT)], PAID)

    def test_incompatible_prefix_requires_decisive_answers(self):
        def solve(*args):
            query = args[-1]
            return ('unsat\n' if 'Bad' in query else 'sat\n'), dict(log='proof.log')

        result = {}
        with patch.object(induct, 'solve', side_effect=solve):
            self.assertEqual(sc.check_steps({}, None, '', [1, 2, 3], ['Good', 'Bad', 'OK'], result),
                             'refuted')
        self.assertEqual(result['incompatiblePrefixEndsAt'], 2)
        for text in ('unknown\n', 'timeout\n', 'sat\nsat\n', 'unsat\nerror'):
            with patch.object(induct, 'solve', return_value=(text, dict(log='proof.log'))), \
                    self.assertRaisesRegex(ValueError, 'Inconclusive'):
                sc.check_steps({}, None, '', [1], [''], {})


class ComparisonTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        root = self.root = Path(temp.name).resolve()
        directory = root / 'comparison'
        directory.mkdir()
        lines = [
            'RG|initial|<<0>>|2', 'RG|action|<<1>>', 'RG|action|<<2>>',
            'RG|step|<<0>>|<<1>>|commit|<<>>|<<1>>',
            'RG|step|<<0>>|<<2>>|refusal|<<3>>|<<0>>',
            'RG|step|<<1>>|<<1>>|busy|<<>>|<<1>>',
            'RG|step|<<1>>|<<2>>|trap|<<>>|<<1>>',
        ]
        graph = rg.parse(lines)
        raw = '\n'.join(['RG|begin|ticket', *lines, 'RG|end|ticket'])
        (directory / 'native.graph').write_text(raw)
        log = ('Semantic processing of module Rule\nSemantic processing of module ReducerGraph\n'
               + '\n'.join(f'"{line}"' for line in lines)
               + '\nModel checking completed. No error has been found.\n'
               '5 states generated, 2 distinct states found, 0 states left on queue.\n')
        (directory / 'tlc.log').write_text(log)
        trace = dict(initial=[0], steps=[{k: v for k, v in row.items() if k != 'before'}
                                       for row in [DENIED, DENIED, COMMIT]])
        receipt = root / 'installed-test.json'
        receipt.write_text(json.dumps(dict(status='PASS', assertionsPassed=True, phase='observation',
                                           comparison='not-run', graph=trace, installedWasmSha256='a' * 64)))
        manifest = root / 'app.manifest.json'
        manifest.write_text(json.dumps(dict(wasmSha256='a' * 64)))
        self.adapter = root / 'projection.py'
        self.adapter.write_text('# trusted adapter')
        jar, model = root / 'tlc.jar', root / 'Rule.tla'
        jar.write_bytes(b'jar')
        model.write_text('rule')
        audit = patch.object(sc.app_kit, 'audit_source', return_value=({}, rg.digest(jar)))
        audit.start()
        self.addCleanup(audit.stop)

        def record(path):
            return dict(path=str(path), bytes=path.stat().st_size, sha256=rg.digest(path))

        args = SimpleNamespace(standard=[], example=False, target='ic', jar=jar, model=model,
                               installed_report=receipt, input=[self.adapter], module=[])
        self.report = dict(schema=1, final=True, importable=False, status='bounded', target='ic',
                           standards=[], phase='installed', requiredOutcomes=['commit'], minStates=2,
                           module='Rule', loadedModules=rg.model_graph(log).loaded_modules,
                           native=dict(status='matched'), installed=rg.compare_trace(graph, trace, ['commit']),
                           states=2, transitions=4, actions=2, graphSha256=graph.fingerprint(),
                           outcomes=dict(commit=1, refusal=1, trap=1, busy=1), files=rg.source_hashes(args),
                           matchedEdges=rg.export_edges(directory, graph, trace),
                           installation=dict(manifest=record(manifest), receipt=record(receipt),
                                             scenario=record(self.adapter), pocketIc=record(jar),
                                             wasmSha256='a' * 64))

    def check(self, **updates):
        path = self.root / 'report.json'
        path.write_text(json.dumps(dict(self.report, **updates)))
        return sc.comparison(sc.Inputs(), path, self.adapter, 'ic')[1]

    def test_only_final_bound_matches_with_current_inputs(self):
        phases = self.check()
        self.assertEqual(phases['installed'], [DENIED, DENIED, COMMIT])
        self.assertEqual(len(phases['native']), 4)
        for update in (dict(final=False), dict(target='portable'), dict(importable=True),
                       dict(status='pending'), dict(transitions=3), dict(graphSha256='changed')):
            with self.subTest(update=update), self.assertRaises(ValueError):
                self.check(**update)
        self.adapter.write_text('changed')
        with self.assertRaisesRegex(ValueError, 'Stale digest'):
            self.check()

    def test_edited_or_rehashed_spliced_rows_cannot_replace_observations(self):
        for phase in ('native', 'installed'):
            info = self.report['matchedEdges'][phase]
            path = self.root / info['file']
            original = path.read_bytes()
            lines = original.splitlines(keepends=True)
            for changed in (lines[1:], [lines[0], *lines], lines[::-1]):
                path.write_bytes(b''.join(changed))
                with self.assertRaisesRegex(ValueError, 'Stale digest'):
                    self.check()
                info.update(rows=len(changed), sha256=rg.digest(path))
                with self.assertRaisesRegex(ValueError, 'observations'):
                    self.check()
                path.write_bytes(original)
                info.update(rows=len(lines), sha256=rg.digest(path))

    def test_input_recheck_and_boundary(self):
        inputs = sc.Inputs()
        inputs.read(self.adapter)
        self.adapter.write_text('new')
        with self.assertRaisesRegex(ValueError, 'changed during'):
            inputs.verify()
        proof = self.root / 'result.json'
        proof.write_text(json.dumps(dict(target='portable', status='inductive', importable=False,
                                         solver=dict(sha256='old'))))
        with self.assertRaisesRegex(ValueError, 'boundary'):
            sc.induction(sc.Inputs(), proof, 'ic', None, self.root)
        with patch.object(induct, 'identity', return_value=dict(sha256='fresh')), \
                self.assertRaisesRegex(ValueError, 'solver changed'):
            sc.induction(sc.Inputs(), proof, 'ic', 'Custody values only', self.root)
