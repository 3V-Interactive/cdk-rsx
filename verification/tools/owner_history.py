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
    'HistoryPoint.smt2': 'f57bf80c9d4b25d6fe09e31a69140d8362da9e67583a2e0b51d26fbd67400a38',
    'HistoryLedger.smt2': 'f34ae0958b9ea13ddb0706703081357b7ca55db3d284c70693579dadacc38489',
}


class Proof(NamedTuple):
    files: tuple[str, ...]
    covers: tuple[str, ...]
    composition: induct.Composition


PROOFS = {
    'point': Proof(('OwnerCollections.smt2', 'HistoryPoint.smt2'), (),
                   induct.Composition(enabled='Enabled', guarantees=('ExactReply', 'Frame'),
                                      paths=('Miss,StoreZero,Mark,Mark,EditZero,Other,Refuse,Erase,Erase,Unmark,StoreZero',))),
    'ledger': Proof(('OwnerCollections.smt2', 'Ledger.smt2', 'HistoryLedger.smt2'),
                    ('Maximum', 'NoRoom', 'Self', 'NoUnits'),
                    induct.Composition(enabled='Enabled', successor='Expected',
                                       guarantees=('Decision', 'MatchesTransfer', 'Frame', 'ExactMovement'),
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


def validate(report, proof, solver, target, *, omitted=None):
    status = 'refuted' if omitted else 'inductive'
    require(report['status'] == status and report['importable'] is False
            and report['solver'] == solver and report['target'] == target,
            f'History induction failed for {proof.files[-1]}: {report.get("error", report["status"])}')
    hashes = [FILES[name] for name in proof.files]
    if omitted:
        hashes[-1] = omitted
    require([row['sha256'] for row in report['inputs']] == hashes,
            'Unexpected input to history induction')
    expected = [('initial', 'sat'), ('initialStep', 'sat'), ('base', 'unsat'),
                ('enabled', 'sat'), ('inputCoverage', 'unsat')]
    if proof.composition.successor:
        expected.append(('expectedSuccessor', 'unsat'))
    expected.append(('preservation', 'unsat'))
    expected.extend((f'guarantee:{name}', 'unsat') for name in proof.composition.guarantees)
    expected.append(('consequence', 'unsat'))
    expected.extend((f'cover:initial:{name}', 'sat') for name in proof.covers)
    expected.extend((f'path:{path}', 'sat') for path in proof.composition.paths)
    require([(r['name'], r['expected']) for r in report['results']] == expected,
            f'Unexpected history obligations for {proof.files[-1]}')
    for row in report['results']:
        if omitted and row['name'] == 'inputCoverage':
            require(row['actual'] == 'sat' and row['passed'] is False and 'counterexample' in row,
                    'Expected a missing input counterexample')
        else:
            require(row['passed'] is True and row['expected'] == row['actual']
                    and (row['actual'] != 'sat' or 'witness' in row),
                    f'Unexpected history obligation result for {proof.files[-1]}: {row["name"]}')


def omitted_transfer(output, solver, target):
    # A missing input has no path ending in that step. Run all ordinary
    # obligations on a narrower Next, leaving the domain and reference intact.
    proof = PROOFS['ledger']
    *modules, model = [PROOF / item for item in proof.files]
    source = model.read_bytes()
    guard = b'(and (ocU64 (src a)) (ocU64 (dst a)) (ocU64 (units a))\n'
    require(source.count(guard) == 1, 'Ambiguous transfer omission')
    edited = source.replace(guard, guard + b'         (distinct (units a) 17)\n')
    changed = output / 'omit-17.smt2'
    changed.write_bytes(edited)
    result = output / 'omit-17'
    report = induct.run(changed, modules, proof.covers, result, proof.composition)
    validate(report, proof, solver, target, omitted=induct.digest(edited))
    row = next(row for row in report['results'] if row['name'] == 'inputCoverage')
    counterexample = row['counterexample']
    data = (result / counterexample['values']).read_bytes()
    require(induct.digest(data) == counterexample['valuesSha256'], 'Missing input values changed')
    trace = json.loads(data)
    require(trace['obligation'] == 'inputCoverage' and len(trace['states']) == len(trace['actions']) == 1
            and trace['actions'][0][0] == 'Send' and trace['actions'][0][-1] == '17',
            'Expected an omitted 17-unit transfer')
    return dict(report='omit-17/result.json', sha256=owner.sha(result / 'result.json'), claim='inputCoverage')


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
    controls['omit-17'] = omitted_transfer(output, solver, target)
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
