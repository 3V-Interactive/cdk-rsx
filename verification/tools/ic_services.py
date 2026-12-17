#!/usr/bin/env python3
"""Check bounded IC service designs, with optional source and installed comparisons."""
import argparse
import json
from pathlib import Path
import re
import subprocess
import tomllib

import app_kit
from async_delivery import digest, require, validate

REFERENCES = Path(__file__).with_suffix('.toml')
REVIEWED = '7136d34d1e64037d7e04e213e2766e15fe89ce66a98182c35308fa14064bb20b'
COMPOSED = 'StopDuringHttp'
PROBES = {COMPOSED: 'ic-services', 'GatewayDesk': 'ic-gateway'}
# Distinct states, required reachability predicates and deliberately faulty
# variants. An invariant violation must be exactly the one named here.
DESIGNS = {
    'ManagementDesk': (1364, (
        'NeverCancelledBoth', 'NeverSplit', 'NeverReadyWins', 'NeverStoppedLater',
        'NeverStale', 'NeverFunded'), dict(
        ViewerControls='Authority', CancelAsSuccess='Resolution', RefundDeposit='Settlement',
        ImmediateStop='Drained', ExpiryFirst='Resolution', TimeoutRestarts='Resolution')),
    'OutcallDesk': (1422, (
        'NeverTransformed', 'NeverDivergence', 'NeverLate', 'NeverOversize',
        'NeverForged', 'NeverBudget', 'NeverRefund', 'NeverCleanup', 'NeverAgedQuorum'), dict(
        AllowVerb='Admission', FirstShare='Quorum', NoDedup='Once', TrustSingle='Evidence',
        ReleaseTimeout='Evidence', SpendBudget='Credit', EarlyTimeout='TimeoutEligible')),
    'GatewayDesk': (1127, (
        'NeverSameIngress', 'NeverNewIngress', 'NeverLateRetry', 'NeverRevoked', 'NeverConfirmed',
        'NeverBuffered', 'NeverFallback', 'NeverForeign', 'NeverMixed', 'NeverOptOut',
        'NeverExpiredIngress', 'NeverAfterConfirmation', 'NeverReencoded'), dict(
        QueryBody='UpgradeShape', TrustUpgrade='Authorization', PerIngress='Once',
        IgnoreExpiry='Authorization', RepeatIngress='Admission', TrustAccepted='Confirmation',
        TrustVersion='BoundContent', TrustStream='BoundContent', CheckPrefix='BoundContent',
        TrustForeign='BoundContent', IgnoreIngressExpiry='Admission', TrustUnverified='Confirmation',
        CollapseEncoding='Admission')),
    'ContextDesk': (372, (
        'NeverTrapThenReply', 'NeverEarlyReply', 'NeverLateWrite', 'NeverSecondAnswer',
        'NeverLastFailure', 'NeverSilentEnd', 'NeverThird'), dict(
        EarlyFailure='Answer', CancelSiblings='Callbacks', ReplaceAnswer='Answer',
        KeepSend='Callbacks', RefundAgain='Settlement', KeepWrite='Writes')),
    COMPOSED: (20, ('NeverDrained', 'NeverCancelled', 'NeverTrapStop', 'NeverTrapRestart'), dict(
        DropOutstanding='Drains', LoseCancellation='Resolved', BlockResponse='CallbackWrite',
        KeepTrappedWrite='CallbackWrite')),
}


def cases(module, files):
    _, witnesses, controls = DESIGNS[module]
    cfg = files[module + '.cfg'].decode()
    source = files[module + '.tla'].decode()
    invariants, properties = app_kit.configuration(cfg)
    require(not properties and cfg.count('Fault = "None"') == 1
            and set(controls.values()) <= set(invariants)
            and tuple(re.findall(r'^(Never\w+) ==', source, re.M)) == witnesses
            and set(re.findall(r'Fault [=#] "(\w+)"', source)) == controls.keys(),
            f'Changed {module} safety properties, witnesses or controls')
    yield 'Safety', cfg + ('\nINVARIANT Trace\n' if module in PROBES else ''), None
    for name in witnesses:
        yield name, cfg + f'\nINVARIANT {name}\n', name
    for name, law in controls.items():
        yield name, cfg.replace('Fault = "None"', f'Fault = "{name}"'), law


def audit_source():
    files, jar_hash = app_kit.audit_source()
    require(DESIGNS.keys() == set(app_kit.SERVICES), 'Missing IC service example')
    for module in DESIGNS:
        list(cases(module, files))
    require(digest(REFERENCES.read_bytes()) == REVIEWED, 'Review and pin IC service references')
    tools = {**app_kit.tool_hashes(), REFERENCES.name: REVIEWED,
             'ic_services.py': digest(Path(__file__).read_bytes())}
    return files, jar_hash, tools


def verify_sources(roots):
    """Compare only explicitly supplied source trees. Never imply replica conformance."""
    refs = tomllib.loads(REFERENCES.read_text())
    checked = {}
    for group, directory in roots.items():
        if directory is not None:
            for name, sha in refs[group]['sha256'].items():
                require(digest((directory / name).read_bytes()) == sha,
                        f'{group} source changed at {name}')
            checked[group] = len(refs[group]['sha256'])
    return checked


