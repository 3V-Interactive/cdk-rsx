#!/usr/bin/env python3
"""Replay the archived full-eight comparison without executing a workload."""
import argparse
import gzip
import hashlib
import json
from pathlib import Path


def digest(data):
    return hashlib.sha256(data).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--write', action='store_true')
    args = parser.parse_args()
    packet = Path(__file__).resolve().parent
    receipt = json.loads((packet / 'receipt.json').read_text())
    for name, expected in receipt['files'].items():
        data = (packet / name).read_bytes()
        assert len(data) == expected['bytes'] and digest(data) == expected['sha256'], name
    work = dict(rootWorkflows=18000, childWorkflows=1200, totalWorkflows=19200,
                workflowSteps=594000, processedEndpointMessages='180000',
                dispatches=27600, wireItems='360000', ingressSubmitted=18000,
                ingressRejected=0, traps=0, taskAttempts='202800')
    runs, configs = {}, {}
    for label, metadata in receipt['raw'].items():
        packed = (packet / metadata['archive']).resolve().read_bytes()
        assert digest(packed) == metadata['archive_sha256'], label
        raw = gzip.decompress(packed)
        assert digest(raw) == metadata['raw_sha256'], label
        document = json.loads(raw)
        assert document['manifest']['pocketIcSha256'] == receipt['pocket_ic_sha256']
        assert document['manifest']['wasmSha256'] == metadata['wasm_sha256']
        assert len(document['runs']) == 1
        run = document['runs'][0]
        assert all(run[k] == value for k, value in work.items()), label
        assert run['verifiedCanonicalBlocks'] == 512, label
        for row in run['perCanister']:
            assert row['pending'] == row['eventWaits'] == row['rejected'] == '0'
            assert row['workflow']['failedExecutions'] == row['workflow']['failed'] == '0'
            assert row['metrics']['callFailures'] == '0'
            assert all(row['transport'][k] == '0' for k in
                       ['completions', 'incoming', 'activeCalls', 'outgoing'])
            assert all(row['scheduler'][k] == '0' for k in
                       ['permits', 'callbackUnits', 'ready', 'immediateArmed'])
        summary = {k: run[k] for k in ['rounds', 'simulatedMillis', 'physicalCalls',
                   'cyclesCharged', 'wallMillis', 'latencyMillis', 'schedulerTurns',
                   'instructionYields', 'taskAttempts', 'drainMillis']}
        if label.endswith('observer'):
            counters = run['messageInstructions']
            entries = {entry['label']: int(entry['count']) for entry in counters['entries']}
            assert sum(int(e['instructions']) for e in counters['entries']) == int(counters['total'])
            assert sum(entries.values()) == int(counters['calls'])
            assert all(n == 0 for name, n in entries.items() if 'cleanup' in name)
            assert entries['cdk_reply_or_reject'] == (entries['canister_update reactor_receive']
                                                    + entries['canister_update reactor_turn'])
            assert entries['timer_scope_reply_or_reject'] == entries[
                'canister_update <cdk-rsx internal> timer_executor']
            assert entries['canister_update start'] == 18000
            summary.update(instructions=counters['total'], returningEntries=counters['calls'],
                           endpointEntries=[e for e in counters['entries'] if int(e['count'])])
        else:
            assert run.get('messageInstructions') is None
        runs[label] = summary
        configs[label] = document['manifest']['configuration']
    for kind in ['ordinary', 'observer']:
        assert configs['control_' + kind] == configs['candidate_' + kind], kind
    for config in configs.values():
        for key, value in dict(canisters=8, workloadName='heavy', roundMillis=600,
                               budget='500000000', concurrency=4096, batchBytes=1900000,
                               callbacks=40, rates=[1000], arrivalRounds=30, maxRounds=1000,
                               batchSizes=[1024], crossSubnet=False).items():
            assert config[key] == value, key
    change = lambda after, before: 100 * (after / before - 1)
    comparison = dict(exact_work=work, all_work_matches=True, all_tails_zero=True,
                      all_traps_failures_rejections_zero=True,
                      whole_instruction_change_percent=change(
                          int(runs['candidate_observer']['instructions']),
                          int(runs['control_observer']['instructions'])),
                      ordinary_cycle_change_percent=change(
                          runs['candidate_ordinary']['cyclesCharged'],
                          runs['control_ordinary']['cyclesCharged']),
                      ordinary_round_change_percent=change(
                          runs['candidate_ordinary']['rounds'], runs['control_ordinary']['rounds']),
                      runs=runs,
                      scope='Matched complete returning-entry instruction counters include the observer. '
                            'Ordinary cycle debits are separate; scheduling and latency differences are '
                            'retained per variant. This provisional artifact is not a canonical/lifecycle '
                            'or overall SDK nonregression gate.')
    if args.write:
        (packet / 'comparison.json').write_text(json.dumps(comparison, indent=2) + '\n')
    else:
        assert json.loads((packet / 'comparison.json').read_text()) == comparison
    print(json.dumps({k: v for k, v in comparison.items() if k != 'runs'}, indent=2))
    print(json.dumps({k: {f: v[f] for f in ['rounds', 'physicalCalls', 'latencyMillis']}
                      for k, v in runs.items()}, indent=2))


if __name__ == '__main__':
    main()
