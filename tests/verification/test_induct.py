"""Induction admission, formulas and transcripts without invoking a prover."""

import json
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

import induct


HERE = Path(induct.__file__).resolve().parents[1] / 'proofs/induction'
MODEL = HERE / 'Settlement.smt2'
MODULE = HERE / 'Escrow.smt2'
SOURCES = {MODULE: MODULE.read_bytes(), MODEL: MODEL.read_bytes()}
WITNESS = """sat
((rsxInduct_pre 2) (rsxInduct_action 7) (rsxInduct_post 4))
((define-fun rsxInduct_action () Int 7)
 (define-fun rsxInduct_post () Int 4)
 (define-fun rsxInduct_pre () Int 2))
"""


class Induction(unittest.TestCase):
    def test_only_declarations_and_nonrecursive_definitions(self):
        for command in ('(assert false)', '(set-logic ALL)', '(include "rules.smt2")',
                        '(check-sat)', '(get-model)', '(push)', '(exit)', '(reset)',
                        '(echo "sat")', '(set-option :timeout 1)', '(declare-rel bad ())',
                        '(define-fun-rec liar ((x Int)) Bool (not (liar x)))',
                        '(declare-const |rsxInduct_pre| State)', '(define-fun rsxInduct_negate () Bool true)',
                        '(|assert| false)', '(declare-const |bad\\| Int)', '(assert\x00 false)',
                        '((declare-const x Bool))', '(declare-fun', '()', ')', 'bad', '"sat"'):
            with self.subTest(command=command), self.assertRaises(ValueError):
                induct.definitions({**SOURCES, 'extra': command.encode()}, [])

    def test_comments_quoted_names_and_string_literals(self):
        declarations = b'''; (assert false)
        (declare-const |contains ; (exit)| String)
        (define-fun label () String "has ""quotes"" and ; (exit)") ; no final newline'''
        source = induct.definitions({'shared': declarations, **SOURCES}, [])
        self.assertNotIn('(assert false)', source)
        self.assertIn('|contains ; (exit)|', source)
        self.assertIn('"has ""quotes"" and ; (exit)"', source)
        self.assertTrue(source.startswith(induct.HEADER))
        self.assertTrue(source.endswith(induct.SYMBOLS))
        for malformed in (b'(define-fun label () String "oops)', b'(declare-const |oops String)',
                          b'(declare-const x Bool); hide\n(assert false)', b'(declare-const x Bool)(assert false)'):
            with self.subTest(malformed=malformed), self.assertRaises(ValueError):
                induct.definitions({**SOURCES, 'extra': malformed}, [])
        with self.assertRaises(ValueError):
            induct.definitions({'a': b'(declare-const x', 'b': b' Bool)', **SOURCES}, [])

    def test_signatures_and_coverage_names(self):
        goals = induct.cover_goals(['Reserve', 'initial:Refuse', 'invariant:Reserve'])
        self.assertEqual(goals, [('initial', 'Reserve'), ('initial', 'Refuse'), ('invariant', 'Reserve')])
        induct.definitions(SOURCES, goals)
        for values in (['Reserve', 'initial:Reserve'], ['Next'], ['rsxInduct_pre'], [''],
                       ['initial:'], [':Reserve'], ['reachable:Reserve'], ['Cover) (assert false)']):
            with self.subTest(values=values), self.assertRaises(ValueError):
                induct.cover_goals(values)
        with self.assertRaisesRegex(ValueError, 'Duplicate'):
            induct.definitions({**SOURCES, 'extra': b'(define-fun Safety ((s State)) Bool true)'}, [])
        for old, new in ((b'Safety ((s State))', b'Safety ((s Action))'),
                         (b'Next ((s State)', b'Next ((s Int)'),
                         (b'Refuse ((s State)', b'Refuse ((s Bool)'),
                         (b'Initial ((s State)) Bool', b'Initial ((s State)) Int'),
                         (b'Invariant', b'NoInvariant')):
            with self.subTest(old=old), self.assertRaises(ValueError):
                induct.definitions({**SOURCES, MODEL: SOURCES[MODEL].replace(old, new)}, goals)
        with self.assertRaisesRegex(ValueError, 'Missing'):
            induct.definitions(SOURCES, [('initial', 'Missing')])

    def test_fresh_variables_and_exact_induction_premises(self):
        goals = induct.cover_goals(['Reserve', 'invariant:Complete'])
        initial = '(Initial rsxInduct_pre)'
        inv = '(Invariant rsxInduct_pre)'
        step = '(Next rsxInduct_pre rsxInduct_action rsxInduct_post)'
        self.assertEqual(list(induct.obligations(goals)), [
            ('initial', 'sat', [initial]),
            ('initialStep', 'sat', [initial, step]),
            ('base', 'unsat', [initial, '(rsxInduct_negate (Invariant rsxInduct_pre))']),
            ('preservation', 'unsat', [inv, step, '(rsxInduct_negate (Invariant rsxInduct_post))']),
            ('consequence', 'unsat', [inv, '(rsxInduct_negate (Safety rsxInduct_pre))']),
            ('cover:initial:Reserve', 'sat',
             [initial, step, '(Reserve rsxInduct_pre rsxInduct_action rsxInduct_post)']),
            ('cover:invariant:Complete', 'sat',
             [inv, step, '(Complete rsxInduct_pre rsxInduct_action rsxInduct_post)']),
        ])

    def test_composition_signatures(self):
        induct.audit_source()
        for spec in (induct.Composition(components=('Reserve',)),
                     induct.Composition(components=('Invariant',)),
                     induct.Composition(components=('Book',), paths=('Book',)),
                     induct.Composition(cases=('initial:Reserve',)),
                     induct.Composition(cases=('Reserve', 'Reserve')),
                     induct.Composition(guarantees=('Missing',)),
                     induct.Composition(guarantees=('rsxInduct_pre',)),
                     induct.Composition(paths=('Reserve,',)),
                     induct.Composition(paths=('Reserve,Next',)),
                     induct.Composition(paths=('Reserve', 'Reserve')),
                     induct.Composition(paths=('Reserve) (assert false)',))):
            with self.subTest(spec=spec), self.assertRaises(ValueError):
                induct.definitions(SOURCES, [], spec)

    def test_joint_induction_requires_every_case_and_component(self):
        spec = induct.Composition(('Books', 'Backing'), ('Pay', 'Reply'), ('Authorized',))
        rows = list(induct.obligations([('invariant', 'Complete')], spec))
        self.assertEqual(len(rows), 18)
        checks = {name: (answer, terms) for name, answer, terms in rows}
        pre, action, post = induct.STEP_NAMES
        step = f'{pre} {action} {post}'
        names = ('Invariant', 'Books', 'Backing')
        joint = [f'({name} {pre})' for name in names]
        premise = [*joint, f'(Next {step})']
        self.assertEqual(checks['base:Books'],
                         ('unsat', [f'(Initial {pre})', f'(rsxInduct_negate (Books {pre}))']))
        self.assertEqual(checks['coverage'],
                         ('unsat', [*premise, *(f'(rsxInduct_negate ({name} {step}))' for name in spec.cases)]))
        for case in spec.cases:
            terms = [*premise, f'({case} {step})']
            self.assertEqual(checks[f'case:{case}'], ('sat', terms))
            for name in names:
                self.assertEqual(checks[f'preservation:{case}:{name}'],
                                 ('unsat', [*terms, f'(rsxInduct_negate ({name} {post}))']))
            self.assertEqual(checks[f'guarantee:{case}:Authorized'],
                             ('unsat', [*terms, f'(rsxInduct_negate (Authorized {step}))']))
        self.assertEqual(checks['consequence'], ('unsat', [*joint, f'(rsxInduct_negate (Safety {pre}))']))
        self.assertEqual(checks['cover:invariant:Complete'], ('sat', [*premise, f'(Complete {step})']))

    def test_no_case_split_still_checks_the_whole_relation(self):
        spec = induct.Composition(components=('Books',), guarantees=('Exact',))
        checks = {name: terms for name, _, terms in induct.obligations([], spec)}
        self.assertNotIn('coverage', checks)
        self.assertEqual(checks['preservation:Books'][:-1], checks['guarantee:Exact'][:-1])
        self.assertIn('(Next rsxInduct_pre rsxInduct_action rsxInduct_post)', checks['guarantee:Exact'])

    def test_domain_and_reference_have_independent_signatures(self):
        declarations = b'''(define-fun Legal ((s State) (a Action)) Bool true)
                           (define-fun Compute ((s State) (a Action)) State s)'''
        sources = {**SOURCES, 'extra': declarations}
        spec = induct.Composition(enabled='Legal', successor='Compute')
        induct.definitions(sources, [], spec)
        for invalid in [spec._replace(enabled=None), spec._replace(enabled='Missing'),
                        spec._replace(enabled='Initial'), spec._replace(enabled='Legal) (assert false'),
                        spec._replace(enabled='rsxInduct_action'), spec._replace(successor='Legal'),
                        spec._replace(successor='Next'), spec._replace(cases=('Legal',)),
                        spec._replace(components=('Compute',)), spec._replace(successor='Refuse')]:
            with self.subTest(invalid=invalid), self.assertRaises(ValueError):
                induct.definitions(sources, [], invalid)
        for old, new in [(b' Bool true', b' State s'), (b' State s)', b' Bool false)'),
                         (b'(a Action)', b'(a State)'), (b'(s State)', b'')]:
            with self.subTest(new=new), self.assertRaises(ValueError):
                induct.definitions({**SOURCES, 'extra': declarations.replace(old, new)}, [], spec)
        circular = b'(define-fun Via ((s State) (a Action)) Bool (exists ((t State)) (|Next| s a t)))\n'
        for bad in [declarations.replace(b'true', b'(Next s a s)'),
                    declarations.replace(b'true', b'(Via s a)'),
                    declarations.replace(b'State s)', b'State (ite (Via s a) s s))')]:
            with self.subTest(bad=bad), self.assertRaisesRegex(ValueError, 'independent of Next'):
                induct.definitions({**SOURCES, 'extra': circular + bad}, [], spec)

    def test_input_coverage_starts_outside_next_and_cases(self):
        spec = induct.Composition(components=('Books',), cases=('Move',), enabled='Legal')
        pre, action, post = induct.STEP_NAMES
        step = f'(Next {pre} {action} {post})'
        joint = [f'(Invariant {pre})', f'(Books {pre})']
        domain = [*joint, f'(Legal {pre} {action})']
        for successor in (None, 'Compute'):
            checks = {name: (answer, terms)
                      for name, answer, terms in induct.obligations([], spec._replace(successor=successor))}
            self.assertEqual(checks['enabled'], ('sat', domain))
            self.assertEqual(checks['inputCoverage'],
                             ('unsat', [*domain, f'(rsxInduct_negate (exists (({post} State)) {step}))']))
            self.assertEqual(checks['coverage'][1][:3], [*joint, step])
            self.assertEqual(checks['preservation:Move:Books'][1][:3], [*joint, step])
            if successor:
                self.assertEqual(checks['expectedSuccessor'],
                                 ('unsat', [*domain, step,
                                            f'(rsxInduct_negate (Next {pre} {action} (Compute {pre} {action})))']))
            else:
                self.assertNotIn('expectedSuccessor', checks)

    def test_path_witness_joins_adjacent_steps_and_checks_all_values(self):
        declarations, terms, names = induct.path_query('Hold,Pay,Hold')
        self.assertEqual(len(names), 7)
        self.assertEqual(len(set(names)), len(names))
        self.assertEqual(declarations.count('(declare-const '), 4)
        self.assertEqual(terms[0], '(Initial rsxInduct_pre)')
        for i, predicate in enumerate(('Hold', 'Pay', 'Hold')):
            triple = ' '.join(names[2*i:2*i+3])
            self.assertEqual(terms[2*i+1:2*i+3], [f'(Next {triple})', f'({predicate} {triple})'])
        assignments = ' '.join(f'({name} {i})' for i, name in enumerate(names))
        model = ' '.join(f'(define-fun {name} () Int {i})' for i, name in enumerate(names))
        induct.validate_witness(f'sat\n({assignments})\n({model})', names)
        with self.assertRaises(ValueError):
            induct.validate_witness(WITNESS, names)
        with self.assertRaises(ValueError):
            induct.validate_witness(f'sat\n({assignments})\n({model.replace(names[-1], names[0])})', names)

    def test_strict_solver_protocol_and_timeout(self):
        with tempfile.TemporaryDirectory() as tmp:
            output = Path(tmp)
            for code, log in ((0, b'unknown\n'), (0, b'sat\nunsat\n'), (0, b'(error)\nsat\n'),
                              (0, b'timeout\n'), (0, b''), (1, b'unsat\n')):
                with self.subTest(log=log), patch.object(induct.subprocess, 'run',
                        return_value=subprocess.CompletedProcess([], code, log)) as run, self.assertRaises(ValueError):
                    induct.check({'path': '/z3'}, output, '', 0, 'base', 'unsat', ['false'])
                self.assertEqual(run.call_args.kwargs['input'], b'(assert false)\n(check-sat)\n')
                self.assertLessEqual(run.call_args.kwargs['timeout'], 30)
                self.assertEqual((output / '000.log').read_bytes(), log)
        self.assertEqual(induct.validate_witness(WITNESS), ['2', '7', '4'])
        big = WITNESS.replace('pre 2)', 'pre (Wallet 18446744073709551615 (- 7) #xff))')
        self.assertEqual(induct.validate_witness(big)[0],
                         ['Wallet', '18446744073709551615', ['-', '7'], '#xff'])
        for bad in ('sat\n', 'unsat\n', WITNESS + '(error "extra")\n', WITNESS.replace('post', 'pre'),
                    WITNESS.replace('sat', 'unknown'), WITNESS.replace(' 7)', ')', 1),
                    WITNESS.replace('define-fun rsxInduct_pre', 'define-fun other')):
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                induct.validate_witness(bad)

    def test_fresh_run_and_counterexample(self):
        with tempfile.TemporaryDirectory() as tmp, patch.object(induct, 'identity', return_value={'path': '/z3'}):
            for faulty in [False, True]:
                output = Path(tmp) / str(faulty)
                sat = [('sat\n', {'log': 'case.log'}),
                       (WITNESS, {'log': 'model.log', 'querySha256': 'abc', 'logSha256': 'def'})]
                unsat = [('unsat\n', {'log': 'case.log'})]
                responses = sat * 2 + unsat + (sat if faulty else unsat) + unsat
                with patch.object(induct, 'solve', side_effect=responses):
                    report = induct.run(MODEL, [MODULE], [], output)
                self.assertEqual(report, json.loads((output / 'result.json').read_text()))
                self.assertEqual(report['status'], 'refuted' if faulty else 'inductive')
                self.assertFalse(report['importable'])
                self.assertEqual([x['sha256'] for x in report['inputs']],
                                 [induct.digest(data) for data in SOURCES.values()])
                self.assertEqual('counterexample' in report['results'][3], faulty)
                files = report['results'][1]['witness']
                data = (output / files['values']).read_bytes()
                self.assertEqual(induct.digest(data), files['valuesSha256'])
                self.assertEqual(json.loads(data), dict(schema=1, obligation='initialStep',
                    querySha256='abc', logSha256='def', states=['2', '4'], actions=['7']))
                with self.assertRaises(FileExistsError):
                    induct.run(MODEL, [MODULE], [], output)

    def test_unknown_and_timeout_are_unresolved(self):
        with tempfile.TemporaryDirectory() as tmp, patch.object(induct, 'identity', return_value={}):
            for answer in ['unknown', 'timeout']:
                with patch.object(induct, 'solve', return_value=(answer + '\n', {'log': '000.log'})):
                    report = induct.run(MODEL, [MODULE], [], Path(tmp) / answer)
                self.assertEqual(report['status'], 'unresolved')
                self.assertIn(answer, report['error'])
                self.assertFalse(report['importable'])
            with patch.object(induct, 'solve', side_effect=subprocess.TimeoutExpired('z3', 25)):
                report = induct.run(MODEL, [MODULE], [], Path(tmp) / 'process')
            self.assertEqual(report['status'], 'unresolved')

    def test_drift_and_missing_solver_are_errors(self):
        with tempfile.TemporaryDirectory() as tmp, patch.object(induct, 'identity', return_value={}) as identity:
            root = Path(tmp)
            with patch.object(induct, 'solve', side_effect=FileNotFoundError('z3')):
                report = induct.run(MODEL, [MODULE], [], root / 'missing')
            self.assertEqual(report['status'], 'error')
            self.assertIn('error', report)
            with patch.object(induct, 'check', return_value={'passed': True}):
                identity.side_effect = [{'sha256': 'first'}, {'sha256': 'second'}]
                report = induct.run(MODEL, [MODULE], [], root / 'drift')
                self.assertEqual(report['status'], 'error')
                self.assertIn('changed during induction', report['error'])

    def test_report_records_the_selected_kit_without_adding_target_axioms(self):
        with tempfile.TemporaryDirectory() as tmp, patch.object(induct, 'identity', return_value={}), \
                patch.object(induct, 'check', return_value={'passed': True}):
            for target in ['ic', 'portable']:
                with patch.object(induct.app_kit, 'target_name', return_value=target):
                    result = induct.run(MODEL, [MODULE], [], Path(tmp) / target)
                self.assertEqual((result['status'], result['target']), ('inductive', target))
                self.assertFalse(result['importable'])

    def test_version_gate(self):
        with patch.object(induct.shutil, 'which', return_value='/z3'), \
                patch.object(induct.subprocess, 'check_output', return_value='Z3 version 4.12.0 - 64 bit'), \
                self.assertRaisesRegex(ValueError, 'Expected Z3'):
            induct.identity()


if __name__ == '__main__':
    unittest.main()
