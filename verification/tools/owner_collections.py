#!/usr/bin/env python3
"""Check owner Map/Set laws and independently compare native SDK observations."""

import argparse
import itertools
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

import sdk_contracts as sdk
from sdk_contracts import require, sha

ROOT = Path(__file__).resolve().parents[2]
PROOF = Path(__file__).resolve().parents[1] / 'proofs/owner-collections'
FILES = {
    'Ledger.smt2': '8571363219ab07cb0777ce100ec69901da3195e1cd208d934171b45396a07822',
    'OwnerCollections.smt2': 'd3ae6d37542a04e96aa59ec30e93e2e44cb2f9567bb6e7cb31a601143c9cc2ad',
    'claims.smt2': 'd6b0a9e0a0d003ff90e8f9840c97a05eb08ce5b55c791c9130c31d0a00608f05',
    'ledger.rs': '043ce038d61bfa67f5be06eaa4135745f982de2b06caba1a12ca9065a168416e',
    'native.rs': 'aba7a56ba07186082284d3bec20c01b359790d1057ae0b8ce0dbf9cf5456dab2',
}
VERSION = 'Z3 version 4.15.4 - 64 bit'
PRODUCER_Z3 = '83c45d593a796f35d053a2e6830e8f56f6068e2b9311ca933d423a05eb372037'
LAWS = ('Refusal', 'Frame', 'Map', 'Membership', 'PrefixBase', 'PrefixStep',
        'RankBase', 'RankStep', 'Transfer', 'PairInstall', 'LedgerAdmission', 'LedgerRefusals',
        'LedgerFrame', 'LedgerIndex', 'LedgerBalances', 'LedgerPair', 'LedgerPlan', 'LedgerSupply', 'LedgerRoundTrip')
COVERS = ('CanTransfer', 'CanRefuse', 'CanInsert', 'CanEdit', 'CanRemove', 'CanMark', 'CanUnmark',
          'CanMove', 'CanOverflow', 'CanClearStoredZero', 'CanKeepMembership')
# One exact change and one designated counterexample query per control.
CONTROLS = {
    'writable-refusal': ('Refusal', '(ite (not allow) b', '(ite false b'),
    'overwrite-neighbor': ('Frame', '(store (ocMap b) k OCEmpty)',
                           '(store (store (ocMap b) k OCEmpty) (+ k 1) OCEmpty)'),
    'edit-absent': ('Map', '(ite (ocHas b k)\n', '(ite true\n'),
    'stale-member': ('Membership', '(store (ocSet b) k false)', '(ocSet b)'),
    'inclusive-rank': ('PrefixStep', '(< k n)', '(<= k n)'),
    'negative-size': ('RankBase', '(ite (ocHas b i) 1 0)', '(ite (ocHas b i) (- 1) 0)'),
    'extra-credit': ('Transfer', '(+ (ocBalance debit j) amount)', '(+ (ocBalance debit j) amount 1)'),
    'write-alias': ('PairInstall', '(and accepted (distinct src dst))', 'accepted'),
    'swap-slots': ('LedgerPair', '(ocWriteRow b src x) dst y', '(ocWriteRow b src y) dst x'),
    'wrong-edit': ('LedgerPlan', '(OCEdit remaining)', '(OCEdit credited)'),
    'skip-stored-zero': ('LedgerPlan', '(= (ocBalance b j) 0)', '(not (ocHas b j))'),
    'skip-overflow': ('LedgerAdmission', '(ocU64 (+ (ocBalance b dst) units))', 'true'),
    'wrong-denial': ('LedgerRefusals', '(= src dst) SameAccount', '(= src dst) Zero'),
    'keep-spent': ('LedgerBalances', '(ite (= v 0) OCRemove (OCPut v))', '(OCPut v)'),
    'stale-index': ('LedgerIndex', '(ite (= v 0) OCLeave OCJoin)', 'OCJoin'),
    'overpay': ('LedgerSupply', 'dst (+ (ocBalance b dst) units))', 'dst (+ (ocBalance b dst) units 1))'),
    'claim-slot-equality': ('LedgerRoundTrip',
                            '(ite (= (ocRead b j) (OCValue 0)) (ocApply b j OCRemove true) b)', 'b'),
}


