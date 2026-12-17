#!/usr/bin/env python3
"""Exercise the shipped induction examples and exact refutations with real Z3."""

import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import sys


HERE = Path(__file__).resolve().parent
RUNNER = HERE.parents[1] / 'tools/induct.py'
BOOK = HERE.parent / 'owner-collections/OwnerCollections.smt2'
MODEL = HERE / 'Settlement.smt2'
ESCROW = HERE / 'Escrow.smt2'
INDEX = HERE / 'IndexedOwner.smt2'
CUSTODY = HERE / 'Custody.smt2'
COMMON = ['initial', 'initialStep', 'base', 'preservation', 'consequence']


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def mutate(output, name, path, old, new):
    text = path.read_text()
    require(text.count(old) == 1, f'Ambiguous mutation {name}')
    result = output / f'{name}.smt2'
    result.write_text(text.replace(old, new))
    return result


def exercise(output, name, model, module=None, covers=(), failures=(), *, composition=None,
             enabled=None, successor=None):
    target = output / name
    cmd = [sys.executable, '-B', RUNNER, '--model', model, '--out-dir', target]
    if module:
        cmd.extend(['--module', module])
    names = COMMON.copy()
    if composition:
        for option, values in composition.items():
            for value in values:
                cmd.extend(['--' + option.removesuffix('s'), value])
        names = ['initial', 'initialStep', 'base', 'base:Books', 'base:Backing', 'coverage']
        for case in composition['cases']:
            names.append(f'case:{case}')
            names.extend(f'preservation:{case}:{part}' for part in ('Invariant', 'Books', 'Backing'))
            names.extend(f'guarantee:{case}:{part}' for part in ('AuthorizedPay', 'ExactReceipt'))
        names.append('consequence')
    if enabled:
        cmd.extend(['--enabled', enabled])
        extra = ['enabled', 'inputCoverage']
        if successor:
            cmd.extend(['--successor', successor])
            extra.append('expectedSuccessor')
        offset = 3 + len((composition or {}).get('components', []))
        names[offset:offset] = extra
    for cover in covers:
        cmd.extend(['--cover', cover])
        names.append('cover:' + (cover if ':' in cover else 'initial:' + cover))
    if composition:
        names.extend('path:' + path for path in composition['paths'])
    run = subprocess.run(cmd, capture_output=True, text=True, timeout=120)
    report = json.loads((target / 'result.json').read_text())
    require(run.returncode == int(bool(failures)) and report['importable'] is False
            and report['status'] == ('refuted' if failures else 'inductive'),
            f'{name}: wrong solver outcome, see {target} ({run.stderr})')
    rows = report['results']
    selected = dict(composition or dict(components=[], cases=[], guarantees=[], paths=[]))
    if enabled:
        selected['enabled'] = enabled
    if successor:
        selected['successor'] = successor
    require(report['composition'] == selected, f'{name}: wrong recorded inputs')
    require([row['name'] for row in rows] == names
            and [row['name'] for row in rows if not row['passed']] == list(failures),
            f'{name}: wrong failed obligations, see {target}')
    for row in rows:
        expected = 'sat' if row['name'].split(':')[0] in (
            'initial', 'initialStep', 'enabled', 'case', 'cover', 'path') else 'unsat'
        require(row['expected'] == expected and row['passed'] == (expected == row['actual']),
                f'{name}: unexpected obligation {row}')
        evidence = [row]
        if row['actual'] == 'sat':
            evidence.append(row['witness' if row['passed'] else 'counterexample'])
        for record in evidence:
            for field in ('query', 'log', 'values') if record is not row else ('query', 'log'):
                data = (target / record[field]).read_bytes()
                require(record[field + 'Sha256'] == hashlib.sha256(data).hexdigest(),
                        f'{name}: stale {field}')
            if record is not row:
                trace = json.loads((target / record['values']).read_bytes())
                length = row['name'].count(',') + 1
                successor_count = 0 if row['name'] in ('enabled', 'inputCoverage') else 1
                require(trace['schema'] == 1 and trace['obligation'] == row['name']
                        and trace['querySha256'] == record['querySha256']
                        and trace['logSha256'] == record['logSha256']
                        and len(trace['states']) == length + successor_count and len(trace['actions']) == length,
                        f'{name}: invalid state/action values')
    print(f'{name}: {report["status"]}', flush=True)


