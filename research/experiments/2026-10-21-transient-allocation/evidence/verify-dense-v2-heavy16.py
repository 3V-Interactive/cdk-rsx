#!/usr/bin/env python3
"""Verify the lean V2 rejection packet with Python's standard library only."""
import argparse
from collections import defaultdict
from functools import lru_cache
import hashlib
import json
from pathlib import Path
import sys

FIELDS = ['executions', 'instructions', 'pageAccessInstructions', 'access64', 'dirty64', 'errors']
EXPECTED_WORK = {'ingressSubmitted': 18000, 'ingressRejected': 0, 'rootWorkflows': 18000,
    'childWorkflows': 1200, 'totalWorkflows': 19200, 'workflowSteps': 594000, 'taskAttempts': 202800,
    'processedEndpointMessages': 180000, 'dispatches': 27600, 'wireItems': 360000,
    'reofferedFrames': 0, 'verifiedCanonicalBlocks': 1024, 'traps': 0}
SERVER = '2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f'
sha = lambda data: hashlib.sha256(data).hexdigest()
blank = lambda: {field: 0 for field in FIELDS}

def add(target, source):
    for field in FIELDS: target[field] += int(source[field])

def integer(value):
    assert not isinstance(value, bool)
    exact = int(value)
    assert str(exact) == str(value) and 0 <= exact < 2**64
    return exact

def range_count(ranges, memory_size):
    count, previous = 0, -1
    for start, end in ranges:
        start, end = integer(start), integer(end)
        assert previous <= start < end <= memory_size
        previous, count = end, count + end - start
    return count

