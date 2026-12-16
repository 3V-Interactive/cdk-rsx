#!/usr/bin/env python3
"""Check an inductive strengthening of the single-frame, two-canister Order model."""
import argparse
import json
from pathlib import Path
import re
import subprocess
import tempfile
import tomllib

import async_delivery as pilot
from async_delivery import digest, require

ROOT = pilot.ROOT
PROOFS = ROOT / 'verification/proofs/delivery-induction'
MANIFEST = Path(__file__).with_suffix('.toml')
FILES = ('Base.cfg', 'Step.cfg', 'DeliveryInduction.tla')
CONSTANTS = 'CONSTANTS Bug = "None" CleanupCanTrap = TRUE ShipOnAck = FALSE'

# Independent count from the factors in the workstream guide. A collision
# eliminating an invariant state must fail the initial population check.
PRESTATES = 2 * 3 * (3 * 2 + 7 * 2 * (2 + 7))
# Initial count, generated count including initials, distinct count, search depth.
CENSUS = {'Base': (1, 2, 1, 1), 'Step': (PRESTATES, 4578, PRESTATES, 1),
          'Reachable': (1, 1835, 488, 16)}
INITIAL_FAILURES = {'BadBase': 'Inductive', 'WeakReceipt': 'EffectPreserved',
                    'LostUncertainty': 'Closed'}
PRESTATE_MARKERS = {
    'BadBase': ('shipped = TRUE', 'effects = 0'),
    'WeakReceipt': ('queued |-> TRUE', 'effects = 1'),
    'LostUncertainty': ('awaiting |-> TRUE', 'effects = 1'),
}
WITNESS = 'NeverRecoveredShipment'


def inputs():
    return [Path(__file__), MANIFEST, *[PROOFS / name for name in FILES], *pilot.inputs()]


def audit_source():
    pins = tomllib.loads(MANIFEST.read_text())
    require(digest(pilot.MANIFEST.read_bytes()) == pins['pilot_manifest_sha256'],
            'Recheck delivery induction against the changed pilot')
    files, jar_hash = pilot.audit_source()
    require({p.name for p in PROOFS.iterdir() if p.suffix in ('.cfg', '.tla')} == set(FILES),
            'Induction source inventory changed')
    own = {name: (PROOFS / name).read_bytes() for name in FILES}
    require({name: digest(data) for name, data in own.items()} == pins['files'],
            'Unreviewed induction source or configuration')
    for name, start, obligations in (
        ('Base', 'INIT Base NEXT Hold', 'Inductive Consequences'),
        ('Step', 'INIT Inductive NEXT Step', 'Consequences Closed NoManualRetry'),
    ):
        require(own[name + '.cfg'].decode().split() ==
                f'{start} {CONSTANTS} INVARIANTS {obligations}'.split(),
                f'{name} must check its full obligations without fairness or constraints')
    return {**files, **own}, jar_hash


def cases(files):
    base = files['Base.cfg'].decode()
    step = files['Step.cfg'].decode()
    origin = files['Order.cfg'].decode().partition('INVARIANTS')[0] + 'INVARIANTS\n'
    reachable = origin + '  Inductive\n  Consequences\n'
    yield 'Base', base, None
    yield 'Step', step, None
    yield 'Reachable', reachable, None
    yield WITNESS, reachable + '  ' + WITNESS + '\n', WITNESS
    yield 'BadBase', base.replace('INIT Base', 'INIT ShippedInitially'), INITIAL_FAILURES['BadBase']
    weak = base.replace('INIT Base', 'INIT WithoutReceipt').partition('INVARIANTS')[0]
    yield 'WeakReceipt', weak + 'INVARIANT EffectPreserved\n', INITIAL_FAILURES['WeakReceipt']
    yield 'LostUncertainty', step.replace('"None"', '"BlindRetry"'), INITIAL_FAILURES['LostUncertainty']
    # Also demand actual traces from OrderSpec. Arbitrary induction states
    # are not evidence that a protocol regression can occur from initialization.
    for bug, prop in pilot.MUTANTS.items():
        yield bug, origin.replace('"None"', f'"{bug}"') + f'  {prop}\n', prop
    early = files['Order.cfg'].decode().replace('ShipOnAck = FALSE', 'ShipOnAck = TRUE')
    yield 'ShipOnAck', early, 'PaidBeforeShipping'


