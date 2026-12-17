#!/usr/bin/env python3
"""Check cycle attachments across message boundaries and optional local PocketIC calls."""
import argparse
import json
from pathlib import Path
import re
import subprocess

import app_kit
from async_delivery import digest, require, validate

UNIT = 1_000_000_000
STEPS = {'reply', 'reject', 'trapBefore', 'trapAfter', 'replyTrap', 'laterTrap',
         'callbackTrap', 'cleanupTrap', 'afterReply', 'afterReject', 'noResponse', 'deadline'}
FIELDS = ('attached', 'accepted', 'refunded', 'savedAvailable', 'kind',
          'cleanup', 'callbackTrapped', 'suspended')
WITNESSES = ('NeverEarlierCredit', 'NeverFullRefund', 'NeverUnknownCredit',
             'NeverUnknownCleanup', 'NeverSystemRefund', 'NeverSecondAccept', 'NeverCleanupTrap',
             'NeverSilent', 'NeverSpecWindow', 'NeverReplicaWindow',
             'NeverSeparateBefore', 'NeverSeparateAfter')
CONTROLS = {'KeepTrap': 'Acceptance', 'RewindFirst': 'Acceptance', 'UndoReject': 'Acceptance',
            'LoseCredit': 'ResponseCredit', 'SpendUnknown': 'ResponseCredit',
            'KeepCleanup': 'Application', 'SkipUnknown': 'Application',
            'UndoSilent': 'Acceptance', 'ForceSpec': 'Acceptance',
            'AsRefund': 'ResponseCredit', 'DoubleCredit': 'Conservation'}


def snapshot():
    files, jar_hash = app_kit.audit_source('ic')
    model = files['CycleCall.tla'].decode()
    require(tuple(re.findall(r'^(Never\w+) ==', model, re.M)) == WITNESSES
            and set(re.findall(r'Fault = "(\w+)"', model)) == set(CONTROLS),
            'Changed cycle witnesses or controls')
    tools = {**app_kit.tool_hashes('ic'), 'ic_cycles.py': digest(Path(__file__).read_bytes())}
    return ({f: files[f] for f in ('ICRules.tla', 'ICCycles.tla', 'CycleCall.tla')},
            files['CycleCall.cfg'].decode(), jar_hash, tools)


def projections(log):
    expected = {}
    pattern = (r'<<"CYCLES", "(\w+)", (\d+), (\d+), (\d+), (\d+), "(reply|reject|trap|noResponse|unknown)", '
               r'(TRUE|FALSE), (TRUE|FALSE), (TRUE|FALSE)>>')
    for line in log.splitlines():
        if line.startswith('<<"CYCLES"'):
            match = re.fullmatch(pattern, line)
            require(match and match[1] not in expected, 'Malformed or repeated TLC probe')
            values = [int(x) * UNIT for x in match.groups()[1:5]]
            values.extend([match[6], *(x == 'TRUE' for x in match.groups()[6:])])
            expected[match[1]] = dict(zip(FIELDS, values, strict=True))
    require(expected.keys() == STEPS, 'Incomplete cycle schedules')
    return expected


def compare(expected, observed):
    require(isinstance(observed, list) and len(observed) == len(STEPS), 'Missing cycle observations')
    seen = set()
    for row in observed:
        step = row.get('step') if isinstance(row, dict) else None
        require(isinstance(step, str) and step in STEPS and step not in seen, 'Unknown or repeated step')
        seen.add(step)
        for key, value in expected[step].items():
            require(type(row.get(key)) is type(value) and row[key] == value,
                    f'{step}: {key} differs from TLC')
        if step == 'deadline':
            # A balance delta cannot identify individual refund messages.
            # Require evidence compatible with the selected separate credit
            # and inconsistent with losing the entire unaccepted principal.
            require(row['kind'] == 'unknown' and row.get('rejectCode') == 6 and row['refunded'] == 0
                    and all(type(row.get(k)) is int for k in ('callerBefore', 'callerAfter', 'callerCost'))
                    and row['callerBefore'] - row['callerAfter'] - row['accepted'] == row['callerCost']
                    and 0 < row['callerCost'] < row['attached'] - row['accepted'],
                    'deadline: missing zero-refund response or inconsistent caller balance')
    return len(seen)


def installed(binary, out, expected):
    # A caller cannot supply a previous passing report.
    root = Path(__file__).resolve().parents[2] / 'tests/pocketic/ic-cycles'
    paths = dict(serverSha256=binary, watSha256=root / 'turns.wat', runnerSha256=root / 'run.mjs')
    before = {name: digest(path.read_bytes()) for name, path in paths.items()}
    path = out / 'installed.json'
    subprocess.run(['node', paths['runnerSha256'], binary, path], check=True, timeout=300)
    body = path.read_bytes()
    report = json.loads(body)
    require(report.get('status') == 'PASS' and all(
        report.get(k) == before[k] == digest(p.read_bytes()) for k, p in paths.items()),
        'PocketIC or application probe changed')
    count = compare(expected, report.get('observations'))
    print(f'Matched {count} installed cycle schedules', flush=True)
    return dict(matched=count, receiptSha256=digest(body), wasmSha256=report['wasmSha256'], **before)


def run(jar, out, binary=None):
    modules, cfg, pin, tools = snapshot()
    require(digest(jar.read_bytes()) == pin, 'Wrong TLC jar')
    out.mkdir(parents=True, exist_ok=False)
    cases = [('Safety', cfg + '    Trace\n', None)]
    cases += [(name, cfg + f'    {name}\n', name) for name in WITNESSES]
    cases += [(name, cfg.replace('"None"', f'"{name}"'), law) for name, law in CONTROLS.items()]
    rows = []
    for name, settings, violation in cases:
        code, log = app_kit.execute(jar, out, modules, 'CycleCall', name, settings)
        row = validate(name, violation, code, log)
        require('Finished in ' in log, f'{name}: truncated TLC output')
        if not violation:
            require((row['statesGenerated'], row['distinctStates']) == (41966, 17602),
                    'Cycle schedule census changed')
            expected = projections(log)
        outcome = 'bounded' if not violation else 'control' if name in CONTROLS else 'witness'
        rows.append(dict(row, outcome=outcome, configSha256=digest(settings.encode())))
        print(f"{name}: {outcome}, {row['distinctStates']} distinct states", flush=True)
    report = dict(schema=1, status='bounded', importable=False, results=rows,
                  scope='One attachment, up to two peer turns. Optional separate credit. Fees excluded.',
                  sourceSha256={k: digest(v) for k, v in modules.items()}, jarSha256=pin,
                  toolSha256=tools, projections=expected)
    if binary:
        report['installed'] = installed(binary, out, expected)
        report['installed']['scope'] = ('Eleven guaranteed responses and one bounded-wait timeout. '
                                        'Balances constrain the separate credit without identifying it. '
                                        'Post-response acceptance uses the Replica profile, which '
                                        'differs from the specification.')
    require((modules, cfg, pin, tools) == snapshot() and digest(jar.read_bytes()) == pin,
            'Model or verifier changed')
    (out / 'summary.json').write_text(json.dumps(report, indent=2) + '\n')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--jar', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--pocket-ic', type=Path, help='Run the repository Wasm fixture locally')
    args = parser.parse_args()
    try:
        run(args.jar.resolve(), args.output.resolve(), args.pocket_ic and args.pocket_ic.resolve())
    except (ValueError, OSError, subprocess.SubprocessError) as error:
        parser.exit(1, f'Cycle checks failed: {error}. See {args.output}\n')