def rows_summary(trace, module=None, strict=True, seen=None, functions=None):
    assert trace['format_version'] == 2 and integer(trace['wasm_page_size']) == 65536
    assert trace['server_binary_hash'] == SERVER
    if strict:
        for flag in ['truncated', 'dropped_instructions_incomplete', 'runtime_costs_truncated',
            'subnet_runtime_costs_truncated', 'runtime_cost_totals_incomplete', 'subnet_runtime_cost_totals_incomplete']:
            assert trace[flag] is False, flag
        assert integer(trace['dropped_executions']) == integer(trace['dropped_instructions']) == 0
    summary = {'replicated': blank(), 'discarded': blank()}
    by_api, previous = {}, -1
    for row in trace['executions']:
        sequence = integer(row['sequence_number'])
        assert sequence > previous
        previous = sequence
        if seen is not None:
            assert sequence not in seen
            seen.add(sequence)
        assert row['attempt'].get('instructions_available') is not False
        if strict:
            assert row.get('detail_truncated') is not True
            assert row['attempt'].get('memory_details_available') is not False
        if module:
            assert row['module_hash_kind'] == 'installed_uncompressed_sha256'
            assert row['module_hash'] == module
        memory = integer(row['wasm_memory_size'])
        accessed = range_count(row['accessed_pages'], memory)
        dirty = range_count(row['dirty_pages'], memory)
        for start, end in row['dirty_pages']:
            assert any(integer(a) <= integer(start) and integer(end) <= integer(b) for a, b in row['accessed_pages'])
        instructions, pages = integer(row['instructions']), integer(row['page_access_instructions'])
        assert pages == 80000 * (accessed + dirty) <= instructions
        api = row['api_type'].lower()
        measured = row['dirty_pages_tracked'] and 'query' not in api and 'inspect' not in api and not api.startswith('composite ')
        bucket = 'replicated' if measured else 'discarded'
        values = dict(zip(FIELDS, [1, instructions, pages, accessed, dirty, int(row['outcome'] == 'error')]))
        add(summary[bucket], values)
        if row['api_type'] not in by_api: by_api[row['api_type']] = {**blank(), 'measured': measured}
        assert by_api[row['api_type']]['measured'] == measured
        add(by_api[row['api_type']], values)
        if measured and functions is not None: add(functions.setdefault(row['function'], blank()), values)
    return {**summary, 'byApi': by_api,
        'firstSequence': integer(trace['executions'][0]['sequence_number']) if trace['executions'] else None,
        'lastSequence': integer(trace['executions'][-1]['sequence_number']) if trace['executions'] else None}

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('packet', nargs='?', type=Path, default=Path(__file__).resolve().parent)
    args = parser.parse_args()
    root = args.packet.resolve()
    load = lambda relative: json.loads((root / relative).read_bytes())
    manifest = load('packet-manifest.json')
    assert manifest['format'] == 'dense-v2-evidence-v1'
    expected_paths = {row['path'] for row in manifest['files']} | {'packet-manifest.json'}
    actual_paths = {str(path.relative_to(root)) for path in root.rglob('*') if path.is_file()}
    assert actual_paths == expected_paths, 'Missing or unexpected retained file'
    for row in manifest['files']:
        path = root / row['path']
        assert path.resolve().is_relative_to(root) and not path.is_symlink()
        data = path.read_bytes()
        assert len(data) == row['bytes'] and sha(data) == row['sha256'], row['path']
    for row in load('original-file-pins.json'):
        data = (root / row['packetPath']).read_bytes()
        assert len(data) == row['bytes'] and sha(data) == row['sha256']
    records = load('trace-factoring-index.json')['traces']
    trace_records = {row['packetPath']: row for row in records}
    assert len(trace_records) == len(records)

    @lru_cache(maxsize=64)
    def blob(digest):
        data = (root / 'blobs' / (digest + '.json')).read_bytes()
        assert sha(data) == digest
        return data

    @lru_cache(maxsize=1)
    def raw_trace(relative):
        row = trace_records[relative]
        descriptor = load(row['descriptor'])
        assert descriptor['format'] == 'factored-raw-json-v1'
        raw = b''.join(part.encode('utf8') if isinstance(part, str) else blob(part['blob']) for part in descriptor['parts'])
        assert len(raw) == row['rawBytes'] and sha(raw) == row['rawSha256'], relative
        return raw

    # Every trace, including the explicitly unqualified failure, restores exact
    # original bytes. Qualified completeness checks occur in the scope below.
    for row in records:
        raw_trace(row['packetPath'])
    capsule = load('capsule/index.json')
    for row in capsule['files']:
        data = (root / row['packetPath']).read_bytes()
        original = row['sourceRecord']
        assert sha(data) == original['sha256'] and len(data) == original['bytes']
        sources = load(row['artifact'] + '/manifest.json')['sources']
        assert original in sources
    results = {}
    for name, artifact in [
        ('baseline-nyxus-heavy2', 'baseline-nyxus-artifact'), ('baseline-hylix-heavy2', 'baseline-hylix-artifact'),
        ('candidate-nyxus-heavy', 'candidate-nyxus-artifact'), ('candidate-hylix-heavy', 'candidate-hylix-artifact')]:
        audit = load(name + '/heavy16-audit-final.json')
        receipt = load(name + '/process-receipt.json')
        launch = load(name + '/launch.json')
        assert audit['status'] == 'PASS' and audit['artifact_output_verification'] == 'all output bytes'
        assert receipt['returncode'] == 0 and receipt['source_unchanged'] and receipt['changed_inputs'] == []
        build = load(artifact + '/manifest.json')
        assert sha((root / artifact / 'manifest.json').read_bytes()) == launch['manifest_sha256']
        assert build['sourceUnchangedDuringBuild'] is True and build['features'] == []
        assert build['format'] == 'rrt-typed-root-artifacts-v1' and build['server']['sha256'] == SERVER
        assert load(artifact + '/reactor_cell.source-before.json') == build['sources']
        assert sha((root / artifact / 'reactor_cell.wasm').read_bytes()) == build['wasmSha256'] == audit['artifact_sha256'] == launch['wasm_sha256']
        for output in build['outputs']:
            retained = root / artifact / Path(output['path']).name
            if retained.exists():
                data = retained.read_bytes()
                assert len(data) == output['bytes'] and sha(data) == output['sha256']
        packets = list((root / name).glob('heavy-*.json'))
        assert len(packets) == 1
        packet_bytes = packets[0].read_bytes()
        assert sha(packet_bytes) == audit['result_sha256']
        packet = json.loads(packet_bytes)
        assert len(packet['runs']) == 1
        run = packet['runs'][0]
        for row in packet['manifest']['harness']:
            data = row['source'].encode('utf8')
            assert len(data) == row['bytes'] and sha(data) == row['sha256']
            assert launch['source_before'][row['path']] == row['sha256']
        config = packet['manifest']['configuration']
        for key, expected in {'canisters': 16, 'roundMillis': 600, 'budget': '500000000',
            'concurrency': 4096, 'batchBytes': 1900000, 'callbacks': 40, 'rates': [1000],
            'arrivalRounds': 30, 'batchSizes': [1024], 'dts': True, 'benchmarkingInstructionLimits': False,
            'nativeMemoryTracing': True, 'nativeTraceScope': 'complete'}.items(): assert config[key] == expected
        for key, expected in EXPECTED_WORK.items(): assert integer(run[key]) == expected
        assert audit['exact_work'] == EXPECTED_WORK and run['instructionProfile'] is None
        assert len(run['perCanister']) == 16
        for row in run['perCanister']:
            assert row['retryBytesMatch'] is True and row['reclaimPending'] is False
            for key in ['rejected', 'queuedRequests', 'pending', 'eventWaits']: assert integer(row[key]) == 0
            for key in ['outgoing', 'incoming', 'completions', 'activeCalls']: assert integer(row['transport'][key]) == 0
            for key in ['ready', 'callbackUnits', 'permits', 'immediateArmed']: assert integer(row['scheduler'][key]) == 0
            for key in ['failed', 'failedExecutions']: assert integer(row['workflow'][key]) == 0
            for key in ['callFailures', 'duplicateFrames']: assert integer(row['metrics'][key]) == 0
        def fleet(path):
            total = 0
            for row in run['perCanister']:
                value = row
                for key in path: value = value[key]
                total += integer(value)
            return total
        for path, expected in [(['admitted'], 18000), (['workflow', 'succeeded'], 19200),
            (['workflow', 'completed'], 594000), (['workflow', 'attempts'], 202800),
            (['metrics', 'acceptedFrames'], 360000), (['total'], 27600)]: assert fleet(path) == expected
        for key in ['sentBatches', 'receivedBatches', 'acknowledgements']: assert fleet(['metrics', key]) == integer(run['physicalCalls'])
        trace_dir = name + '/memory-trace/1000load-1024batch'
        indexes = {phase: load(trace_dir + '/' + phase + '/index.json') for phase in ['primary', 'completed']}
        totals = {phase: {'replicated': blank(), 'discarded': blank()} for phase in indexes}
        functions, seen = {}, set()
        for i in range(16):
            current, prior = indexes['completed']['files'][i], indexes['primary']['files'][i]
            assert current['canisterId'] == prior['canisterId'] and current['shards'][:len(prior['shards'])] == prior['shards']
            per_cell = {phase: {'replicated': blank(), 'discarded': blank()} for phase in indexes}
            previous = -1
            for index, shard in enumerate(current['shards']):
                relative = trace_dir + '/shards/' + Path(shard['path']).name
                record = trace_records[relative]
                assert record['rawBytes'] == shard['rawBytes'] and record['rawSha256'] == shard['rawSha256']
                assert record['originalGzipSha256'] == shard['gzipSha256']
                trace = json.loads(raw_trace(relative))
                assert trace['server_generation'] == indexes['completed']['identity']['serverGeneration']
                summary = rows_summary(trace, build['wasmSha256'], seen=seen, functions=functions)
                if summary['firstSequence'] is not None: assert summary['firstSequence'] > previous
                if summary['lastSequence'] is not None: previous = summary['lastSequence']
                for key in ['replicated', 'discarded', 'byApi', 'firstSequence', 'lastSequence']: assert summary[key] == shard[key]
                for bucket in ['replicated', 'discarded']:
                    add(per_cell['completed'][bucket], summary[bucket])
                    if index < len(prior['shards']): add(per_cell['primary'][bucket], summary[bucket])
            for phase in indexes:
                for bucket in ['replicated', 'discarded']:
                    assert per_cell[phase][bucket] == indexes[phase]['files'][i][bucket]
                    add(totals[phase][bucket], per_cell[phase][bucket])
        for phase in indexes:
            for bucket in ['replicated', 'discarded']: assert totals[phase][bucket] == indexes[phase][bucket]
        assert totals['primary'] == audit['primary'] and totals['completed'] == audit['complete']
        assert functions == audit['functions'] and len(seen) == audit['checked_trace_rows']
        tail = {field: totals['completed']['replicated'][field] - totals['primary']['replicated'][field] for field in FIELDS}
        assert tail == audit['tail'] == run['nativeMemoryTrace']['tail']
        assert run['maintenanceTail']['finished'] is True and run['maintenanceTail']['traps'] == []
        assert list(map(integer, run['maintenanceTail']['certifiedThrough'])) == [1724] * 16
        assert run['maintenanceTail']['storeReclamationAfter'] == [False] * 16
        if run['maintenanceTail']['samples']: assert run['maintenanceTail']['samples'][-1]['quiescent'] == [True] * 16
        for key, actual in [('primary_rounds', run['rounds']), ('tail_rounds', run['maintenanceTail']['rounds']),
            ('complete_rounds', run['completedWithMaintenance']['rounds']), ('complete_millis', run['completedWithMaintenance']['simulatedMillis']),
            ('complete_cycles', run['completedWithMaintenance']['cyclesCharged']), ('physical_calls', integer(run['physicalCalls']))]: assert audit[key] == actual
        assert run['completedWithMaintenance']['rounds'] == run['rounds'] + run['maintenanceTail']['rounds']
        assert run['completedWithMaintenance']['simulatedMillis'] == 600 * run['completedWithMaintenance']['rounds']
        assert run['completedWithMaintenance']['cyclesCharged'] == run['cyclesCharged'] + run['maintenanceTail']['cyclesCharged']
        assert audit['workflow_latency_millis'] == run['latencyMillis']
        memory = {key: sum(integer(row['memory_metrics'][key]) for row in run['resourcesAfterDrain']['rows'])
            for key in ['wasm_memory_size', 'stable_memory_size']}
        assert memory == audit['memory_after_drain']
        results[name] = {'physicalRows': len(seen), 'replicatedInstructions': totals['completed']['replicated']['instructions'],
            'heapPageInstructions': totals['completed']['replicated']['pageAccessInstructions'], 'rounds': audit['complete_rounds'],
            'latencyMillis': audit['workflow_latency_millis']}
        print('verified', name, len(seen), 'rows', flush=True)
    boot_rows = 0
    for name in ['baseline-nyxus-boot', 'baseline-hylix-boot', 'candidate-nyxus-boot', 'candidate-hylix-boot']:
        result = load(name + '/result.json')
        assert result['status'] == 'PASS'
        assert len(result['phases']) == 10
        for phase in result['phases']:
            relative = name + '/traces/' + phase['label'] + '/trace.json.gz'
            trace = json.loads(raw_trace(relative))
            summary = rows_summary(trace, result['wasmSha256'])
            expected = phase['summary']
            assert expected['truncated'] is False and expected['instructionTotalsComplete'] is True and expected['memoryDetailsComplete'] is True
            assert len(trace['executions']) == expected['observedExecutions'] == len(expected['rows'])
            boot_rows += len(trace['executions'])
            if '32' in phase['label']: assert len(trace['executions']) == 32
            for row, saved in zip(trace['executions'], expected['rows']):
                assert row['sequence_number'] == saved['sequence'] and row['function'] == saved['function']
                assert integer(row['instructions']) == integer(saved['instructions'])
                assert integer(row['page_access_instructions']) == integer(saved['pageAccessInstructions'])
                assert range_count(row['accessed_pages'], integer(row['wasm_memory_size'])) == integer(saved['accessedPages'])
                assert range_count(row['dirty_pages'], integer(row['wasm_memory_size'])) == integer(saved['dirtyPages'])
            for bucket, group in [('replicated', 'replicated'), ('discarded', 'query')]:
                for key, saved_key in [('executions', 'executions'), ('instructions', 'instructions'),
                    ('pageAccessInstructions', 'pageAccessInstructions'), ('access64', 'accessedPages'), ('dirty64', 'dirtyPages')]:
                    assert summary[bucket][key] == integer(expected['groups'][group][saved_key])
    profile_rows = 0
    for name in ['profile-baseline-hylix', 'profile-candidate-hylix']:
        trace = json.loads(raw_trace(name + '/capture/trace.json.gz'))
        rows_summary(trace)
        summaries = load(name + '/capture/profile-summary.json')
        profiles = [row for row in trace['executions'] if row.get('instruction_profile')]
        assert len(profiles) == len(summaries) == 2
        for row, summary in zip(profiles, summaries):
            ledger = row['instruction_profile']['ledger']
            assert ledger == summary['ledger'] and ledger['reconciled'] is True
            assert integer(ledger['unexplained_instructions']) == 0
            assert integer(ledger['reported_instructions']) == integer(row['instructions'])
            assert integer(ledger['heap_page_instructions']) == integer(row['page_access_instructions'])
            components = ['static_instructions', 'dynamic_instructions', 'api_instructions',
                'stable_api_instructions', 'heap_page_instructions', 'stable_page_instructions', 'other_known_instructions']
            assert sum(integer(ledger[key]) for key in components) + int(ledger['adjustment']) == integer(ledger['reported_instructions'])
            profile_rows += 1
    comparison = load('dense-v2-heavy16-comparison.json')
    assert comparison['decision'] == 'REJECT'
    for engine in ['nyxus', 'hylix']:
        b = load('baseline-' + engine + '-heavy2/heavy16-audit-final.json')
        c = load('candidate-' + engine + '-heavy/heavy16-audit-final.json')
        comp = comparison['engines'][engine]
        for phase in ['primary', 'complete']:
            for bucket in ['replicated', 'discarded']:
                for key in FIELDS:
                    delta = comp['scopes'][phase][bucket][key]
                    assert delta['baseline'] == b[phase][bucket][key] and delta['candidate'] == c[phase][bucket][key]
                    assert delta['delta'] == delta['candidate'] - delta['baseline']
    print(json.dumps({'status': 'PASS', 'retainedFiles': len(manifest['files']), 'rawTraceExports': len(records),
        'fullRuns': results, 'bootPhysicalRows': boot_rows, 'reconciledDiagnosticProfiles': profile_rows,
        'sourceAuditScope': 'local capsule + original strict live audit receipts; full compiler/registry/debug archives omitted',
        'compressedContainerScope': 'original raw JSON byte hashes verified; original gzip container hashes pinned only'}, indent=2))

if __name__ == '__main__':
    try: main()
    except (AssertionError, KeyError, ValueError, OSError) as error:
        print('FAIL:', type(error).__name__, error, file=sys.stderr)
        raise
