#!/usr/bin/env python3
"""Check the vault's thunk, IC turn boundaries, probe races and recovery."""
import argparse
import json
from pathlib import Path
import re
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'tools'))
import app_kit
from tlc_result import digest, require, validate

SOURCES = ('Settlement.tla', 'VaultOps.tla', 'OwnerTurns.tla', 'OwnerLaws.tla',
           'Rechain.tla', 'Recovery.tla', 'ICRules.tla')
INVARIANTS = ('Selectors', 'Authority', 'SameTurn', 'OwnerState', 'Evidence',
              'Once', 'CallbackRollback', 'Reopened')
WITNESSES = {
    'NeverPartial': ('Issue',),
    'NeverBlocked': ('Issue',),
    'NeverRegrant': ('Issue',),
    'NeverFirst': ('Handle',),
    'NeverRetry': ('Handle',),
    'NeverLate': ('Handle', 'Reconcile', 'Handle'),
    'NeverRecovered': ('Handle', 'Handle', 'Install', 'Reconcile'),
    'NeverRejected': ('Install',),
}
FAULTS = {
    'HiddenRead': 'Selectors',
    'MissEpoch': 'Authority',
    'DropPartial': 'SameTurn',
    'LeakPartial': 'SameTurn',
    'DropBlocked': 'SameTurn',
    'Forged': 'Evidence',
    'OtherNonce': 'Evidence',
    'PayAgain': 'Once',
    'LeakCallback': 'CallbackRollback',
    'LostWatch': 'Reopened',
}


def snapshot():
    kit, pin = app_kit.audit_source('ic')
    modules = {name: kit[name] for name in SOURCES}
    model = modules['Settlement.tla'].decode()
    config = kit['Settlement.cfg'].decode()
    require(config.split() == ['SPECIFICATION', 'Available', 'CONSTANT', 'Fault', '=', '"None"',
                               'INVARIANTS', *INVARIANTS, 'PROPERTY', 'EventuallyResolved'],
            'Review changes to the settlement configuration')
    require(set(re.findall(r'Fault [=#] "(\w+)"', model)) == set(FAULTS)
            and set(re.findall(r'^(Never\w+) ==', model, re.M)) == set(WITNESSES),
            'Review changes to the fault and witness inventory')
    tools = {**app_kit.tool_hashes('ic'), 'check.py': digest(Path(__file__).read_bytes())}
    return modules, config, pin, tools


def cases(config):
    safety = config.split('PROPERTY')[0].replace('Available', 'Spec')
    yield 'Safety', safety, None, False
    yield 'Progress', config, None, True
    for goal in WITNESSES:
        yield goal, safety + f'  {goal}\n', goal, False
    for fault, goal in FAULTS.items():
        yield fault, safety.replace('"None"', f'"{fault}"'), goal, False
    yield 'NoRecovery', config.replace('Available', 'Polling'), 'EventuallyResolved', True


def run(jar, output):
    modules, cfg, pin, tools = snapshot()
    require(digest(jar.read_bytes()) == pin, 'Wrong TLC jar')
    output.mkdir(parents=True, exist_ok=False)
    results = []
    for name, config, expected, temporal in cases(cfg):
        code, transcript = app_kit.execute(jar, output, modules, 'Settlement', name, config)
        row = validate(name, expected, code, transcript, temporal=temporal)
        require('Finished in ' in transcript, f'{name}: truncated output')
        if not expected:
            require((row['statesGenerated'], row['distinctStates']) == (346, 113),
                    f'{name}: changed state census')
            outcome = 'bounded'
        elif name in WITNESSES:
            path = iter(row['actions'])
            require(all(step in path for step in WITNESSES[name]), f'{name}: missing schedule')
            outcome = 'witness'
        else:
            outcome = 'control'
        results.append(dict(row, outcome=outcome, configSha256=digest(config.encode())))
        print(f"{name}: {outcome}, {row['distinctStates']} distinct states", flush=True)
    require((modules, cfg, pin, tools) == snapshot() and digest(jar.read_bytes()) == pin,
            'Model or verifier changed during execution')
    report = dict(schema=1, status='bounded', module='Settlement', importable=False,
                  scope='one modeled vault and two outstanding probes, no Rust correspondence',
                  sourceSha256={k: digest(v) for k, v in modules.items()}, jarSha256=pin,
                  toolSha256=tools, results=results)
    (output / 'summary.json').write_text(json.dumps(report, indent=2) + '\n')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--jar', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    options = parser.parse_args()
    try:
        run(options.jar.resolve(), options.output.resolve())
    except (ValueError, KeyError, OSError, subprocess.SubprocessError) as error:
        parser.exit(1, f'Settlement check failed: {error}. See {options.output}\n')
