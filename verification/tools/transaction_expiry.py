#!/usr/bin/env python3
"""Check receiver expiry, bounded live receipts and delayed retries with TLC."""
import argparse
import json
from pathlib import Path
import re
import subprocess
import tempfile
import tomllib

import async_delivery as tlc
from async_delivery import digest, require

MODEL = tlc.ROOT / 'verification/proofs/transaction-expiry/TransactionExpiry.tla'
MODEL_SHA256 = 'a03f18bcc0098e0deee9280c3d9ce4e9c02fc0369926117cb20c1a76722b6b8a'

# The workstream counts ring / effect combinations independently of TLC.
PRESTATES = (2 * 10 + 2 * 15) * 5 * 4
# Initial states, states generated, distinct states, depth.
CENSUS = {'Reachable': (1, 594, 190, 12), 'Step': (PRESTATES, 2 * PRESTATES, PRESTATES, 1)}
WITNESSES = {'NeverAtExpiry': (2, 'AtExpiry'), 'NeverLate': (3, 'Late'), 'NeverLateUnapplied': (3, 'Late')}
MUTANTS = {'DropLive': 1, 'SkipExpiry': 2}


def inputs():
    return [MODEL, Path(tlc.__file__), tlc.RESULTS, tlc.MANIFEST, Path(__file__)]


def audit_source():
    source = MODEL.read_bytes()
    require(digest(source) == MODEL_SHA256, 'Unreviewed transaction expiry model')
    return source, tomllib.loads(tlc.MANIFEST.read_text())['jar_sha256']


def hashes():
    return {path.name: digest(path.read_bytes()) for path in inputs()}


def cases():
    reachable = 'INIT Init\nNEXT Next\nCONSTANT Bug = "None"\n'
    yield 'Reachable', reachable + 'INVARIANTS AtMostOnce Inductive NoExpiredEffect\n', None
    yield 'Step', ('INIT Inductive\nNEXT Hold\nCONSTANT Bug = "None"\n'
                   'INVARIANTS AtMostOnce Closed NoExpiredEffect\n'), None
    for name in WITNESSES:
        yield name, reachable + f'INVARIANT {name}\n', name
    for name in MUTANTS:
        yield name, reachable.replace('"None"', f'"{name}"') + 'INVARIANT AtMostOnce\n', 'AtMostOnce'


def validate(name, expected, code, output):
    row = tlc.validate(name, expected, code, output)
    require('Finished in ' in output, f'{name}: incomplete TLC report')
    if name in CENSUS:
        initial = re.findall(r'^Finished computing initial states: (\d+) distinct states? generated at ', output, re.M)
        depth = re.findall(r'^The depth of the complete state graph search is (\d+)\.', output, re.M)
        require(expected is None and len(initial) == len(depth) == 1 and
                (int(initial[0]), row['statesGenerated'], row['distinctStates'], int(depth[0])) == CENSUS[name],
                f'{name}: incomplete or changed state census')
        return dict(row, outcome='checked', initialStates=int(initial[0]), depth=int(depth[0]))

    states = re.split(r'^State \d+: <', output, flags=re.M)[1:]
    fields = [set(re.findall(r'^/\\ (.+)$', state, re.M)) for state in states]
    before, final = fields[-2:]
    unapplied = name == 'NeverLateUnapplied'
    count = 'effects = 0' if unapplied else 'effects = 1'
    queued_live = any(state.startswith('QueueRetry ') and values & {'now = 0', 'now = 1'}
                      and {count, 'phase = "Retry"'} <= values
                      for state, values in zip(states, fields))
    require(row['actions'][-1] == 'Receive' and queued_live
            and {'phase = "Retry"', count, 'ring = <<"B", "C">>'} <= before,
            f'{name}: missing queued retry without a receipt')
    if name in WITNESSES:
        time, phase = WITNESSES[name]
        require(expected == name and f'phase = "{phase}"' in final and f'now = {time}' in final
                and {count, 'ring = <<"B", "C">>'} <= final, f'{name}: missing expiry rejection')
        if unapplied:
            require('Lost' in row['actions'], f'{name}: missing lost original attempt')
        else:
            require({'refused = TRUE', 'suppressed = TRUE'} <= final,
                    f'{name}: missing suppression or capacity refusal')
        return dict(row, outcome='witness')
    require(expected == 'AtMostOnce' and 'effects = 2' in final and f'now = {MUTANTS[name]}' in final,
            f'{name}: expected a second effect at the designated time')
    return dict(row, outcome='counterexample')


def run(jar, output):
    identities = hashes()
    source, jar_hash = audit_source()
    require(digest(jar.read_bytes()) == jar_hash, 'TLC jar digest mismatch')
    output.mkdir(parents=True, exist_ok=False)
    results = []
    with tempfile.TemporaryDirectory(dir=output) as temp:
        stage = Path(temp)
        (stage / MODEL.name).write_bytes(source)
        for name, config, expected in cases():
            filename = name + '.cfg'
            (stage / filename).write_text(config)
            (output / filename).write_text(config)
            command = ['java', f'-Djava.io.tmpdir={stage}', '-XX:+UseParallelGC', '-Xmx512m',
                       '-cp', jar, 'tlc2.TLC', '-workers', '1', '-fp', '0', '-seed', '1',
                       '-metadir', stage / name, '-config', filename, MODEL.name]
            log = output / (name + '.txt')
            with log.open('w') as stream:
                proc = subprocess.run(command, cwd=stage, stdout=stream, stderr=subprocess.STDOUT, timeout=60)
            row = validate(name, expected, proc.returncode, log.read_text())
            results.append(dict(row, configSha256=digest(config.encode())))
            print(f"{name}: {row['outcome']}, {row['distinctStates']} distinct states", flush=True)
    require(identities == hashes() and digest(jar.read_bytes()) == jar_hash, 'Source or tool changed during execution')
    report = dict(scope='Finite receiver model, one tracked request, two FIFO slots, arbitrary trace length',
                  inputs=identities, jarSha256=jar_hash, results=results)
    (output / 'summary.json').write_text(json.dumps(report, indent=2) + '\n')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--jar', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    try:
        run(args.jar.resolve(), args.output.resolve())
    except (ValueError, OSError, subprocess.SubprocessError) as error:
        parser.exit(1, f'Transaction expiry check refused: {error}. See {args.output}\n')
