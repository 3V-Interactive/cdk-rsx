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

import tlc_result
from tlc_result import require

ROOT = Path(__file__).resolve().parents[2]
PROOF = Path(__file__).resolve().parents[1] / 'proofs/owner-collections'
FILES = {
    'Ledger.smt2': '8571363219ab07cb0777ce100ec69901da3195e1cd208d934171b45396a07822',
    'Ordered.smt2': 'baccd6c0abc68b6f5ca5578f55bb658f0231834140ffa75f324fa677b78dd85b',
    'OwnerCollections.smt2': 'd3ae6d37542a04e96aa59ec30e93e2e44cb2f9567bb6e7cb31a601143c9cc2ad',
    'claims.smt2': 'a5bffb02b73691f126764c15e72e60a386586b4c194fe54d8dff7605ec3a4872',
    'ledger.rs': '715d6f6c8502929176474ccd1ebf7c74c403d364e7e21e93a2983a6cbd3ccd52',
    'native.rs': '63fdaa737e3d436f4ab16950fae921e6a31a7016e409a123d4a22fae38c33b7c',
    'ordered.rs': 'd7c97509c4d2491729373466e4a9260e97d75b7a0d8a21f1053c8bf1571be55d',
}
VERSION = 'Z3 version 4.15.4 - 64 bit'
# Hash the executable itself. The hosted installer separately pins the wheel.
PRODUCER_Z3 = frozenset({
    '83c45d593a796f35d053a2e6830e8f56f6068e2b9311ca933d423a05eb372037',  # Nix
    '1bfaf5bbe81fd0b7800500ee08eef426aaabe18f8b9c4c4c32adffcd72f86cd5',  # Linux x86_64 wheel
})
LAWS = ('Refusal', 'Frame', 'Map', 'Membership', 'PrefixBase', 'PrefixStep',
        'RankBase', 'RankStep', 'Transfer', 'PairInstall', 'LedgerAdmission', 'LedgerRefusals',
        'LedgerFrame', 'LedgerIndex', 'LedgerBalances', 'LedgerPair', 'LedgerPlan', 'LedgerSupply', 'LedgerRoundTrip',
        'RangeExact', 'FirstBase', 'FirstStep', 'FirstExists', 'FirstUnique', 'FirstFrame', 'PopFrame',
        'PopProgress', 'PriceOrder', 'PriceLimit', 'PricePriority')
COVERS = ('CanTransfer', 'CanRefuse', 'CanInsert', 'CanEdit', 'CanRemove', 'CanMark', 'CanUnmark',
          'CanMove', 'CanOverflow', 'CanClearStoredZero', 'CanKeepMembership',
          'CanScanEmpty', 'CanScanZero', 'CanPopMember', 'CanBidTie', 'CanAskImprovement')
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
    'exclude-lower': ('RangeExact', '(>= i x)', '(> i x)'),
    'include-upper': ('RangeExact', '(< i x)', '(<= i x)'),
    'replace-first': ('FirstStep', '(and (= best OCNone) (ocHit b w i))', '(ocHit b w i)'),
    'skip-first': ('FirstStep', '(OCKey i) best)', 'best best)'),
    'keep-popped': ('PopProgress', 'OCRemove OCLeave) true)', 'OCRemove OCLeave) false)'),
    'reverse-bid-time': ('PriceOrder', '4294967296) arrival)', '4294967296) (ite bid (- 4294967295 arrival) arrival))'),
    'drop-last-arrival': ('PriceLimit', 'OCIncluded (ocPriceKey bid limit', 'OCExcluded (ocPriceKey bid limit'),
    'worst-bid': ('PricePriority', '(ite bid (- 4294967295 price) price)', 'price'),
}


def sha(path):
    return tlc_result.digest(path.read_bytes())


def inputs():
    import sdk_contracts as sdk
    return [Path(__file__), Path(tlc_result.__file__), *(PROOF / name for name in FILES), *sdk.inputs()]


