#!/usr/bin/env python3
"""Validate exact heavy16 work and summarize full-run metrics and trace cohorts."""
import argparse
from hashlib import sha256
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
EXPECTED = dict(rootWorkflows=18000, childWorkflows=1200, totalWorkflows=19200,
                workflowSteps=594000, processedEndpointMessages='180000', dispatches=27600,
                wireItems='360000', ingressSubmitted=18000, ingressRejected=0, traps=0,
                taskAttempts='202800', verifiedCanonicalBlocks=1024)


def summarize(directory):
    paths = list(directory.glob('heavy*.json'))
    assert len(paths) == 1, (directory, paths)
    path = paths[0]
    document = json.loads(path.read_text())
    receipt = json.loads((directory / 'process-receipt.json').read_text())
    assert receipt['returncode'] == 0 and receipt['source_unchanged'], directory
    run, = document['runs']
    assert all(run[key] == value for key, value in EXPECTED.items()), {
        key: (run.get(key), value) for key, value in EXPECTED.items() if run.get(key) != value}
    assert run['maintenanceTail']['finished']
    assert run['maintenanceTail']['certifiedThrough'] == ['1724'] * 16
    for row in run['perCanister']:
        assert row['pending'] == row['eventWaits'] == row['rejected'] == '0'
        assert row['workflow']['failedExecutions'] == row['workflow']['failed'] == '0'
        assert row['metrics']['callFailures'] == '0'
        assert all(row['transport'][k] == '0' for k in ['completions', 'incoming', 'activeCalls', 'outgoing'])
    before = sum(int(row['memory_metrics']['wasm_memory_size']) for row in run['resourcesBefore']['rows'])
    after = sum(int(row['memory_metrics']['wasm_memory_size']) for row in run['resourcesAfterDrain']['rows'])
    result = {'label': directory.name, 'result_path': str(path),
        'result_sha256': sha256(path.read_bytes()).hexdigest(),
        'wasm_sha256': document['manifest']['wasmSha256'],
        'server_sha256': document['manifest']['pocketIcSha256'],
        'server_url': document['manifest'].get('pocketIcServerUrl'),
        'exact_work': EXPECTED, 'primary_rounds': run['rounds'],
        'maintenance_rounds': run['maintenanceTail']['rounds'],
        'primary_cycles': run['cyclesCharged'],
        'primary_and_maintenance_cycles': run['completedWithMaintenance']['cyclesCharged'],
        'physical_calls': run['physicalCalls'], 'latency_millis': run['latencyMillis'],
        'simulated_millis': run['simulatedMillis'], 'primary_host_millis': run['wallMillis'],
        'allocated_wasm_before': before, 'allocated_wasm_after_maintenance': after,
        'allocated_wasm_growth': after - before,
        'memory_scope': 'Total logical Wasm allocation across all 16 canisters, including reservations; not RSS or live payload. Final management snapshot is outside timed workload/tail.'}
    trace = run.get('nativeMemoryTrace')
    if trace:
        if 'window' in trace:
            result['trace_window'] = trace['window']
            result['trace_cohort'] = trace['cohort']['replicated']
            result['trace_export_after_round'] = trace['exportedAfterRound']
        else:
            result['complete_trace'] = {key: trace[key]['replicated'] for key in ['primary', 'completedWithMaintenance']}
    series = [{key: row[key] for key in ['round', 'submitted', 'admitted', 'rejected',
        'completedWorkflows', 'completedSteps', 'processedEndpointMessages', 'blocks',
        'pending', 'sentBatches', 'backlog']} for row in run['roundsSeries']]
    result['round_work_sha256'] = sha256(json.dumps(series, sort_keys=True).encode()).hexdigest()
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('runs', type=Path, nargs='+')
    parser.add_argument('--output', type=Path)
    args = parser.parse_args()
    results = [summarize(path.resolve()) for path in args.runs]
    output = {'scope': 'Matched full heavy16 work and separate bounded execution-start trace cohorts. Fixed trace rounds do not imply equal work or whole-run instruction totals.', 'runs': results}
    text = json.dumps(output, indent=2) + '\n'
    if args.output: args.output.write_text(text)
    else: print(text, end='')


if __name__ == '__main__':
    main()