def validate(name, expected, code, output):
    if name in INITIAL_FAILURES:
        errors = re.findall(r'^Error: (.*)$', output, re.M)
        require(code == 12 and expected == INITIAL_FAILURES[name] and
                errors == [f'Invariant {expected} is violated by the initial state:'] and
                'Finished in ' in output, f'{name}: missing designated induction counterexample')
        fields = re.findall(r'^/\\ (\w+) = ', output, re.M)
        require(sorted(fields) == ['call', 'effects', 'recovery', 'rx', 'shipped', 'task', 'tx']
                and all(term in output for term in PRESTATE_MARKERS[name]),
                f'{name}: missing prestate')
        return dict(case=name, expectedViolation=expected, exitCode=code, outcome='counterexample')
    if name in CENSUS:
        # A base check has one distinct state. The pilot's transition
        # validator deliberately rejects one-state reachable searches.
        init = re.findall(r'^Finished computing initial states: (\d+) distinct states? generated at ', output, re.M)
        depth = re.findall(r'^The depth of the complete state graph search is (\d+)\.', output, re.M)
        counts = re.findall(r'^(\d+) states generated, (\d+) distinct states found, '
                            r'(\d+) states left on queue\.$', output, re.M)
        require(expected is None and code == 0 and not re.search(r'^Error:', output, re.M)
                and 'Model checking completed. No error has been found.' in output
                and 'Finished in ' in output and len(init) == len(depth) == len(counts) == 1,
                f'{name}: incomplete TLC check')
        generated, distinct, queued = map(int, counts[0])
        require(queued == 0 and (int(init[0]), generated, distinct, int(depth[0])) == CENSUS[name],
                f'{name}: state census changed')
        return dict(case=name, exitCode=code, initialStates=int(init[0]), depth=int(depth[0]),
                    statesGenerated=generated, distinctStates=distinct, outcome='checked')
    row = pilot.validate(name, expected, code, output)
    if name == WITNESS:
        final = output.rsplit('\nState ', 1)[-1]
        require(expected == name and 'recovery = "cleaned"' in output
                and 'uncertain |-> TRUE' in output
                and all(term in final for term in ('recovery = "replayed"', 'pending |-> FALSE',
                                                   'resolved |-> TRUE', 'effects = 1', 'shipped = TRUE')),
                'Missing cleanup, uncertainty or recovered shipment')
    return dict(row, outcome='witness' if name == WITNESS else 'counterexample')


def run(jar, output):
    files, jar_hash = audit_source()
    require(digest(jar.read_bytes()) == jar_hash, 'TLC jar digest mismatch')
    output.mkdir(parents=True, exist_ok=False)
    results = []
    with tempfile.TemporaryDirectory(dir=output) as temp:
        stage = Path(temp)
        for name, data in files.items():
            (stage / name).write_bytes(data)
        for name, config, expected in cases(files):
            filename = name + '.cfg'
            (stage / filename).write_text(config)
            (output / filename).write_text(config)
            command = ['java', f'-Djava.io.tmpdir={stage}', '-XX:+UseParallelGC', '-Xmx512m',
                       '-cp', str(jar), 'tlc2.TLC', '-workers', '1', '-fp', '0', '-seed', '1',
                       '-metadir', str(stage / name), '-config', filename, 'DeliveryInduction.tla']
            log = output / (name + '.txt')
            with log.open('w') as stream:
                proc = subprocess.run(command, cwd=stage, stdout=stream, stderr=subprocess.STDOUT,
                                      timeout=120)
            row = validate(name, expected, proc.returncode, log.read_text())
            results.append({**row, 'configSha256': digest(config.encode())})
            print(f"{name}: {row['outcome']}", flush=True)
    require(audit_source() == (files, jar_hash) and digest(jar.read_bytes()) == jar_hash,
            'Model or tool changed during induction')
    summary = dict(scope='Order model, one frame and one business identity, arbitrary trace length',
                   jarSha256=jar_hash, sourceSha256={k: digest(v) for k, v in files.items()},
                   invariants=[*pilot.INVARIANTS, 'PaidBeforeShipping', 'ConfirmationRequired'],
                   results=results)
    (output / 'summary.json').write_text(json.dumps(summary, indent=2) + '\n')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--jar', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    try:
        run(args.jar.resolve(), args.output.resolve())
    except (ValueError, OSError, subprocess.SubprocessError) as error:
        parser.exit(1, f'Delivery induction refused: {error}. See {args.output}\n')