def reviewed():
    for name, expected in FILES.items():
        path = PROOF / name
        require(not path.is_symlink() and sha(path) == expected, f'Unreviewed owner proof input {name}')
    library = ''.join((PROOF / file).read_text() for file in ('OwnerCollections.smt2', 'Ledger.smt2', 'Ordered.smt2'))
    return library, (PROOF / 'claims.smt2').read_text()


def audit_source():
    import sdk_contracts as sdk
    reviewed()
    return sdk.audit_source()


def solver_identity(native):
    executable = shutil.which('z3')
    require(executable, 'Provision Z3 4.15.4 on PATH')
    path = Path(executable).resolve()
    version = subprocess.check_output([path, '-version'], timeout=10, text=True).strip()
    require(version == VERSION, f'Unexpected Z3 version {version}')
    digest = sha(path)
    require(not native or digest in PRODUCER_Z3, 'Unreviewed native producer Z3 binary')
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
# Bind the measured input at k. Ask whether any other key can change
# in the logical operation, including keys outside the native population.
OBSERVE = """
(declare-const background OCBook)
(declare-const other Int)
(define-fun agrees ((k Int) (op OCOp) (allow Bool) (x OCSlot) (m Bool)
                    (ret OCReply) (y OCSlot) (n Bool)) Bool
  (let ((b (OCBookOf (store (ocMap background) k x) (store (ocSet background) k m))))
    (let ((a (ocApply b k op allow)))
      (and (= ret (ocReply b k op allow)) (= y (ocRead a k)) (= n (ocMember a k))
           (=> (distinct other k)
               (and (= (ocRead a other) (ocRead b other))
                    (= (ocMember a other) (ocMember b other))))))))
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


def unsigned(value):
    require(len(value) <= 20 and value.isascii() and value.isdecimal() and
            str(int(value)) == value and int(value) <= int(MAX), 'Invalid unsigned value')
    return value


def ledger_slot(value):
    return 'OCEmpty' if value == 'empty' else f'(OCValue {unsigned(value)})'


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


U32 = 2**32 - 1
BOOKS = ((0, 0), (0, 1), (5, 6), (1, 3), (0, 6), (0, 46))
# (price, arrival, optional quantity, membership). Order by economic
# priority independently of both Rust's bit packing and ocPriceKey.
ORDERS = [(0, 0, 0, False), (7, 1, int(MAX), True), (7, U32, 2, True),
          (U32, 0, None, True), (U32, U32, 4, False), (0, U32, None, True)]
ORDERS.extend((7, i - 3, i, i % 4 != 0) for i in range(6, 46))
ORDERED_OBSERVE = """
(declare-datatype Entries (End (Entry (keyOf Int) (amountOf Int) (rest Entries))))
(define-fun emptyBook () OCBook
  (OCBookOf ((as const (Array Int OCSlot)) OCEmpty) ((as const (Array Int Bool)) false)))
(define-fun seed ((b OCBook) (k Int) (s OCSlot) (m Bool)) OCBook
  (OCBookOf (store (ocMap b) k s) (store (ocSet b) k m)))
(define-fun prepend ((b OCBook) (w OCWindow) (i Int) (tail Entries)) Entries
  (ite (ocHit b w i) (Entry i (ite (= (ocTree w) OCRows) (ocBalance b i) 0) tail) tail))
(define-fun head ((b OCBook) (w OCWindow) (h OCChoice)) Entries
  (ite (= h OCNone) End (prepend b w (ocKey h) End)))
"""


def ordered_model(bid, start, end):
    # Enumerate exactly the support of the initial arrays. Neither read
    # nor pop can create a key, so all skipped scan steps are no-ops.
    book = 'emptyBook'
    keys = []
    for p, t, v, mark in sorted(ORDERS[start:end], key=lambda x: (-x[0] if bid == 'true' else x[0], x[1])):
        key = f'(ocPriceKey {bid} {p} {t})'
        keys.append(key)
        slot = 'OCEmpty' if v is None else f'(OCValue {v})'
        book = f'(seed {book} {key} {slot} {str(mark).lower()})'

    def scan(window):
        first = 'OCNone'
        for key in keys:
            first = f'(ocScan b {window} {first} {key})'
        return first

    def entries(window):
        tail = 'End'
        for key in reversed(keys):
            tail = f'(prepend a {window} {key} {tail})'
        return tail

    return f"""