def check_inputs(output):
    model = output / 'domain.smt2'
    model.write_text(MODEL.read_text() + """
(define-fun All ((s State) (a Action)) Bool true)
(define-fun NoneEnabled ((s State) (a Action)) Bool false)
(define-fun LostReply ((s State) (a Action)) Bool (= a Unknown))
(define-fun Unchanged ((s State) (a Action)) State s)
""")
    exercise(output, 'all-inputs', model, ESCROW, enabled='All')
    exercise(output, 'lost-unchanged', model, ESCROW, enabled='LostReply', successor='Unchanged')
    exercise(output, 'empty-domain', model, ESCROW, enabled='NoneEnabled', failures=('enabled',))
    exercise(output, 'wrong-successor', model, ESCROW, enabled='All', successor='Unchanged',
             failures=('expectedSuccessor',))
    missing = mutate(output, 'lost-omitted', model, '(= t (applyAction s a))',
                     '(and (distinct a Unknown) (= t (applyAction s a)))')
    exercise(output, 'lost-omitted', missing, ESCROW, enabled='All', failures=('inputCoverage',))


def check_custody(output):
    checks = dict(components=['Books', 'Backing'], cases=['LocalStep', 'PeerStep', 'ReplyStep'],
                  guarantees=['AuthorizedPay', 'ExactReceipt'], paths=[])
    path = 'Reserve,Commit,Lost,Interleave,LateReceipt,Reserve,StaleReceipt'
    exercise(output, 'custody', CUSTODY, covers=('Reserve', 'invariant:LateReceipt', 'invariant:StaleReceipt'),
             composition=dict(checks, paths=[path]))
    # Each step exists, but together they skip the external payment.
    exercise(output, 'unpaid-receipt', CUSTODY, failures=('path:Reserve,LateReceipt',),
             composition=dict(checks, paths=['Reserve,LateReceipt']))
    controls = [
        ('wrong-cash', '(Remote (total b)', '(Remote (+ 1 (total b))', ('base:Backing',)),
        ('missing-recovery', '(or ((_ is Reply) a) (= a Recover))',
         '(or ((_ is Reply) a) (and (= a Recover) (= s t)))', ('coverage',)),
        ('empty-case', 'Bool (= a Execute)', 'Bool false', ('coverage', 'case:PeerStep')),
        ('extra-fee', '(charge 1)', '(charge 2)', ('preservation:PeerStep:Backing',)),
        ('wrong-payee', '(u (recipient q))', '(u (other (recipient q)))', ('guarantee:PeerStep:AuthorizedPay',)),
        ('reversed-move', '(move b u n)', '(move b (other u) n)', ('guarantee:LocalStep:AuthorizedPay',)),
        ('peer-edits-book', '(World f b (execute', '(World f (move b Bob 1) (execute',
         ('guarantee:PeerStep:AuthorizedPay',)),
        ('recovery-debit', '(consume b (latest p) true)', '(consume (move b Bob 1) (latest p) true)',
         ('guarantee:ReplyStep:AuthorizedPay',)),
        ('lost-rollback', '(ite trap b (consume b r ok))', '(consume b r ok)',
         ('guarantee:ReplyStep:ExactReceipt',)),
        ('ignored-ticket', '(active q) (= r q)',
         '(active q) (= (recipient r) (recipient q)) (= (amount r) (amount q))',
         ('preservation:ReplyStep:Invariant', 'preservation:ReplyStep:Backing', 'guarantee:ReplyStep:ExactReceipt')),
    ]
    for name, old, new, failures in controls:
        changed = mutate(output, name, CUSTODY, old, new)
        exercise(output, name, changed, failures=failures, composition=checks)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True)
    output = parser.parse_args().output
    output.mkdir(parents=True, exist_ok=False)
    exercise(output, 'escrow', MODEL, ESCROW, ('Reserve', 'Refuse', 'invariant:Complete', 'invariant:Uncertain'))
    exercise(output, 'index', INDEX, BOOK, ('StoredZero', 'invariant:Clear'))
    exercise(output, 'too-early', MODEL, ESCROW, ('Complete',), ('cover:initial:Complete',))
    controls = [
        ('empty', MODEL, '(> (deposit s) 0) (= s', 'false (= s', ('initial', 'initialStep')),
        ('stuck', MODEL, '(= t (applyAction s a))', 'false', ('initialStep',)),
        ('bad-base', MODEL, '(deposit s) 0 0 0', '(deposit s) 0 1 0', ('base',)),
        ('overpay', ESCROW, '(+ (paid s) (held s))', '(+ 1 (paid s) (held s))', ('preservation',)),
        ('unfunded-index', INDEX, 'k (> v 0))', 'k false)', ('preservation',)),
        # Z3 permits shadowing Boolean negation. An app-defined not must
        # never turn this false safety property into an inductive one.
        ('shadow', MODEL, '(<= (+ (paid s) (held s)) (deposit s)))',
         'false)\n(define-fun |not| ((x Bool)) Bool false)', ('consequence',)),
    ]
    for name, original, old, new, failures in controls:
        changed = mutate(output, name, original, old, new)
        model = MODEL if original == ESCROW else changed
        module = BOOK if original == INDEX else changed if original == ESCROW else ESCROW
        exercise(output, name, model, module, failures=failures)
    check_inputs(output)
    check_custody(output)


if __name__ == '__main__':
    main()