def projections(transcript):
    rows = []
    for line in transcript.splitlines():
        if not line.startswith('<<"DESK"'):
            continue
        match = re.fullmatch(r'<<"DESK", (TRUE|FALSE), (TRUE|FALSE), "(running|stopping)", '
                             r'"(running|stopped)", ([12])>>', line)
        require(match, 'Malformed service observation')
        rows.append(dict(cancel=match[1] == 'TRUE', trap=match[2] == 'TRUE',
                         during=match[3], after=match[4], marker=int(match[5])))
    require(len(rows) == len({(r['cancel'], r['trap']) for r in rows}) == 4,
            'Missing or duplicate stop/callback projection')
    return rows


def gateway_projections(transcript):
    rows = []
    for line in transcript.splitlines():
        if line.startswith('<<"POST"'):
            match = re.fullmatch(r'<<"POST", ([12]), (\d+), (\d+)>>', line)
            require(match, 'Malformed gateway observation')
            rows.append(dict(updates=int(match[1]), effects=int(match[2]), received='claim=' + match[3]))
    require(len(rows) == 2 and {r['updates'] for r in rows} == {1, 2}, 'Missing POST projection')
    return rows


def compare(expected, observed):
    require(isinstance(observed, list) and len(observed) == len(expected)
            and all(isinstance(row, dict) and expected[0].keys() <= row.keys() for row in observed),
            'Missing installed schedules')
    # JSON serialization distinguishes true from 1. Compare complete rows,
    # independent of the order TLC explored the four initial choices.
    def canonical(rows):
        return sorted(json.dumps(r, sort_keys=True) for r in rows)
    selected = [{k: row[k] for k in expected[0]} for row in observed]
    require(canonical(expected) == canonical(selected), 'Installed observation differs from TLC')


def installed(binary, out, module, expected):
    root = Path(__file__).resolve().parents[2] / 'tests/pocketic' / PROBES[module]
    sources = dict(serverSha256=binary, watSha256=root / 'desk.wat', runnerSha256=root / 'run.mjs',
                   sessionSha256=root.parent / 'session.mjs')
    before = {name: digest(path.read_bytes()) for name, path in sources.items()}
    path = out / 'installed.json'
    subprocess.run(['node', sources['runnerSha256'], binary, path], check=True, timeout=180)
    body = path.read_bytes()
    report = json.loads(body)
    require(all(report[k] == before[k] for k in ('serverSha256', 'watSha256'))
            and all(before[k] == digest(p.read_bytes()) for k, p in sources.items()),
            'PocketIC or application probe changed')
    compare(expected, report['observations'])
    print(f'Matched {len(expected)} installed {module} observations', flush=True)
    return dict(matched=len(expected), receiptSha256=digest(body), wasmSha256=report['wasmSha256'], **before)


def run(jar, out, roots, binary=None):
    snapshot = audit_source()
    files, pin, tools = snapshot
    require(digest(jar.read_bytes()) == pin, 'Wrong TLC jar')
    checked = verify_sources(roots)
    out.mkdir(parents=True, exist_ok=False)
    report = dict(schema=1, status='bounded', importable=False, scope='Finite IC service designs only',
                  checkedSourceFiles=checked, jarSha256=pin, toolSha256=tools,
                  sourceSha256={k: digest(v) for k, v in files.items()}, results=[], projections={})
    for module in (PROBES if binary else DESIGNS):
        folder = out / module
        folder.mkdir()
        sources = app_kit.sources(files, 'Safety')
        for name, settings, violation in cases(module, files):
            code, log = app_kit.execute(jar, folder, sources, module, name, settings)
            row = validate(name, violation, code, log)
            require('Finished in ' in log, f'{module}/{name}: truncated TLC output')
            if not violation:
                require(row['distinctStates'] == DESIGNS[module][0], f'{module}: state census changed')
                if module == COMPOSED:
                    report['projections'][module] = projections(log)
                elif module == 'GatewayDesk':
                    report['projections'][module] = gateway_projections(log)
            outcome = 'bounded' if not violation else 'witness' if name == violation else 'control'
            report['results'].append(dict(row, module=module, outcome=outcome,
                                          configSha256=digest(settings.encode())))
            print(f"{module}/{name}: {outcome}, {row['distinctStates']} distinct states", flush=True)
    if binary:
        report['installed'] = {m: installed(binary, out / m, m, report['projections'][m]) for m in PROBES}
    require(snapshot == audit_source() and digest(jar.read_bytes()) == pin and checked == verify_sources(roots),
            'Design, source or verifier changed during execution')
    (out / 'summary.json').write_text(json.dumps(report, indent=2) + '\n')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--jar', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--pocket-ic', type=Path, help='Run the two designs with installed PocketIC comparisons')
    for group in ('replica', 'spec', 'gateway', 'protocol'):
        parser.add_argument('--' + group, type=Path, help=f'Compare the reviewed {group} files with this source root')
    args = parser.parse_args()
    roots = {group: getattr(args, group) for group in ('replica', 'spec', 'gateway', 'protocol')}
    try:
        run(args.jar.resolve(), args.output.resolve(), roots, args.pocket_ic and args.pocket_ic.resolve())
    except (ValueError, OSError, subprocess.SubprocessError) as error:
        parser.exit(1, f'IC services check failed: {error}. See {args.output}\n')
