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


def exercise(output, name, model, module, covers=(), failures=()):
    target = output / name
    cmd = [sys.executable, '-B', RUNNER, '--module', module, '--model', model, '--out-dir', target]
    for cover in covers:
        cmd.extend(['--cover', cover])
    run = subprocess.run(cmd, capture_output=True, text=True, timeout=120)
    report = json.loads((target / 'result.json').read_text())
    require(run.returncode == int(bool(failures)) and report['importable'] is False
            and report['status'] == ('refuted' if failures else 'inductive'),
            f'{name}: wrong solver outcome, see {target} ({run.stderr})')
    rows = report['results']
    names = COMMON + ['cover:' + (goal if ':' in goal else 'initial:' + goal) for goal in covers]
    require([row['name'] for row in rows] == names
            and [row['name'] for row in rows if not row['passed']] == list(failures),
            f'{name}: wrong failed obligations, see {target}')
    for row in rows:
        expected = 'unsat' if row['name'] in COMMON[2:] else 'sat'
        require(row['expected'] == expected and row['passed'] == (expected == row['actual']),
                f'{name}: unexpected obligation {row}')
        evidence = [row]
        if row['actual'] == 'sat':
            evidence.append(row['witness' if row['passed'] else 'counterexample'])
        for record in evidence:
            for field in ('query', 'log'):
                data = (target / record[field]).read_bytes()
                require(record[field + 'Sha256'] == hashlib.sha256(data).hexdigest(),
                        f'{name}: stale {field}')
    print(f'{name}: {report["status"]}', flush=True)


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


if __name__ == '__main__':
    main()
