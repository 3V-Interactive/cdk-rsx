#!/usr/bin/env python3
"""Exercise the generator's automatic retry policy and deadline controls with TLC."""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile
import tomllib

import tlc_result
import async_delivery as tlc

ROOT = tlc.ROOT
FIXTURE = ROOT / 'cdk-rsx/crates/cdk-rsx-takt-generator/tests/fixtures/remote.takt.json'
# This fixture must continue to opt into automatic retries. Do not select
# coverage or controls using only the generator's own list of obligations.
EXPECTED = {
    'Safety': ('positive', None),
    'ReachBlocked': ('witness', 'NeverBlocked'),
    'BlindRetry': ('mutant', 'NoBlindRetry'),
    'ReachBeforeExpiry': ('witness', 'NeverBeforeExpiry'),
    'ReachAtExpiry': ('witness', 'NeverAtExpiry'),
    'ReachAfterExpiry': ('witness', 'NeverAfterExpiry'),
    'ShortReceipt': ('mutant', 'SingleEffect'),
    'ReachAutomatic': ('witness', 'NeverAutomatic'),
    'RetryAtExpiry': ('mutant', 'NoExpiredSchedule'),
}


def run(generator, jar, output):
    pins = tomllib.loads(tlc.MANIFEST.read_text())
    identities = {p.name: tlc.digest(p.read_bytes()) for p in (generator, jar, FIXTURE)}
    tlc.require(identities[jar.name] == pins['jar_sha256'], 'TLC jar digest mismatch')
    output.mkdir(parents=True, exist_ok=False)
    model = output / 'model'
    subprocess.run([generator, 'proof', FIXTURE.name, model, '--scope', 'crate::workflows::delivery'],
                   cwd=FIXTURE.parent, check=True, timeout=60)
    manifest = json.loads((model / 'workflow.json').read_text())
    state = manifest['states'][0]
    tlc.require(state['pointer'] == '/States/Send' and state['policy']['automatic'] is True
                and state['policy']['retry'][0]['backoff']['MaxRetries'] == 3
                and not manifest['unsupported'], 'Automatic retry fixture drifted')
    tlc.require(manifest['checks'] == [
        dict(name=name, kind=kind, module='WorkflowData', config=name + '.cfg', expectedViolation=expected)
        for name, (kind, expected) in EXPECTED.items()], 'Unexpected generated retry obligations')
    results = []
    with tempfile.TemporaryDirectory(dir=output) as temp:
        stage = Path(temp).resolve()
        tlc_result.stage_jar(stage, jar, pins['jar_sha256'])
        for path in model.iterdir():
            (stage / path.name).write_bytes(path.read_bytes())
        # A logical timeout leaves the Reactor address live. Even with budget
        # left and no mutating effect, neither automatic nor manual admission
        # may overwrite the pending request.
        (stage / 'PendingRead.cfg').write_text(
            'SPECIFICATION Spec\nCONSTANT Mode = "Safety"\nINVARIANT NeverPendingRead\n')
        (stage / 'EarlyManual.cfg').write_text(
            'SPECIFICATION Spec\nCONSTANT Mode = "Safety"\nINVARIANT NeverEarlyManual\n')
        checks = {**EXPECTED, 'PendingRead': ('witness', 'NeverPendingRead'),
                  'EarlyManual': ('witness', 'NeverEarlyManual')}
        for name, (_, violation) in checks.items():
            proc, log = tlc_result.search(stage, output, name, 'WorkflowData.tla')
            text = log.read_text()
            result = tlc.validate(name, violation, proc.returncode, text)
            if name == 'ReachAutomatic':
                tlc.require('Wake' in result['actions'] and 'Retry' in result['actions']
                            and 'phase = "Automatic"' in text and 'phase = "Issued"' in text,
                            'Missing automatic wake and retry')
            if name == 'PendingRead':
                tlc.require(result['actions'] == ['AddressTimeout', 'Wake', 'Retry']
                            and all(s in text for s in ('safety = "ReadOnly"', 'phase = "Denied"',
                                                        'retryAvailable = TRUE', 'pending = TRUE')),
                            'Missing refused ReadOnly retry with a live address and remaining budget')
            if name == 'EarlyManual':
                tlc.require(result['actions'] == ['ResolveUnknown', 'Wake', 'Retry']
                            and 'phase = "Manual"' in text and 'phase = "Issued"' in text,
                            'Missing manual retry before a refused automatic deadline')
            results.append(result)
    tlc.require(all(identities[p.name] == tlc.digest(p.read_bytes()) for p in (generator, jar, FIXTURE)),
                'Tool or fixture changed during the check')
    report = dict(scope='Generated remote task model with the first unknown-outcome rule',
                  inputs=identities, workflow=manifest['workflow'], results=results)
    (output / 'summary.json').write_text(json.dumps(report, indent=2) + '\n')
    print(f'{len(results)} generated retry model checks passed')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('generator', 'jar', 'output'):
        parser.add_argument('--' + name, type=Path, required=True)
    args = parser.parse_args()
    run(args.generator.resolve(), args.jar.resolve(), args.output.resolve())
