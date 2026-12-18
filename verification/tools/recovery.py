#!/usr/bin/env python3
"""Check the two-canister recovery example, required schedules and broken rules."""
import argparse
import json
from pathlib import Path
import re
import subprocess

import app_kit
from async_delivery import digest, require, validate

MODULE = 'RecoveryDesk'
INVARIANTS = ('AtMostOnce', 'Capacity', 'NoExpiredEffect', 'NoFalseRefund', 'BoundEvidence',
              'TrustedSource', 'RefundRequiresFence', 'PaidRequiresEffect', 'Conservation')
# Each witness must visit these actions in order. Interleaving is allowed.
WITNESSES = {
    'NeverLostChargeRecovered': ('Deliver', 'Lose', 'Seal', 'Callback'),
    'NeverLateAfterRefund': ('Timeout', 'Seal', 'Callback', 'Deliver'),
    'NeverMismatched': ('Deliver', 'Callback'),
    'NeverWrongPeer': ('Deliver', 'Callback'),
    'NeverContended': ('Deliver', 'Deliver', 'Callback'),
    'NeverDuplicate': ('Deliver', 'Deliver'),
    'NeverExpired': ('Expire', 'Deliver'),
    'NeverTrapped': ('Deliver', 'Callback'),
    'NeverStaleMiss': ('Timeout', 'Lookup', 'Deliver'),
}
FAULTS = {
    'IgnoreFence': 'NoFalseRefund',
    'IgnoreReceipt': 'AtMostOnce',
    'SkipExpiry': 'NoExpiredEffect',
    'Overbook': 'Capacity',
    'RepeatLocal': 'Conservation',
    'RefundOnMiss': 'RefundRequiresFence',
    'TrustMismatch': 'BoundEvidence',
    'TrustOtherPeer': 'TrustedSource',
}


def audit_source():
    files, jar_hash = app_kit.audit_source('ic')
    model = files['RecoveryDesk.tla'].decode()
    cfg = files['RecoveryDesk.cfg'].decode()
    require(tuple(re.findall(r'^(Never\w+) ==', model, re.M)) == tuple(WITNESSES)
            and set(re.findall(r'Fault = "(\w+)"', model)) == set(FAULTS),
            'Recovery witnesses or faults changed')
    require(cfg.split() == ['SPECIFICATION', 'AvailableSpec', 'CONSTANT', 'Fault', '=', '"None"',
                            'INVARIANTS', *INVARIANTS, 'PROPERTY', 'EventuallyClassified'],
            'Recovery configuration changed')
    return {f: files[f] for f in ('RecoveryDesk.tla', 'Recovery.tla', 'ICRules.tla')}, cfg, jar_hash


def cases(progress):
    safety = progress.split('PROPERTY')[0].replace('AvailableSpec', 'Spec')
    yield 'Safety', safety, None
    yield 'Progress', progress, None
    for name in WITNESSES:
        yield name, safety + f'    {name}\n', name
    for fault, expected in FAULTS.items():
        yield fault, safety.replace('"None"', f'"{fault}"'), expected
    # Look beyond the earlier missing-fence violation for an actual loss.
    yield 'RefundAndIssue', (safety.split('INVARIANTS')[0].replace('"None"', '"RefundOnMiss"')
                             + 'INVARIANT NoFalseRefund\n'), 'NoFalseRefund'
    yield 'NoFairCallback', progress.replace('AvailableSpec', 'Scheduled'), 'EventuallyClassified'


def check(name, expected, code, transcript):
    row = validate(name, expected, code, transcript)
    require('Finished in ' in transcript, f'{name}: truncated TLC output')
    if not expected:
        require((row['statesGenerated'], row['distinctStates']) == (18980, 2895)
                and 'The depth of the complete state graph search is 12.' in transcript,
                f'{name}: changed state census')
        return dict(row, outcome='bounded')
    if name in WITNESSES:
        path = iter(row['actions'])
        require(all(action in path for action in WITNESSES[name]),
                f'{name}: missing required schedule')
        return dict(row, outcome='witness')
    if name == 'RefundAndIssue':
        require({'Lookup', 'Callback', 'Deliver'} <= set(row['actions']),
                'Missing stale absence or conflicting delivery')
    return dict(row, outcome='control')


def tool_hashes():
    return {**app_kit.tool_hashes('ic'), 'recovery.py': digest(Path(__file__).read_bytes())}


def run(jar, output):
    tools = tool_hashes()
    modules, cfg, pin = audit_source()
    require(digest(jar.read_bytes()) == pin, 'TLC jar digest mismatch')
    output.mkdir(parents=True, exist_ok=False)
    results = []
    for name, settings, expected in cases(cfg):
        code, transcript = app_kit.execute(jar, output, modules, MODULE, name, settings)
        row = check(name, expected, code, transcript)
        print(f"{name}: {row['outcome']}, {row['distinctStates']} distinct states", flush=True)
        results.append(dict(row, configSha256=digest(settings.encode())))
    require(audit_source() == (modules, cfg, pin) and tools == tool_hashes()
            and digest(jar.read_bytes()) == pin, 'Model or verifier changed during execution')
    report = dict(schema=1, status='bounded', scope='two prepaid orders and a single voucher issuer',
                  module=MODULE, importable=False, invariants=INVARIANTS, properties=['EventuallyClassified'],
                  sourceSha256={k: digest(v) for k, v in modules.items()}, configSha256=digest(cfg.encode()),
                  toolSha256=tools, jarSha256=pin, results=results)
    (output / 'summary.json').write_text(json.dumps(report, indent=2) + '\n')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--jar', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    try:
        run(args.jar.resolve(), args.output.resolve())
    except (ValueError, OSError, subprocess.SubprocessError) as error:
        parser.exit(1, f'Recovery check failed: {error}. See {args.output}\n')
