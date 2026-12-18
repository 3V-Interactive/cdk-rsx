"""Bind fresh nested Store observations to the portable indexed-owner induction."""
import itertools
import json
from pathlib import Path
import sys

if __name__ == '__main__':
    # The CLI exports the portable kit beside this private adapter and uses -I.
    sys.path.insert(0, str(Path(__file__).parent / 'verification/tools'))
import induct
from induct import require

PROOFS = Path(induct.__file__).resolve().parents[1] / 'proofs'
MODULES = [PROOFS / name for name in ('owner-collections/OwnerCollections.smt2',
                                      'owner-collections/OwnerIndex.smt2',
                                      'induction/IndexedOwner.smt2')]
MODEL = PROOFS / 'induction/OwnerIndexContract.smt2'
COVERS = ('StoredZero', 'Denied')
PLAN = induct.Composition(guarantees=('Exact', 'Admission'), paths=('Fund,Clear',),
                          enabled='Enabled', successor='Expected')
MAX = str(2**64 - 1)
KEYS = ('0', MAX)
SLOTS = ('-', '0', '1', MAX)
BITS = ('false', 'true')
# Require each faulty dispatch to exhibit its designated failure, not merely
# some difference from a valid step. Order is the same as the positive rows.
CONTROLS = {
    'stale-index': '1 - true false true 0 0 1 true 0 0 - true false',
    'leaked-plan': '1 - true false true 0 0 1 false 3 0 - true false',
}
OBLIGATIONS = [
    ('initial', 'sat'), ('initialStep', 'sat'), ('base', 'unsat'), ('enabled', 'sat'),
    ('inputCoverage', 'unsat'), ('expectedSuccessor', 'unsat'), ('preservation', 'unsat'),
    ('guarantee:Exact', 'unsat'), ('guarantee:Admission', 'unsat'), ('consequence', 'unsat'),
    ('cover:initial:StoredZero', 'sat'), ('cover:initial:Denied', 'sat'), ('path:Fund,Clear', 'sat'),
]


def slot(value):
    require(value in SLOTS, 'Unexpected row projection')
    return 'OCEmpty' if value == '-' else f'(OCValue {value})'


def book(values):
    rows = '((as const (Array Int OCSlot)) OCEmpty)'
    marks = '((as const (Array Int Bool)) false)'
    for key, row, bit in zip(KEYS, values[:2], values[2:], strict=True):
        require(bit in BITS, 'Unexpected membership projection')
        rows = f'(store {rows} {key} {slot(row)})'
        marks = f'(store {marks} {key} {bit})'
    return f'(OCBookOf {rows} {marks})'


def observations(data):
    remaining = set(itertools.product(SLOTS, SLOTS, BITS, KEYS, SLOTS[1:], SLOTS, BITS))
    counts = dict.fromkeys(('0', '1', '2', '3'), 0)
    checks, faults = [], {}
    for line in data.decode('ascii').splitlines():
        label, *fields = line.split()
        require(len(fields) == 14, 'Malformed nested-owner observation')
        x, y, mx, my, gate, key, amount, expected, bit, reason = fields[:10]
        if label == 'check':
            require([mx, my] == [str(v in ('1', MAX)).lower() for v in (x, y)],
                    'Initial index does not match the initial rows')
            case = (x, y, gate, key, amount, expected, bit)
            require(case in remaining and reason in counts, 'Duplicate or invalid observation')
            remaining.remove(case)
            counts[reason] += 1
        else:
            require(label not in faults and CONTROLS.get(label) == ' '.join(fields),
                    'Wrong or repeated negative control')
        step = (f'(Observed {book(fields[:4])} {book(fields[10:])} {key} {amount} '
                f'{gate} {slot(expected)} {bit} {reason})')
        if label == 'check':
            checks.append(step)
        else:
            faults[label] = step
    require(not remaining and faults.keys() == CONTROLS.keys(), 'Incomplete native coverage')
    require(list(counts.values()) == [96, 768, 576, 96], 'Unexpected acceptance or refusal counts')
    return checks, faults, counts


def validate(proof):
    require(proof['status'] == 'inductive' and proof['importable'] is False,
            f"Owner index induction failed: {proof.get('error', proof['status'])}")
    require([(r['name'], r['expected']) for r in proof['results']] == OBLIGATIONS,
            'Incomplete owner index induction')
    for row in proof['results']:
        require(row['actual'] == row['expected'] and row['passed'] is True
                and (row['actual'] != 'sat' or 'witness' in row),
                f"Invalid obligation result for {row['name']}")


def check(path, output):
    data = path.read_bytes()
    checks, faults, counts = observations(data)
    proof = induct.run(MODEL, MODULES, COVERS, output, PLAN)
    validate(proof)
    sources = {p: p.read_bytes() for p in [*MODULES, MODEL]}
    require([i['sha256'] for i in proof['inputs']] == [induct.digest(b) for b in sources.values()],
            'Index model changed during comparison')
    source = induct.definitions(sources, induct.cover_goals(COVERS), PLAN)
    # A single mismatch makes the conjunction false. Use separate queries for
    # the negative controls so that one failure cannot mask a vacuous model.
    source += '(push)\n(assert (not (and\n' + '\n'.join(checks) + ')))\n(check-sat)\n(pop)\n'
    for name in CONTROLS:
        source += f'(push)\n(assert (not {faults[name]}))\n(check-sat)\n(pop)\n'
    result, evidence = induct.solve(proof['solver'], output, 'native', source)
    require(result.splitlines() == ['unsat', 'sat', 'sat'],
            'Native observations or designated counterexamples disagree with the owner index model')
    require(path.read_bytes() == data and proof['solver'] == induct.identity(),
            'Solver or native observations changed during comparison')
    return dict(
        name='NestedOwnerIndex', importable=False,
        invariant='Nonnegative balances. The set contains exactly the keys with positive balances.',
        scope='Inductive SMT model over arbitrary finite histories. Finite, single-step native comparison.',
        preconditions=['Empty initial model. Native seeds satisfy the index invariant.',
                       'Distinct Nyxus owners. Stable gate. One unlogged Store dispatch per native seed.'],
        exclusions=['General SDK or app refinement', 'Other operations, storage engines and sizes',
                    'Borrow failures, traps, rollback, persistence across upgrades and installed Wasm'],
        bounds=dict(keys=list(KEYS), rowValues=list(SLOTS[1:]), absent=True, gate=[False, True],
                    expectedMembership=[False, True], nativeStepsPerCase=1),
        induction=dict(status=proof['status'], solver=proof['solver'], target=proof['target'],
                       runnerSha256=proof['runnerSha256'],
                       inputs={str(p.relative_to(PROOFS)): induct.digest(b) for p, b in sources.items()},
                       obligations=[{k: row[k] for k in ('name', 'actual', 'querySha256', 'logSha256')}
                                    for row in proof['results']]),
        native=dict(checked=len(checks), accepted=counts['0'], closed=counts['1'],
                    staleRow=counts['2'], staleMembership=counts['3'],
                    rejectedControls=list(CONTROLS), observationsSha256=induct.digest(data),
                    querySha256=evidence['querySha256'], logSha256=evidence['logSha256']))


if __name__ == '__main__':
    print(json.dumps(check(Path('observations.txt'), Path('index-proof'))))
