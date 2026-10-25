#!/usr/bin/env python3
"""Run the fixed short exact-work diagnostic screen; never a final acceptance gate."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import time


def audit(path, artifact):
    document = json.loads(path.read_text())
    config = document['manifest']['configuration']
    expected = dict(canisters=8, workloadName='heavy', roundMillis=600,
                    budget='500000000', concurrency=4096, batchBytes=1900000,
                    callbacks=40, rates=[1000], arrivalRounds=3,
                    maxRounds=1000, batchSizes=[1024], crossSubnet=False)
    assert all(config[k] == v for k, v in expected.items()), 'screen settings changed'
    assert document['manifest']['wasmSha256'] == hashlib.sha256(
        (artifact / 'reactor_cell.wasm').read_bytes()).hexdigest(), 'wrong artifact'
    assert len(document['runs']) == 1
    run = document['runs'][0]
    work = dict(rootWorkflows=1800, childWorkflows=120, totalWorkflows=1920,
                workflowSteps=59400, processedEndpointMessages='18000',
                dispatches=2760, wireItems='36000', ingressSubmitted=1800,
                ingressRejected=0, traps=0)
    assert all(run[k] == v for k, v in work.items()), 'incomplete or unequal work'
    for row in run['perCanister']:
        assert row['pending'] == row['eventWaits'] == row['rejected'] == '0'
        assert row['workflow']['failedExecutions'] == row['workflow']['failed'] == '0'
        assert row['metrics']['callFailures'] == '0'
        assert all(row['transport'][k] == '0' for k in
                   ['completions', 'incoming', 'activeCalls', 'outgoing'])
        assert all(row['scheduler'][k] == '0' for k in
                   ['permits', 'callbackUnits', 'ready', 'immediateArmed'])
    instructions = run['messageInstructions']
    entries = {e['label']: int(e['count']) for e in instructions['entries']}
    assert all(n == 0 for k, n in entries.items() if 'cleanup' in k)
    assert entries['cdk_reply_or_reject'] == (entries['canister_update reactor_receive']
                                             + entries['canister_update reactor_turn'])
    assert entries['timer_scope_reply_or_reject'] == entries[
        'canister_update <cdk-rsx internal> timer_executor']
    return dict(work=work, instructions=instructions['total'],
                returningEntries=instructions['calls'], rounds=run['rounds'],
                simulatedMillis=run['simulatedMillis'],
                measuredExecutionHostMillis=run['wallMillis'],
                batches=run['physicalCalls'], latencyMillis=run['latencyMillis'],
                endpointEntries=[e for e in instructions['entries'] if e['count'] != '0'],
                callbackCounts=entries,
                result={'path': str(path), 'sha256': hashlib.sha256(path.read_bytes()).hexdigest()})


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--build-dir', required=True, type=Path,
                        help='Existing whole-entry observer artifact; no compilation is performed')
    parser.add_argument('--results-dir', required=True, type=Path)
    parser.add_argument('--audit-existing', type=Path,
                        help='Audit a previously completed screen instead of running it again')
    args = parser.parse_args()
    artifact, output = args.build_dir.resolve(), args.results_dir.resolve()
    output.mkdir(parents=True, exist_ok=True)
    runner = Path(__file__).resolve().parents[1]
    command = ['bun', 'bench/diagnostic.mjs', '--canisters=8', '--workload=heavy',
               '--rates=1000', '--arrival-rounds=3', '--round-ms=600', '--batches=1024',
               '--budget=500000000', '--concurrency=4096', '--callbacks=40',
               '--max-rounds=1000', f'--results-dir={output}']
    wall = None
    if args.audit_existing:
        result = args.audit_existing.resolve()
    else:
        before = set(output.glob('*.json'))
        started = time.monotonic()
        subprocess.run(command, cwd=runner, env={**os.environ, 'TAKT_BUILD_DIR': str(artifact)}, check=True)
        wall = (time.monotonic() - started) * 1000
        results = set(output.glob('*.json')) - before
        assert len(results) == 1, f'expected one new raw result, found {results}'
        result = results.pop()
    receipt = dict(scope='Separate three-arrival-round exact-work screening workload; same limits, topology, timing, budget, callbacks and full drain checks as heavy final gate. Small scheduling wins can rank differently at full scale; this screen does not qualify final behavior or capacity.',
                   command=command, artifactDirectory=str(artifact), compilationPerformed=False,
                   screenProcessHostMillis=wall,
                   timing='Host execution and optional process wall time are separate from simulated IC milliseconds; source compilation time is recorded by the canonical build guard.',
                   scriptSha256=hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
                   summary=audit(result, artifact))
    destination = output / 'screen-receipt.json'
    destination.write_text(json.dumps(receipt, indent=2) + '\n')
    print(json.dumps({'receipt': str(destination), **{k:v for k,v in receipt['summary'].items() if k not in ['endpointEntries','callbackCounts','result']}}, indent=2))


if __name__ == '__main__':
    main()
