#!/usr/bin/env python3
"""Extract one completed baseline without manufacturing a comparison or gain."""
import argparse
import hashlib
import json
import sys
from pathlib import Path

sys.dont_write_bytecode = True
from extract import FORBIDDEN, fresh_output, load, load_snapshot, primary_record, sha256_file, write_csv, write_json


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--run', required=True, type=Path)
    parser.add_argument('--out', required=True, type=Path)
    parser.add_argument('--coordinator-status', default='PENDING_ACCEPTANCE')
    args = parser.parse_args()
    directory, output = args.run.resolve(), args.out.resolve()
    assert output.is_relative_to(Path(__file__).resolve().parent)
    assert output != Path(__file__).resolve().parent
    assert not output.exists(), 'Refusing to reuse an existing packet: ' + str(output)
    run, run_snapshot = load_snapshot(directory / 'results.json')
    assert run['status'] == run['businessStatus'] == 'PASS'
    primary = [row for row in run['rows'] if not row['diagnostic']]
    assert len({row['label'] for row in primary}) == len(primary)
    assert all(sum(row['callsPerSample']) == row['calls'] for row in primary)
    functions, lifecycle, capacity, refs = [], [], [], {}

    def reference(path, kind, expected=None):
        path = Path(path).resolve()
        assert path.name != FORBIDDEN
        key = str(path)
        if key not in refs:
            digest = hashlib.sha256()
            with path.open('rb') as source:
                for chunk in iter(lambda: source.read(1024 * 1024), b''):
                    digest.update(chunk)
            refs[key] = {'localPath': key, 'bytes': path.stat().st_size,
                         'sha256': digest.hexdigest(), 'kind': kind, 'payloadIncluded': False}
        if expected:
            assert refs[key]['sha256'] == expected

    for row in primary:
        assert sum(value['calls'] for value in row['functions'].values()) == row['calls']
        for function, value in row['functions'].items():
            functions.append({'label': row['label'], 'function': function, 'physical_calls': value['calls'],
                              'instructions_total': value['instructions']['total'],
                              'included_heap_page_fees_total': value['pageFees']['total']})
        reference(row['tracePath'], 'primary_raw_trace')
    for row in run['lifecycle']:
        assert row['status'] == 'PASS'
        prior = row.get('stableBefore', row.get('stableBeforeKeep', {}))
        later = row.get('stableAfter', row.get('stableAfterKeep', {}))
        lifecycle.append({'name': row['name'], 'status': row['status'],
                          'stable_before_status': prior.get('status'),
                          'stable_after_status': later.get('status'),
                          'stable_before_bytes': prior.get('bytes'),
                          'stable_after_bytes': later.get('bytes'),
                          'stable_before_sha256': prior.get('sha256'),
                          'stable_after_sha256': later.get('sha256'),
                          'full_stable_byte_verification': row.get('fullStableByteVerification'),
                          'raw_trace_local_path': row.get('tracePath')})
        if row.get('tracePath'):
            reference(row['tracePath'], 'lifecycle_raw_trace')
    for phase in ['installed', 'communityPopulated', 'beforeLifecycle', 'afterLifecycle']:
        status = run[phase]['status']
        capacity.append({'phase': phase, 'ic_total_accounting_memory_bytes': status['memory_size'],
                         'wasm_linear_heap_bytes': status['memory_metrics']['wasm_memory_size'],
                         'stable_memory_bytes': status['memory_metrics']['stable_memory_size'],
                         'wasm_linear_heap_limit_bytes': status['settings']['wasm_memory_limit'],
                         'scope': run['capacityLimitScope']})
    artifact = run['artifact']
    manifest = load(artifact['manifestPath'])
    assert manifest['sourceUnchangedDuringBuild'] is True
    assert manifest['wasmSha256'] == artifact['wasmSha256']
    reference(artifact['manifestPath'], 'canonical_manifest', artifact['manifestSha256'])
    reference(artifact['wasmPath'], 'prepared_wasm', artifact['wasmSha256'])
    reference(run['session']['binaryPath'], 'execution_server', run['session']['binarySha256'])
    for name in ['results.json', 'receipt.json', 'rows.jsonl', 'accuracy.json', 'qualification-audit.json',
                 'session/receipt.json', 'session/shutdown.json', 'population.json', 'graph-population.json',
                 'community-population.json']:
        path = directory / name
        if path.is_file():
            reference(path, 'raw_run_receipt')
    artifact_dir = Path(artifact['manifestPath']).parent
    for suffix in ['source-archive.json.gz', 'source-before.json', 'build.json', 'SHA256SUMS', 'wire.json']:
        path = artifact_dir / ('forum-analytics-bench.' + suffix)
        if path.is_file():
            reference(path, 'local_only_source_or_build_receipt' if suffix.startswith('source-') else 'artifact_receipt')
    keep = next(row for row in run['lifecycle'] if row['name'] == 'populated-same-artifact-keep-community-state')
    full_bytes = keep['fullStableByteVerification']
    summary = {
        'packetStatus': 'EXTRACTED_LOCAL_BASELINE_PROPOSAL', 'comparison': 'NONE_BASELINE_ONLY',
        'coordinatorAcceptance': args.coordinator_status, 'status': run['status'],
        'businessStatus': run['businessStatus'], 'wholeCallLedgerStatus': run['performanceTraceStatus'],
        'fixture': run['fixture'], 'config': run['config'], 'allRows': len(run['rows']),
        'primaryRows': len(primary), 'primarySamples': sum(row['samples'] for row in primary),
        'primaryPhysicalCalls': sum(row['calls'] for row in primary),
        'lifecycleChecks': len(run['lifecycle']), 'artifact': artifact,
        'sourceUnchangedDuringBuild': manifest['sourceUnchangedDuringBuild'],
        'buildProfile': manifest['canonicalBuild']['profile'],
        'serverSha256': run['session']['binarySha256'], 'serverVersion': run['session']['binaryVersion'],
        'profileLimits': run['session']['instructionProfileLimits'],
        'profileDiagnostics': {k: v for k, v in run['profileDiagnostics'].items() if k != 'configuration'},
        'fullStableByteVerification': full_bytes, 'keepScope': keep['scope'],
        'rollbackScope': 'Actual traps plus exact affected-owner/canary observations; no whole-Large stable-byte hash.',
        'graphEdges': run['graphPopulation']['exactEdges'], 'messages': run['communityPopulation']['messagePlan'],
        'population': {
            'public': {'calls': run['population']['batches'], 'instructions': run['population']['instructions'],
                       'includedHeapPageFees': run['population']['pageFees']},
            'graphs': {k: run['graphPopulation'][k] for k in ['calls', 'instructions', 'includedHeapPageFees']},
            'messages': {k: run['communityPopulation'][k] for k in ['calls', 'instructions', 'includedHeapPageFees']},
        },
        'measurementLimits': [
            'No candidate Large result is compared here; Small gains do not establish Large gains.',
            'Whole-call instructions already include fees; the separate fee column is heap only.',
            'Stable page fees and unavailable query dirty fields remain null, never zero.',
            'Diagnostic physical attribution remains PARTIAL and is excluded from primary CSVs.',
            'Population totals measure every committed import call and are not extrapolated from samples.',
            'Allocated/accounting memory is neither live payload size nor host RSS.',
            'No SDK source/archive/patch, Wasm or raw trace payload is copied into this packet.',
        ],
    }
    assert sha256_file(run_snapshot['path']) == run_snapshot['sha256'], 'Measured input changed during extraction'
    output = fresh_output(output)
    write_csv(output / 'primary.csv', [primary_record(row) for row in primary])
    write_csv(output / 'exact-function-calls.csv', functions)
    write_csv(output / 'lifecycle.csv', lifecycle)
    write_csv(output / 'capacity.csv', capacity)
    write_json(output / 'qualification-summary.json', summary)
    write_json(output / 'raw-receipts.json', {'scope': 'SHA256 and local paths only; payloads stay local.',
                                            'files': list(refs.values())})
    print(json.dumps({k: summary[k] for k in ['fixture', 'primaryRows', 'primarySamples',
                                            'primaryPhysicalCalls', 'lifecycleChecks',
                                            'fullStableByteVerification', 'coordinatorAcceptance']}))


if __name__ == '__main__':
    main()
