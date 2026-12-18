#!/usr/bin/env python3
"""Check the ICRC-1/2 ledger model and designated faults."""
import argparse
import json
from pathlib import Path
import re
import subprocess
import tomllib

import app_kit
import async_delivery
from async_delivery import digest, require, validate

PROOFS = Path(__file__).resolve().parents[1] / 'proofs/icrc-ledger'
MANIFEST = Path(__file__).with_suffix('.toml')
FILES = ('ICRCLedger.tla', 'LedgerDesk.tla', 'LedgerDesk.cfg')
INVARIANTS = ('RefusalFrame', 'Dedup', 'Clock', 'Authority', 'Receipt',
              'Balances', 'Allowances', 'Supply', 'Justified')
# Require the intended number of submitted operations, including refusals.
WITNESSES = {
    'NeverAgeSplit': 1, 'NeverAliasPair': 2, 'NeverSpent': 2, 'NeverRace': 3,
    'NeverDuplicate': 3, 'NeverExpired': 2, 'NeverUntagged': 2, 'NeverDifferentCaller': 2,
    'NeverRenewed': 2, 'NeverFeeShort': 2, 'NeverRevoke': 2, 'NeverOverBalance': 1,
    'NeverBadFeeAndOld': 1, 'NeverSelfAndBadFee': 1,
}
FAULTS = {
    'DropMemo': ('Dedup', 2), 'DropCaller': ('Dedup', 2), 'BlindReset': ('Authority', 3),
    'AliasSpender': ('Authority', 2), 'SpendExpired': ('Authority', 2),
    'AliasOwner': ('Authority', 2), 'AllowOld': ('Clock', 1), 'LeakFee': ('RefusalFrame', 1),
    'FreeSpendFee': ('Allowances', 2), 'DoubleCredit': ('Balances', 1),
    'OverfundGrant': ('Justified', 1), 'WrongIndex': ('Dedup', 2),
    'AgeBeforeFee': ('Clock', 1), 'FeeBeforeSelf': ('Clock', 1),
}
MISSING_ACCOUNTS = {
    'MissingPayee': 'L!Transfer(Nil, Missing, 2, Nil, 0, 2)',
    'MissingSpender': 'L!Approve(Nil, Missing, 4, Nil, Nil, Nil, 0, 2)',
    'MissingPullPayee': 'L!TransferFrom(Nil, Alice, Missing, 2, Nil, 0, 2)',
}


def inputs():
    return [Path(__file__), Path(app_kit.__file__), Path(async_delivery.__file__), async_delivery.RESULTS, MANIFEST,
            *(PROOFS / name for name in FILES)]


def audit_source():
    pins = tomllib.loads(MANIFEST.read_text())
    require(set(pins['files']) == set(FILES)
            == {p.name for p in PROOFS.iterdir() if p.suffix in ('.tla', '.cfg')},
            'Ledger model inventory changed')
    modules = {}
    for name in FILES:
        path = PROOFS / name
        require(path.is_file() and not path.is_symlink(), f'Expected regular file {name}')
        modules[name] = path.read_bytes()
        require(digest(modules[name]) == pins['files'][name], f'Unreviewed change to {name}')
    cfg = modules.pop('LedgerDesk.cfg').decode()
    source = modules['LedgerDesk.tla'].decode()
    require(cfg.split() == ['INIT', 'Init', 'NEXT', 'Next', 'CONSTANT', 'Fault', '=', '"None"',
                            'INVARIANTS', *INVARIANTS], 'Incorrect ledger configuration')
    require(tuple(re.findall(r'^(Never\w+) ==', source, re.M)) == tuple(WITNESSES)
            and tuple(re.findall(r'Fault = "(\w+)"', source)) == tuple(FAULTS),
            'Ledger witnesses or controls changed')
    tools = {path.name: digest(path.read_bytes()) for path in inputs() if path.parent != PROOFS}
    return modules, cfg, pins['jar_sha256'], tools


def cases(cfg):
    yield 'Safety', cfg, None, 0
    for name, depth in WITNESSES.items():
        yield name, cfg + name + '\n', name, depth
    for name, (target, depth) in FAULTS.items():
        yield name, cfg.replace('"None"', f'"{name}"'), target, depth


def check(name, expected, depth, code, transcript):
    row = validate(name, expected, code, transcript)
    require('Finished in ' in transcript and row['actions'] == ['Submit'] * depth,
            f'{name}: truncated output or wrong sequence')
    if not expected:
        require((row['statesGenerated'], row['distinctStates']) == (485, 264)
                and 'The depth of the complete state graph search is 4.' in transcript,
                'Ledger state census changed')
        return dict(row, outcome='bounded')
    return dict(row, outcome='witness' if name in WITNESSES else 'control')


def check_domain_error(name, code, transcript):
    errors = re.findall(r'^Error: (.*)$', transcript, re.M)
    require(code == 10 and len(errors) == 1
            and re.fullmatch(rf'Evaluating assumption line 4, col 8 to line 4, col \d+ of module {name} failed\.',
                             errors[0])
            and 'The first argument of Assert evaluated to FALSE; the second argument was:\n'
                '"ICRCLedger requires every account in the initial balances"\n' in transcript
            and 'Computing initial states' not in transcript and 'Finished in ' in transcript,
            f'{name}: missing account-domain assertion')


def run(jar, output):
    snapshot = audit_source()
    modules, cfg, pin, tools = snapshot
    require(digest(jar.read_bytes()) == pin, 'TLC jar digest mismatch')
    output.mkdir(parents=True, exist_ok=False)
    results = []
    for name, settings, expected, depth in cases(cfg):
        code, transcript = app_kit.execute(jar, output, modules, 'LedgerDesk', name, settings)
        row = check(name, expected, depth, code, transcript)
        print(f"{name}: {row['outcome']}, {row['distinctStates']} distinct states", flush=True)
        results.append(dict(row, configSha256=digest(settings.encode())))
    # A missing destination previously made EXCEPT ignore the credit or
    # grant. Require the exact domain diagnostic before exploration starts.
    for name, arg in MISSING_ACCOUNTS.items():
        probe = f'''---- MODULE {name} ----
EXTENDS LedgerDesk
Missing == L!Account("unlisted", Nil)
ASSUME L!Apply(L!Start(Initial), Policy, 2, "alice", {arg}).status = "Ok"
====
'''.encode()
        code, transcript = app_kit.execute(jar, output, {**modules, name + '.tla': probe}, name, name, cfg)
        check_domain_error(name, code, transcript)
        print(f'{name}: expected account-domain assertion', flush=True)
        results.append(dict(case=name, outcome='preflight control', exitCode=code, probeSha256=digest(probe)))
    require(snapshot == audit_source() and digest(jar.read_bytes()) == pin,
            'Model or verifier changed during execution')
    report = dict(schema=1, status='bounded', module='LedgerDesk', importable=False,
                  scope='ICRC-1/2 model only, five accounts, up to three submissions',
                  invariants=INVARIANTS, jarSha256=pin, toolSha256=tools,
                  sourceSha256={k: digest(v) for k, v in modules.items()},
                  configSha256=digest(cfg.encode()), results=results)
    (output / 'summary.json').write_text(json.dumps(report, indent=2) + '\n')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--jar', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    try:
        run(args.jar.resolve(), args.output.resolve())
    except (ValueError, OSError, subprocess.SubprocessError) as error:
        parser.exit(1, f'ICRC ledger check failed: {error}. See {args.output}\n')