def inputs():
    return [Path(__file__), *(PROOF / name for name in FILES), *sdk.inputs()]


def reviewed():
    for name, expected in FILES.items():
        path = PROOF / name
        require(not path.is_symlink() and sha(path) == expected, f'Unreviewed owner proof input {name}')
    library = (PROOF / 'OwnerCollections.smt2').read_text() + (PROOF / 'Ledger.smt2').read_text()
    return library, (PROOF / 'claims.smt2').read_text()


def audit_source():
    reviewed()
    return sdk.audit_source()


def solver_identity(native):
    executable = shutil.which('z3')
    require(executable, 'Provision Z3 4.15.4 on PATH')
    path = Path(executable).resolve()
    version = subprocess.check_output([path, '-version'], timeout=10, text=True).strip()
    require(version == VERSION, f'Unexpected Z3 version {version}')
    digest = sha(path)
    require(not native or digest == PRODUCER_Z3, 'Unreviewed native producer Z3 binary')
    return dict(path=str(path), version=version, sha256=digest)


def solve(solver, output, name, model, queries):
    # Every solver invocation gets a fresh context. Check exact answers in
    # order, including covers. Extra output and unknown both fail the run.
    source = output / f'{name}.smt2'
    source.write_text(model + ''.join(
        f'\n(push)\n(assert {term})\n(check-sat)\n(pop)\n' for term, _ in queries))
    result = subprocess.run([solver['path'], '-smt2', source], text=True, timeout=60,
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    log = output / f'{name}.log'
    log.write_text(result.stdout)
    expected = [answer for _, answer in queries]
    require(result.returncode == 0 and result.stdout.splitlines() == expected,
            f'Unexpected {name} solver result, see {log}')


def check_model(solver, output, library, claims):
    source = library + claims
    queries = [(f'(not {law})', 'unsat') for law in LAWS] + [(cover, 'sat') for cover in COVERS]
    solve(solver, output, 'laws', source, queries)
    for name, (law, old, new) in CONTROLS.items():
        require(source.count(old) == 1, f'Ambiguous control {name}')
        solve(solver, output, name, source.replace(old, new), [(f'(not {law})', 'sat')])
    return dict(laws=list(LAWS), reachable=list(COVERS), counterexamples=list(CONTROLS))


MAX = str(2**64 - 1)
KEYS = ('0', str(2**63 + 21), MAX)
BOOL = ('true', 'false')
SLOTS = ('empty', '0', '1', MAX)
OPS = ('(OCPut 0)', '(OCPut 1)', f'(OCPut {MAX})', 'OCRemove',
       '(OCEdit 0)', '(OCEdit 1)', f'(OCEdit {MAX})', 'OCJoin', 'OCLeave')
# Bind the measured input at k. All other keys in background stay symbolic.
OBSERVE = """
(declare-const background OCBook)
(define-fun agrees ((k Int) (op OCOp) (allow Bool) (x OCSlot) (m Bool)
                    (ret OCReply) (y OCSlot) (n Bool)) Bool
  (let ((b (OCBookOf (store (ocMap background) k x) (store (ocSet background) k m))))
    (let ((a (ocApply b k op allow)))
      (and (= ret (ocReply b k op allow)) (= y (ocRead a k)) (= n (ocMember a k))))))
"""


def slot(value):
    require(value in SLOTS, 'Unexpected observed slot')
    return 'OCEmpty' if value == 'empty' else f'(OCValue {value})'


def observation_query(text):
    remaining = set(itertools.product(KEYS, map(str, range(len(OPS))), BOOL, SLOTS, BOOL))
    terms = []
    for line in text.splitlines():
        key, index, allowed, before, marked, reply, after, member = line.split()
        case = (key, index, allowed, before, marked)
        require(case in remaining and member in BOOL, f'Unexpected or duplicate observation {line}')
        remaining.remove(case)
        result = ('OCRefused' if reply == 'refused' else
                  f'(OCChanged {reply})' if reply in BOOL else f'(OCOld {slot(reply)})')
        terms.append(f'(agrees {key} {OPS[int(index)]} {allowed} {slot(before)} {marked} '
                     f'{result} {slot(after)} {member})')
    require(not remaining, f'Missing {len(remaining)} point observations')
    return '(not (and\n' + '\n'.join(terms) + '))'


AMOUNTS = ('0', '1', str(2**64 - 2), MAX)
STATUSES = ('Sent', 'SameAccount', 'Zero', 'Insufficient', 'Overflow')
LEDGER_FAULTS = {
    # Pin the intended bad poststate. An unrelated mismatch must not count.
    'Reversed': ('1', '1', 'empty', '1', 'Sent', '2', 'empty', 'empty', 'true', 'false', 'false'),
    'StaleIndex': ('1', 'empty', 'empty', '1', 'Sent', 'empty', '1', 'empty', 'true', 'false', 'false'),
    'RefusalWrite': ('1', 'empty', 'empty', '0', 'Zero', '1', 'empty', '1', 'true', 'false', 'false'),
}
# An independent prestate constructor avoids using the write under test to
# specify the initial ledger. Preserve the distinction between absent and zero.
LEDGER_OBSERVE = f"""
(declare-const background OCBook)
(define-fun seed ((b OCBook) (k Int) (s OCSlot)) OCBook
  (OCBookOf (store (ocMap b) k s)
            (store (ocSet b) k (and (distinct s OCEmpty) (> (ocAmount s) 0)))))
(define-fun matches ((x OCSlot) (y OCSlot) (z OCSlot)
                     (src Int) (dst Int) (units Int) (reply OCStatus)
                     (xx OCSlot) (yy OCSlot) (zz OCSlot)
                     (mx Bool) (my Bool) (mz Bool)) Bool
  (let ((b (seed (seed (seed background {KEYS[0]} x) {KEYS[1]} y) {KEYS[2]} z)))
    (let ((a (ocTransfer b src dst units)))
      (and (= reply (ocStatus b src dst units))
           (= xx (ocRead a {KEYS[0]})) (= mx (ocMember a {KEYS[0]}))
           (= yy (ocRead a {KEYS[1]})) (= my (ocMember a {KEYS[1]}))
           (= zz (ocRead a {KEYS[2]})) (= mz (ocMember a {KEYS[2]}))))))
"""


def ledger_slot(value):
    if value == 'empty':
        return 'OCEmpty'
    require(len(value) <= 20 and value.isascii() and value.isdecimal() and
            str(int(value)) == value and int(value) <= int(MAX), 'Invalid ledger value')
    return f'(OCValue {value})'


def ledger_queries(text):
    remaining = set(itertools.product(BOOL, SLOTS, SLOTS, SLOTS, KEYS, KEYS, AMOUNTS))
    count = len(remaining)
    faults, terms = {}, set()
    outcomes = dict.fromkeys(STATUSES, 0)
    for line in text.splitlines():
        fault, busy, x, y, z, src, dst, units, reply, xx, yy, zz, mx, my, mz = line.split()
        case = (busy, x, y, z, src, dst, units)
        require(reply in STATUSES and all(flag in BOOL for flag in (mx, my, mz)),
                f'Invalid ledger observation {line}')
        if fault == 'None':
            require(case in remaining, f'Unexpected or duplicate ledger case {line}')
            remaining.remove(case)
            outcomes[reply] += 1
        else:
            actual = (x, y, z, units, reply, xx, yy, zz, mx, my, mz)
            require(fault not in faults and LEDGER_FAULTS.get(fault) == actual
                    and (busy, src, dst) == ('true', *KEYS[:2]), f'Unexpected ledger control {line}')
        term = (f'(matches {slot(x)} {slot(y)} {slot(z)} {src} {dst} {units} {reply} '
                f'{ledger_slot(xx)} {ledger_slot(yy)} {ledger_slot(zz)} {mx} {my} {mz})')
        if fault == 'None':
            terms.add(term)
        else:
            faults[fault] = term
    require(not remaining and faults.keys() == LEDGER_FAULTS.keys(), 'Incomplete ledger census')
    require(all(outcomes.values()), 'Ledger outcome was never observed')
    # Collapse identical observations only. A difference between sparse and
    # populated owners leaves both terms in the conjunction and is checked.
    queries = [('(not (and\n' + '\n'.join(sorted(terms)) + '))', 'unsat')]
    queries.extend((f'(not {faults[name]})', 'sat') for name in LEDGER_FAULTS)
    return queries, dict(cases=count, outcomes=outcomes, projections=len(terms),
                         inverseTransfers=outcomes['Sent'], counterexamples=list(LEDGER_FAULTS))


def check_native(solver, output, library, spec):
    sdk.check_toolchain(spec)
    name = 'owner-collections-native'
    with tempfile.TemporaryDirectory(dir=output) as temp:
        stage = Path(temp)
        env = dict(os.environ, RUSTUP_AUTO_INSTALL='0', CARGO_NET_OFFLINE='true',
                   RUSTC=shutil.which('rustc'), CARGO_TARGET_DIR=str(stage / 'target'),
                   TMPDIR=str(stage), OWNER_OBSERVATIONS=str(output))
        for key in list(env):
            if key in ('RUSTFLAGS', 'CARGO_ENCODED_RUSTFLAGS', 'RUSTC_WRAPPER', 'RUSTC_WORKSPACE_WRAPPER') or (
                    key.startswith(('CARGO_TARGET_', 'CARGO_PROFILE_')) and key != 'CARGO_TARGET_DIR'):
                env.pop(key)
        manifest = sdk.stage_caller(spec, env, output, stage / name, name, PROOF / 'native.rs',
                                    ('cdk-rsx-collections', 'cdk-rsx-engine-hylix', 'cdk-rsx-platform',
                                     'cdk-rsx-store', 'cdk-rsx-rechain'), patches=('ic-certification',))
        ledger = manifest.with_name('ledger.rs')
        shutil.copyfile(PROOF / 'ledger.rs', ledger)
        lock = manifest.with_name('Cargo.lock')
        resolution = sha(lock)
        sdk.run_cases(dict(package=name, target='lib', tests=['nyxus_owner', 'hylix_owner', 'ledger::transfer']),
                      manifest, spec['target'], env, output)
        require(sha(lock) == resolution and sha(manifest.with_name('lib.rs')) == FILES['native.rs']
                and sha(ledger) == FILES['ledger.rs'],
                'Native consumer changed during execution')
    reports = {}
    for engine in ('nyxus', 'hylix'):
        rows = (output / f'{engine}.txt').read_text()
        old = '0 0 false 0 false refused 0 false'
        require(rows.splitlines().count(old) == 1, f'Missing {engine} refusal control')
        altered = rows.replace(old, '0 0 false 0 false refused 1 false')
        solve(solver, output, engine, library + OBSERVE, [
            (observation_query(rows), 'unsat'), (observation_query(altered), 'sat')])
        observations = output / f'{engine}-ledger.txt'
        queries, stats = ledger_queries(observations.read_text())
        solve(solver, output, f'{engine}-ledger', library + LEDGER_OBSERVE, queries)
        stats['observationsSha256'] = sha(observations)
        stats['routes'] = ['Rechain', 'Store']
        reports[engine] = dict(steps=55296, pointProjections=len(rows.splitlines()), ledger=stats,
                               observationsSha256=sha(output / f'{engine}.txt'))
    sdk.check_toolchain(spec)
    return dict(engines=reports, target=spec['target'], toolchain=spec['toolchain'],
                sdkSha256=spec['sdkSha256'], callerLockSha256=resolution)


def run(operation, output):
    native = operation == 'check'
    library, claims = reviewed()
    spec = sdk.audit_source() if native else None
    runners = [Path(__file__), Path(sdk.__file__)]
    tools = {path.name: sha(path) for path in runners}
    solver = solver_identity(native)
    output.mkdir(parents=True, exist_ok=False)
    report = dict(schemaVersion=1, operation=operation, inputs=FILES, tools=tools, solver=solver,
                  importable=False, model=check_model(solver, output, library, claims))
    if native:
        report['native'] = check_native(solver, output, library, spec)
        require(spec == sdk.audit_source(), 'SDK inputs changed during execution')
    require((library, claims) == reviewed() and solver_identity(native) == solver,
            'Model or solver changed during execution')
    require(tools == {path.name: sha(path) for path in runners}, 'Runner changed during execution')
    (output / 'summary.json').write_text(json.dumps(report, indent=2) + '\n')
    print(output / 'summary.json')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('operation', choices=('model', 'check'))
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    try:
        run(args.operation, args.output.resolve())
    except (ValueError, KeyError, OSError, subprocess.SubprocessError) as error:
        parser.exit(1, f'Owner collections check refused: {error}\n')
