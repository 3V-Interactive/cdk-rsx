#!/usr/bin/env python3
"""Check arbitrary Map/Set and indexed transfer histories with the app induction runner."""

import argparse
import json
from pathlib import Path
import subprocess
from typing import NamedTuple

import app_kit
import induct
import owner_collections as owner
from tlc_result import require


PROOF = owner.PROOF
FILES = {
    'OwnerCollections.smt2': owner.FILES['OwnerCollections.smt2'],
    'Ledger.smt2': owner.FILES['Ledger.smt2'],
    'HistoryPoint.smt2': 'd161733248b1ff4b0c4f4a241069011bb12550653d1aed62ffc3b2e23a7d01ae',
    'HistoryLedger.smt2': '702d501811fd4f4d87a5149c6a3c79153c998beeeba96776c433c6cbabcab1fe',
}


class Proof(NamedTuple):
    files: tuple[str, ...]
    covers: tuple[str, ...]
    composition: induct.Composition


PROOFS = {
    'point': Proof(('OwnerCollections.smt2', 'HistoryPoint.smt2'), (),
                   induct.Composition(guarantees=('ExactReply', 'Frame'),
                                      paths=('Miss,StoreZero,Mark,Mark,EditZero,Other,Refuse,Erase,Erase,Unmark,StoreZero',))),
    'ledger': Proof(('OwnerCollections.smt2', 'Ledger.smt2', 'HistoryLedger.smt2'),
                    ('Maximum', 'NoRoom', 'Self', 'NoUnits'),
                    induct.Composition(guarantees=('Decision', 'MatchesTransfer', 'Frame', 'ExactMovement'),
                                       paths=('FundZero,Partial,Overdraft,Exhaust,Refund',
                                              'Maximum,ReturnMaximum,PastMaximum'))),
}


class Control(NamedTuple):
    proof: str
    path: str
    claim: str
    old: str
    new: str


# Require a reachable failure at the last step. Earlier states must still
# satisfy the invariant. The same query must have no witness before mutation.
CONTROLS = {
    'edit-creates': Control('point', 'Miss', 'Invariant', '(ite (ocHas b k)\n', '(ite true\n'),
    'wrong-reply': Control('point', 'Miss,Mark', 'ExactReply',
                           '(OCChanged (not (ocMember b k)))', '(OCChanged (ocMember b k))'),
    'neighbor': Control('point', 'Miss,StoreZero,Other', 'Frame',
                        '((OCPut v) (OCBookOf (store (ocMap b) k (OCValue v))',
                        '((OCPut v) (OCBookOf (store (store (ocMap b) k (OCValue v)) (- k 1) (OCValue v))'),
    'refusal-writes': Control('point', 'Miss,StoreZero,Mark,EditZero,Refuse', 'Frame',
                              '(ite (not allow) b', '(ite false b'),
    'unmarked-zero': Control('ledger', 'FundZero', 'Invariant',
                             '(= (ocBalance b y) 0)', '(not (ocHas b y))'),
    'spent-still-marked': Control('ledger', 'Maximum', 'MatchesTransfer',
                                  'src OCLeave (= remaining 0)', 'src OCLeave false'),
    'overpay': Control('ledger', 'FundZero', 'ExactMovement',
                       '(+ (ocBalance b y) q)', '(+ (ocBalance b y) q 1)'),
    'skip-overflow': Control('ledger', 'NoRoom', 'Decision', '(ocU64 (+ (ocBalance b dst) units))', 'true'),
    'lost-receipts': Control('ledger', 'Maximum,ReturnMaximum,Maximum', 'Invariant',
                             '(+ (incoming s) (ite (and sent (= watch (dst a))) (units a) 0))',
                             '(ite (and sent (= watch (dst a))) (units a) (incoming s))'),
}


def inputs():
    contracts = PROOF.parents[1] / 'contracts'
    marker = contracts / 'selected-target.txt'
    return [Path(__file__), Path(owner.__file__), Path(owner.tlc_result.__file__), Path(induct.__file__),
            Path(app_kit.__file__), contracts / 'targets.toml', marker if marker.exists() else contracts / 'inputs.txt',
            *(PROOF / name for name in FILES)]


def snapshot():
    result = {}
    for path in inputs():
        require(path.is_file() and not path.is_symlink(), f'Missing or linked input {path}')
        result[path.relative_to(PROOF.parents[1]).as_posix()] = owner.sha(path)
    return result


