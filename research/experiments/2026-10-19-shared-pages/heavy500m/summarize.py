#!/usr/bin/env python3
"""Recompute this archived 500M pair, including every completed replicated entry."""
import argparse
import collections
import gzip
import hashlib
import json
from pathlib import Path
import runpy

ROOT = Path(__file__).resolve().parent
FIELDS = ['executions', 'instructions', 'pageAccessInstructions', 'access64', 'dirty64', 'errors']

def sha(raw):
    return hashlib.sha256(raw).hexdigest()

def ranges(rows):
    last = -1
    total = 0
    for start, end in rows:
        assert 0 <= start < end and start >= last
        last = end
        total += end - start
    return total

def load(folder, source_root):
    location = json.loads((folder / 'raw-location.json').read_text())
    raw = (source_root / location['result']).read_bytes()
    assert sha(raw) == location['result_sha256']
    packet = json.loads(raw)
    trace_directory = source_root / location['trace_directory']
    assert len(packet['runs']) == 1
    result = packet['runs'][0]
    trace = result['nativeMemoryTrace']['completedWithMaintenance']
    by_function = collections.defaultdict(lambda: dict.fromkeys(FIELDS, 0))
    total = dict.fromkeys(FIELDS, 0)
    discarded = dict.fromkeys(FIELDS, 0)
    for file in trace['files']:
        path = trace_directory / Path(file['path']).name
        compressed = path.read_bytes()
        raw = gzip.decompress(compressed)
        assert sha(raw) == file['rawSha256'] and sha(compressed) == file['gzipSha256']
        parsed = json.loads(raw)
        assert parsed['wasm_page_size'] == 65536
        last = -1
        for row in parsed['executions']:
            assert row['sequence_number'] > last
            last = row['sequence_number']
            a, d = ranges(row['accessed_pages']), ranges(row['dirty_pages'])
            assert row['page_access_instructions'] == 80000 * (a + d)
            for start, end in row['dirty_pages']:
                assert any(lo <= start and end <= hi for lo, hi in row['accessed_pages'])
            api = row['api_type'].lower()
            measured = row['dirty_pages_tracked'] and 'query' not in api and 'inspect' not in api and not api.startswith('composite ')
            values = dict(zip(FIELDS, [1, row['instructions'], row['page_access_instructions'], a, d, int(row['outcome'] == 'error')]))
            target = total if measured else discarded
            for key in FIELDS:
                target[key] += values[key]
            if measured:
                # Callback table indices differ by artifact; do not invent a symbol mapping.
                name = 'all reply callbacks' if api == 'reply callback' else row['function']
                for key in FIELDS:
                    by_function[name][key] += values[key]
    assert total == trace['replicated'] and discarded == trace['discarded']
    assert total['errors'] == 0
    for key in FIELDS:
        assert result['nativeMemoryTrace']['primary']['replicated'][key] + result['nativeMemoryTrace']['tail'][key] == total[key]
    ingress = runpy.run_path(str(ROOT / 'ingress-summary.py'))['summarize'](trace_directory)
    assert ingress == json.loads((folder / 'ingress.json').read_text())
    assert ingress['entries'] == 18000
    work = {key: result[key] for key in ['ingressSubmitted', 'ingressRejected', 'traps', 'rootWorkflows', 'childWorkflows', 'totalWorkflows', 'workflowSteps', 'processedEndpointMessages', 'taskAttempts', 'dispatches', 'requestItems', 'resultItems', 'scheduleItems', 'eventItems', 'wireItems', 'wireFramesOffered', 'reofferedFrames', 'verifiedCanonicalBlocks']}
    assert result['maintenanceTail']['finished']
    assert result['maintenanceTail']['certifiedThrough'] == ['1724'] * 16
    for row in result['perCanister']:
        assert int(row['pending']) == int(row.get('queuedRequests', 0)) == int(row['rejected']) == 0
        assert all(int(row['transport'][k]) == 0 for k in ['outgoing', 'incoming', 'completions', 'activeCalls'])
        assert row['retryBytesMatch']
    for row in [total, *by_function.values()]:
        row['residualInstructions'] = row['instructions'] - row['pageAccessInstructions']
    return {
        'wasm_sha256': packet['manifest']['wasmSha256'],
        'server_sha256': packet['manifest']['pocketIcSha256'],
        'configuration': packet['manifest']['configuration'],
        'work': work,
        'primary_rounds': result['rounds'],
        'primary_millis': result['simulatedMillis'],
        'complete_rounds': result['completedWithMaintenance']['rounds'],
        'complete_millis': result['completedWithMaintenance']['simulatedMillis'],
        'complete_cycles': result['completedWithMaintenance']['cyclesCharged'],
        'primary': result['nativeMemoryTrace']['primary']['replicated'],
        'complete': total,
        'tail': result['nativeMemoryTrace']['tail'],
        'discarded': discarded,
        'functions': dict(sorted(by_function.items())),
        'ingress': {k: v for k, v in ingress.items() if k != 'files'},
        'root_latency_millis': result.get('rootLatencyMillis'),
        'queue_delay_millis': result.get('queueDelayMillis'),
        'workflow_latency_millis': result['latencyMillis'],
        'physical_calls': int(result['physicalCalls']),
        'scheduler_turns': int(result['schedulerTurns']),
        'instruction_yields': int(result['instructionYields']),
        'memory_after_drain': {key: sum(int(row['memory_metrics'][key]) for row in result['resourcesAfterDrain']['rows']) for key in ['wasm_memory_size', 'stable_memory_size']},
    }

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--source-root', type=Path, default=ROOT.parents[3], help='repository containing the archived raw runs')
    args = parser.parse_args()
    control, candidate = load(ROOT / 'control', args.source_root), load(ROOT / 'candidate', args.source_root)
    assert control['configuration'] == candidate['configuration']
    assert control['configuration']['budget'] == '500000000'
    assert control['work'] == candidate['work']
    assert control['server_sha256'] == candidate['server_sha256']
    changes = {}
    for name in ['instructions', 'pageAccessInstructions', 'residualInstructions']:
        a, b = control['complete'][name], candidate['complete'][name]
        changes[name] = {'absolute': b - a, 'percent': 100 * (b / a - 1)}
    for name in ['primary_rounds', 'complete_rounds', 'complete_cycles', 'physical_calls']:
        a, b = control[name], candidate[name]
        changes[name] = {'absolute': b - a, 'percent': 100 * (b / a - 1)}
    for name in sorted(set(control['functions']) | set(candidate['functions'])):
        a, b = control['functions'][name], candidate['functions'][name]
        changes[name] = {'instructions': b['instructions'] - a['instructions'], 'percent': 100 * (b['instructions'] / a['instructions'] - 1)}
    summary = {'scope': 'One completed run per artifact; fixed 500M Reactor turn budget. Full means primary plus normal maintenance. Residual is total minus the reported heap page component, not pure CPU.', 'control': control, 'candidate': candidate, 'changes': changes}
    (ROOT / 'summary.json').write_text(json.dumps(summary, indent=2) + '\n')
    print(json.dumps({'matched_work': control['work'], 'changes': changes}, indent=2))

if __name__ == '__main__':
    main()