(define-fun check_{bid}_{start}_{end}
    ((w OCWindow) (pop Bool) (x Entries) (y Entries) (rows Entries) (members Entries)) Bool
  (let ((b {book}) (s (OCRange OCMembers (ocLow w) (ocHigh w))))
    (let ((r {scan('w')}) (m {scan('s')}))
      (let ((a (ite pop (ocPop (ocPop b w r) s m) b)))
        (and (= x (head b w r)) (= y (head b s m))
             (= rows {entries('w')}) (= members {entries('s')}))))))
"""


def ordered_windows(bid):
    ticks = U32 - 7 if bid == 'true' else 7
    bounds = [(None, 'Unbounded')]
    for key in (0, 2**63, 2**32 * ticks + 1, 2**32 * ticks + 2, 2**32 * ticks + U32, int(MAX)):
        bounds.extend([(key, kind) for kind in ('Included', 'Excluded')])
    windows = {}
    for i, (low, left) in enumerate(bounds):
        for j, (high, right) in enumerate(bounds):
            if low is not None and high is not None:
                if low > high or (low == high and left == right == 'Excluded'):
                    continue
            lower = 'OCUnbounded' if low is None else f'(OC{left} {low})'
            upper = 'OCUnbounded' if high is None else f'(OC{right} {high})'
            windows[f'r{i}.{j}'] = f'(OCRange OCRows {lower} {upper})'
    for limit in (0, 6, 7, 8, U32):
        windows[f'm{limit}'] = f'(ocCrossing {bid} {limit})'
    windows['pop'] = windows['r0.0']
    return windows


def entries_term(text, rows):
    items = text.split(',')
    require(items.pop() == '-' and len(items) <= len(ORDERS), 'Invalid ordered sequence')
    term = 'End'
    for item in reversed(items):
        key, value = item.split(':') if rows else (item, '0')
        term = f'(Entry {unsigned(key)} {unsigned(value)} {term})'
    return term


# Pin every field of a bad read to the intended real mutation on the
# two tied orders. The last two controls retain a correct first map row.
def ordered_faults():
    a, b = 7 * 2**32 + 1, 8 * 2**32 - 1
    c, d = (U32 - 7) * 2**32 + 1, (U32 - 6) * 2**32 - 1
    return {
        'Skip': ('r5.0', f'false 1 3 Skip {a}:{MAX},- {b},- {a}:{MAX},{b}:2,- {b},-'),
        'Late': ('r0.0', f'true 1 3 Late {d}:2,- {c},- {c}:{MAX},{d}:2,- {c},{d},-'),
        'Limit': ('m7', f'true 1 3 Limit {c}:{MAX},- {c},- {c}:{MAX},- {c},-'),
        'WrongPop': ('pop', f'false 1 3 WrongPop {a}:{MAX},- {a},- {a}:{MAX},- {b},-'),
    }


def ordered_queries(text):
    windows = {bid: ordered_windows(bid) for bid in BOOL}
    books = [(bid, start, end) for bid in BOOL for start, end in BOOKS]
    model = ORDERED_OBSERVE + ''.join(ordered_model(*book) for book in books)
    remaining = {(bid, str(start), str(end), name) for bid, start, end in books for name in windows[bid]}
    controls, faults, terms = ordered_faults(), {}, []
    for line in text.splitlines():
        bid, start, end, name, x, y, rows, members = line.split()
        case = (bid, start, end, name)
        if name in controls:
            tag, expected = controls[name]
            require(name not in faults and line == expected, f'Unexpected ordered control {name}')
        else:
            require(case in remaining, f'Unexpected or duplicate ordered case {case}')
            remaining.remove(case)
            tag = name
        args = ' '.join(entries_term(field, i % 2 == 0) for i, field in enumerate((x, y, rows, members)))
        op = 'true' if tag == 'pop' else 'false'
        term = f'(check_{bid}_{start}_{end} {windows[bid][tag]} {op} {args})'
        if name in controls:
            faults[name] = term
        else:
            terms.append(term)
    require(not remaining and faults.keys() == controls.keys(), 'Incomplete ordered census')
    queries = [('(not (and\n' + '\n'.join(terms) + '))', 'unsat')]
    queries.extend((f'(not {faults[name]})', 'sat') for name in controls)
    return model, queries, dict(books=len(books), ranges=len(terms) - len(books), popPairs=len(books),
                                counterexamples=list(controls))


def check_native(solver, output, library, spec):
    import sdk_contracts as sdk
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
        modules = ('ledger.rs', 'ordered.rs')
        for file in modules:
            shutil.copyfile(PROOF / file, manifest.with_name(file))
        lock = manifest.with_name('Cargo.lock')
        resolution = sha(lock)
        tests = ['nyxus_owner', 'hylix_owner', 'hylix_internal_keys', 'ledger::transfer', 'ordered::selection']
        sdk.run_cases(dict(package=name, target='lib', tests=tests),
                      manifest, spec['target'], env, output)
        require(sha(lock) == resolution and sha(manifest.with_name('lib.rs')) == FILES['native.rs']
                and all(sha(manifest.with_name(file)) == FILES[file] for file in modules),
                'Native consumer changed during execution')
    reports = {}
    for engine in ('nyxus', 'hylix'):
        rows = (output / f'{engine}.txt').read_text()
        old = '0 0 false 0 false refused 0 false'
        require(rows.splitlines().count(old) == 1, f'Missing {engine} refusal control')
        altered = rows.replace(old, '0 0 false 0 false refused 1 false')
        query = observation_query(rows)
        solve(solver, output, engine, library + OBSERVE, [
            (query, 'unsat'), (observation_query(altered), 'sat')])
        # This control agrees on every measured reply and touched key.
        # Only the independent frame check can detect the extra deletion.
        _, old_step, bad_step = CONTROLS['overwrite-neighbor']
        require(library.count(old_step) == 1, 'Ambiguous point frame control')
        solve(solver, output, engine + '-neighbor', library.replace(old_step, bad_step) + OBSERVE,
              [(query, 'sat')])
        observations = output / f'{engine}-ledger.txt'
        queries, stats = ledger_queries(observations.read_text())
        solve(solver, output, f'{engine}-ledger', library + LEDGER_OBSERVE, queries)
        stats['observationsSha256'] = sha(observations)
        stats['routes'] = ['Rechain', 'Store']
        ordered = output / f'{engine}-ordered.txt'
        model, queries, order_stats = ordered_queries(ordered.read_text())
        solve(solver, output, f'{engine}-ordered', library + model, queries)
        order_stats['observationsSha256'] = sha(ordered)
        reports[engine] = dict(steps=55296, pointProjections=len(rows.splitlines()), ledger=stats, ordered=order_stats,
                               pointControls=['refusal-write', 'overwrite-neighbor'],
                               observationsSha256=sha(output / f'{engine}.txt'))
    reports['hylix']['internalKeys'] = dict(denseCases=4096, descendingSizes=[31, 32, 47, 48], targets=158)
    sdk.check_toolchain(spec)
    return dict(engines=reports, target=spec['target'], toolchain=spec['toolchain'],
                sdkSha256=spec['sdkSha256'], callerLockSha256=resolution)


def run(operation, output):
    native = operation == 'check'
    library, claims = reviewed()
    runners = [Path(__file__), Path(tlc_result.__file__)]
    if native:
        # Model exports contain the mathematical laws. Native qualification
        # requires the SDK source tree and its reviewed consumer inventory.
        require(Path(__file__).with_name('sdk_contracts.py').is_file(),
                'The native check needs an SDK checkout. Use model for the exported laws.')
        import sdk_contracts as sdk
        spec = sdk.audit_source()
        runners.append(Path(sdk.__file__))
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