def definitions(proof, fault=None):
    sources = {}
    for name in proof.files:
        path = PROOF / name
        data = path.read_bytes()
        require(not path.is_symlink() and induct.digest(data) == FILES[name], f'Unreviewed history input {name}')
        sources[path] = data
    if fault:
        old, new = fault.old.encode(), fault.new.encode()
        require(old != new and sum(data.count(old) for data in sources.values()) == 1, 'Ambiguous history mutation')
        sources = {path: data.replace(old, new) for path, data in sources.items()}
    return induct.definitions(sources, induct.cover_goals(proof.covers), proof.composition)


def audit_source():
    for proof in PROOFS.values():
        definitions(proof)
    for fault in CONTROLS.values():
        proof = PROOFS[fault.proof]
        require(fault.claim in ('Invariant', *proof.composition.guarantees), 'Unproved history control target')
        require(definitions(proof, fault) != definitions(proof), 'Ineffective history mutation')


def validate(report, proof, solver, target):
    require(report['status'] == 'inductive' and report['importable'] is False
            and report['solver'] == solver and report['target'] == target,
            f'History induction failed for {proof.files[-1]}: {report.get("error", report["status"])}')
    require([row['sha256'] for row in report['inputs']] == [FILES[name] for name in proof.files],
            'Unexpected input to history induction')
    expected = [('initial', 'sat'), ('initialStep', 'sat'), ('base', 'unsat'), ('preservation', 'unsat')]
    expected.extend((f'guarantee:{name}', 'unsat') for name in proof.composition.guarantees)
    expected.append(('consequence', 'unsat'))
    expected.extend((f'cover:initial:{name}', 'sat') for name in proof.covers)
    expected.extend((f'path:{path}', 'sat') for path in proof.composition.paths)
    require([(r['name'], r['actual']) for r in report['results']] == expected
            and all(r['passed'] is True and r['expected'] == r['actual']
                    and (r['actual'] != 'sat' or 'witness' in r) for r in report['results']),
            f'Unexpected history obligation results for {proof.files[-1]}')


def control(output, solver, fault):
    proof = PROOFS[fault.proof]
    declarations, terms, names = induct.path_query(fault.path)
    terms.extend(f'(Invariant {pre})' for pre in names[:-1:2])
    args = names[-1:] if fault.claim == 'Invariant' else names[-3:]
    terms.append(f'({induct.NEGATE} ({fault.claim} {" ".join(args)}))')
    output.mkdir()
    before, after = [induct.check(solver, output, definitions(proof, change) + declarations,
                                  i, fault.claim, 'unsat', terms, names)
                     for i, change in enumerate((None, fault))]
    require(before['actual'] == 'unsat' and after['actual'] == 'sat' and 'counterexample' in after,
            f'Expected only the altered {fault.path} to violate {fault.claim}')
    return dict(proof=fault.proof, path=fault.path, claim=fault.claim, original=before, mutation=after)


def run(output):
    output.mkdir(parents=True, exist_ok=False)
    before = snapshot()
    audit_source()
    solver, target = induct.identity(), app_kit.target_name()
    results = {}
    for name, proof in PROOFS.items():
        *modules, model = [PROOF / item for item in proof.files]
        report = induct.run(model, modules, proof.covers, output / name, proof.composition)
        validate(report, proof, solver, target)
        results[name] = dict(report=f'{name}/result.json', sha256=owner.sha(output / name / 'result.json'),
                             obligations=[row['name'] for row in report['results']])
    controls = {name: control(output / name, solver, fault) for name, fault in CONTROLS.items()}
    require(snapshot() == before and induct.identity() == solver and app_kit.target_name() == target,
            'History inputs, solver or target changed during execution')
    summary = dict(schemaVersion=1, status='inductive', importable=False, target=target,
                   scope='Mathematical Map/Set and indexed transfer models, arbitrary finite histories',
                   solver=solver, inputs=before, proofs=results, controls=controls)
    (output / 'summary.json').write_text(json.dumps(summary, indent=2) + '\n')
    print(output / 'summary.json')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    parser.add_argument('--output', type=Path, required=True)
    try:
        run(parser.parse_args().output.resolve())
    except (ValueError, KeyError, OSError, subprocess.SubprocessError) as error:
        parser.exit(1, f'Owner history check refused: {error}\n')
