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
    'OwnerCollections.smt2': '92bf0c0ff6140e7c7667fef33d53037fb1b45e06f67f49afce995282bc31f4d4',
    'claims.smt2': '1fa3a333e1cf698ebab8e56997d24cf33a8bf7a29c91d89b79237fba5dcb3cec',
    'native.rs': '14e9c8167a1126dfc16a7bb0e48828a4cfce62f2ed267dd3349a579626e367ac',
}
VERSION = 'Z3 version 4.15.4 - 64 bit'
PRODUCER_Z3 = '83c45d593a796f35d053a2e6830e8f56f6068e2b9311ca933d423a05eb372037'
LAWS = ('Refusal', 'Frame', 'Map', 'Membership', 'PrefixBase', 'PrefixStep',
        'RankBase', 'RankStep', 'Transfer')
COVERS = ('CanTransfer', 'CanRefuse', 'CanInsert', 'CanEdit', 'CanRemove', 'CanMark', 'CanUnmark')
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
}


def inputs():
    return [Path(__file__), *(PROOF / name for name in FILES), *sdk.inputs()]


def reviewed():
    for name, expected in FILES.items():
        path = PROOF / name
        require(not path.is_symlink() and sha(path) == expected, f'Unreviewed owner proof input {name}')
    return (PROOF / 'OwnerCollections.smt2').read_text(), (PROOF / 'claims.smt2').read_text()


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
                                    ('cdk-rsx-collections', 'cdk-rsx-engine-hylix', 'cdk-rsx-platform'))
        lock = manifest.with_name('Cargo.lock')
        resolution = sha(lock)
        sdk.run_cases(dict(package=name, target='lib', tests=['nyxus_owner', 'hylix_owner']),
                      manifest, spec['target'], env, output)
        require(sha(lock) == resolution and sha(manifest.with_name('lib.rs')) == FILES['native.rs'],
                'Native consumer changed during execution')
    reports = {}
    for engine in ('nyxus', 'hylix'):
        rows = (output / f'{engine}.txt').read_text()
        old = '0 0 false 0 false refused 0 false'
        require(rows.splitlines().count(old) == 1, f'Missing {engine} refusal control')
        altered = rows.replace(old, '0 0 false 0 false refused 1 false')
        solve(solver, output, engine, library + OBSERVE, [
            (observation_query(rows), 'unsat'), (observation_query(altered), 'sat')])
        reports[engine] = dict(steps=55296, pointProjections=len(rows.splitlines()),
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
