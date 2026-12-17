#!/usr/bin/env python3
"""Check the finite two-canister design, its witnesses and its deliberately broken variants."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[2]
PROOFS = ROOT / 'verification/proofs/async-delivery'
MANIFEST = Path(__file__).with_suffix('.toml')
MODULES = ('ICCall', 'ReactorFrame', 'TaktRemote', 'AsyncDelivery', 'Order')
INVARIANTS = ('AtMostOnce', 'NoBlindRetry', 'CallbackAccounting',
              'TrapPreservesFrame', 'AckRequiresReceipt', 'OutcomeRequiresEffect', 'RequestOrder')
MUTANTS = {'ForgetPrefix': 'AtMostOnce', 'BlindRetry': 'NoBlindRetry',
           'FreeOnTimeout': 'CallbackAccounting', 'CommitTrap': 'TrapPreservesFrame',
           'Overtake': 'RequestOrder'}
WITNESSES = ('NeverReplayed', 'NeverCleanedAfterEffect', 'NeverStranded', 'NeverBlocked',
             'NeverTimedOutLive', 'NeverReplyBeforeAck', 'NeverLateCommit', 'NeverRefused',
             'NeverReconciled', 'NeverRetryRace')


def inputs():
    return [Path(__file__), MANIFEST, *[PROOFS / f'{name}.tla' for name in MODULES],
            PROOFS / 'AsyncDelivery.cfg', PROOFS / 'Progress.cfg', PROOFS / 'Order.cfg']


def digest(data):
    return hashlib.sha256(data).hexdigest()


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def audit_source():
    manifest = tomllib.loads(MANIFEST.read_text())
    files = {path.name: path.read_bytes() for path in inputs() if path.parent == PROOFS}
    require({p.name for p in PROOFS.iterdir() if p.suffix in ('.tla', '.cfg')} == set(files),
            'TLA+ source inventory changed')
    require({k: digest(v) for k, v in files.items()} == manifest['files'],
            'Review model or configuration changes before updating their hashes')
    cfg = files['AsyncDelivery.cfg'].decode().split()
    require(cfg == ['SPECIFICATION', 'Spec', 'CONSTANTS', 'Bug', '=', '"None"',
                    'CleanupCanTrap', '=', 'TRUE', 'INVARIANTS', *INVARIANTS],
            'Safety must check the complete invariant list without fairness')
    require(files['Progress.cfg'].decode().split() ==
            ['SPECIFICATION', 'FairSpec', 'CONSTANTS', 'Bug', '=', '"None"',
             'CleanupCanTrap', '=', 'FALSE', 'PROPERTY', 'EventuallyClassified'],
            'Progress must use the declared fairness and cleanup contract')
    require(files['Order.cfg'].decode().split() ==
            ['SPECIFICATION', 'OrderSpec', 'CONSTANTS', 'Bug', '=', '"None"',
             'CleanupCanTrap', '=', 'TRUE', 'ShipOnAck', '=', 'FALSE',
             'INVARIANTS', 'PaidBeforeShipping', 'ConfirmationRequired'],
            'Order must check payment and confirmation independently')
    return files, manifest['jar_sha256']


def cases(files):
    safety = files['AsyncDelivery.cfg'].decode()
    progress = files['Progress.cfg'].decode()
    order = files['Order.cfg'].decode()
    yield 'Safety', 'AsyncDelivery', safety, None
    yield 'Progress', 'AsyncDelivery', progress, None
    for name in WITNESSES:
        # A trace contradicting "never" witnesses an actual reachable state.
        yield name, 'AsyncDelivery', safety + f'\n  {name}\n', name
    for bug, expected in MUTANTS.items():
        yield bug, 'AsyncDelivery', safety.replace('"None"', f'"{bug}"'), expected
    yield 'NoAckFairness', 'AsyncDelivery', progress.replace('FairSpec', 'Scheduled'), 'EventuallyClassified'
    yield 'Order', 'Order', order, None
    yield 'NeverShipped', 'Order', order + '\n  NeverShipped\n', 'NeverShipped'
    yield 'ShipOnAck', 'Order', order.replace('ShipOnAck = FALSE', 'ShipOnAck = TRUE'), 'PaidBeforeShipping'


def validate(name, expected, code, output):
    errors = re.findall(r'^Error: (.*)$', output, re.M)
    counts = re.findall(r'^(\d+) states generated, (\d+) distinct states found, '
                        r'(\d+) states left on queue\.$', output, re.M)
    require(len(counts) == 1 and int(counts[0][1]) > 1, f'{name}: missing or empty state search')
    generated, distinct, queued = map(int, counts[0])
    trace = re.findall(r'^State \d+: <(\w+)', output, re.M)
    if expected is None:
        ok = (code == 0 and not errors and queued == 0
              and 'Model checking completed. No error has been found.' in output
              and (name != 'Progress' or 'Finished checking temporal properties' in output))
    elif expected == 'EventuallyClassified':
        ok = (code == 13 and errors == ['Temporal properties were violated.',
              'The following behavior constitutes a counter-example:']
              and re.search(r'^(?:State \d+: Stuttering|Back to state \d+)', output, re.M)
              and len(trace) > 1)
    else:
        ok = (code == 12 and errors == [f'Invariant {expected} is violated.',
              'The behavior up to this point is:'] and len(trace) > 1)
    require(ok, f'{name}: unexpected TLC result, exit {code}, errors {errors}')
    return dict(case=name, expectedViolation=expected, exitCode=code, statesGenerated=generated,
                distinctStates=distinct, queuedAtExit=queued, actions=trace[1:])


def run(jar, output):
    files, jar_hash = audit_source()
    require(digest(jar.read_bytes()) == jar_hash, 'TLC jar digest mismatch')
    output.mkdir(parents=True, exist_ok=False)
    results = []
    with tempfile.TemporaryDirectory(dir=output) as temp:
        stage = Path(temp)
        for name, body in files.items():
            (stage / name).write_bytes(body)
        for name, module, config, expected in cases(files):
            filename = name + '.cfg'
            (stage / filename).write_text(config)
            (output / filename).write_text(config)
            command = ['java', f'-Djava.io.tmpdir={stage}', '-XX:+UseParallelGC', '-Xmx512m',
                       '-cp', str(jar), 'tlc2.TLC', '-workers', '1', '-fp', '0', '-seed', '1',
                       '-metadir', str(stage / name), '-config', filename, module + '.tla']
            log = output / (name + '.txt')
            with log.open('w') as stream:
                proc = subprocess.run(command, cwd=stage, stdout=stream, stderr=subprocess.STDOUT,
                                      timeout=120)
            row = validate(name, expected, proc.returncode, log.read_text())
            outcome = 'checked' if not expected else 'witness' if name == expected else 'expected counterexample'
            results.append({**row, 'module': module, 'outcome': outcome,
                            'configSha256': digest(config.encode())})
            print(f"{name}: {outcome}, {row['distinctStates']} distinct states", flush=True)
    require(audit_source() == (files, jar_hash) and digest(jar.read_bytes()) == jar_hash,
            'Model or tool changed during execution')
    summary = dict(scope='finite protocol model only', jarSha256=jar_hash,
                   sourceSha256={k: digest(v) for k, v in files.items()}, results=results)
    (output / 'summary.json').write_text(json.dumps(summary, indent=2) + '\n')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--jar', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    try:
        run(args.jar.resolve(), args.output.resolve())
    except (ValueError, OSError, subprocess.SubprocessError) as error:
        parser.exit(1, f'Async delivery check refused: {error}. See {args.output}\n')
