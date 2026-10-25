#!/usr/bin/env python3
"""Extract compact, exact matched forum results; never launch a guest or build."""
import argparse
import csv
import hashlib
import json
from collections import Counter
from decimal import Decimal
from pathlib import Path


FORBIDDEN = 'game_of_compute_and_memory.md'


def load(path):
    return load_snapshot(path)[0]


def load_snapshot(path):
    path = Path(path).resolve()
    assert path.name != FORBIDDEN
    value = path.read_bytes()
    return json.loads(value), {'path': str(path), 'bytes': len(value),
                               'sha256': hashlib.sha256(value).hexdigest()}


def sha256_file(path):
    path = Path(path).resolve()
    assert path.name != FORBIDDEN
    digest = hashlib.sha256()
    with path.open('rb') as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b''):
            digest.update(chunk)
    return digest.hexdigest()


def write_json(path, value):
    with path.open('x') as output:
        output.write(json.dumps(value, indent=2) + '\n')


def write_csv(path, rows):
    assert rows
    with path.open('x', newline='') as output:
        writer = csv.DictWriter(output, fieldnames=list(rows[0]))
        writer.writeheader()
        writer.writerows(rows)


def total(row, metric):
    value = row[metric]
    return None if value is None else int(value['total'])


def exact_mean(value, samples):
    return None if value is None else str(Decimal(value) / Decimal(samples))


def primary_record(row):
    return {
        'label': row['label'], 'samples': row['samples'], 'physical_calls': row['calls'],
        'calls_per_sample': json.dumps(row['callsPerSample'], separators=(',', ':')),
        'warmup_excluded': row['warmup'],
        'instructions_total': total(row, 'instructions'),
        'instructions_mean_per_sample': exact_mean(total(row, 'instructions'), row['samples']),
        'heap_page_fees_total_included': total(row, 'heapPageFees'),
        'heap_page_fees_mean_per_sample': exact_mean(total(row, 'heapPageFees'), row['samples']),
        'stable_page_fees_total': total(row, 'stablePageFees'),
        'heap_access_regions_total': total(row, 'heapAccessRegions'),
        'heap_dirty_regions_total': total(row, 'heapDirtyRegions'),
        'dirty_page_tracking_complete': row['dirtyPageTrackingComplete'],
        'recorded_cycle_debit': row['cycleDebit'], 'reply_digest': row['replyDigest'],
        'raw_trace_local_path': row['tracePath'],
    }


def fresh_output(path):
    root = Path(__file__).resolve().parent
    output = Path(path).resolve()
    assert output.name != FORBIDDEN
    assert output.is_relative_to(root) and output != root
    assert not output.exists(), 'Refusing to overwrite or reuse an existing packet: ' + str(output)
    output.mkdir(parents=True, exist_ok=False)
    return output


def host_hashes(run):
    return {name: row['sha256'] for name, row in run['host'].items()}


def hash_map_sha256(values):
    encoded = json.dumps(values, sort_keys=True, separators=(',', ':')).encode()
    return hashlib.sha256(encoded).hexdigest()


def host_qualification(before, after, comparison, candidate, receipt, reference, paths):
    """Permit only a coordinator-qualified exact pair, never a filename allowlist."""
    old, new = host_hashes(before), host_hashes(after)
    changed = {name: {'beforeSha256': old.get(name), 'afterSha256': new.get(name)}
               for name in sorted(old.keys() | new.keys()) if old.get(name) != new.get(name)}
    result = {'status': 'EXACT_HOST_HASH_MATCH', 'beforeHashMapSha256': hash_map_sha256(old),
              'afterHashMapSha256': hash_map_sha256(new), 'changedInputs': changed,
              'receipt': None, 'scope': 'Identical recorded host input hashes are required by default.'}
    if receipt is None:
        assert not changed, 'Host inputs differ; supply the exact coordinator --host-adapter-receipt'
        return result

    approved, receipt_snapshot = load_snapshot(receipt)
    assert approved['format'] == 'community-host-adapter-qualification-v1'
    assert approved['status'] == 'COORDINATOR_QUALIFIED_EXACT_HOST_ADAPTER'
    assert approved['pin'] == before['session']['binarySha256'] == after['session']['binarySha256']
    assert changed, 'An adapter receipt must describe actual host differences'
    approved_changes = approved['changedConsumedHostInputs']
    assert set(changed) == set(approved_changes), 'Only the exact reviewed host SHA pairs are permitted'
    for name, value in changed.items():
        assert value['beforeSha256'] == approved_changes[name]['beforeSha256'], name
        assert value['afterSha256'] == approved_changes[name]['afterSha256'], name
        diff = approved_changes[name]['diff']
        checked = reference(diff['path'], 'host_only_adapter_diff', diff['sha256'])
        assert checked['bytes'] == diff['bytes'], name
        value['diffReceipt'] = checked

    def matches(pair):
        return (pair['candidate'] == candidate and pair['mode'] == comparison['mode']
                and all(Path(pair[key]['path']).resolve() == Path(path).resolve()
                        for key, path in paths.items()))

    selected = [pair for pair in approved['pairs'] if matches(pair)]
    assert len(selected) == 1, 'Receipt must bind this exact candidate, mode and input-file pair'
    pair = selected[0]
    for key, path in paths.items():
        expected = pair[key]
        checked = reference(path, 'qualified_adapter_input', expected['sha256'])
        assert checked['bytes'] == expected['bytes'], key
    assert pair['beforeHost'] == before['host']
    assert pair['afterHost'] == after['host']
    assert set(pair['hostMapping']) == set(old) == set(new)
    for name, value in pair['hostMapping'].items():
        assert value['before'] == pair['beforeHost'][name]
        assert value['after'] == pair['afterHost'][name]
        assert value['unchanged'] is (old[name] == new[name])
    for key in ['primaryRows', 'primarySamples', 'primaryPhysicalCalls']:
        assert pair[key] == comparison[key], key
    assert pair['recoveryRecords'] == comparison['lifecycleRows'] == len(before['lifecycle']) == len(after['lifecycle'])
    assert pair['primaryBusinessProtocolComparison'] == pair['allRecoveryStatus'] == 'PASS'
    assert pair['allowedTaxonomyWorkDelta'] is (comparison['mode'] == 'taxonomy-consumed')
    assert comparison['mode'] in ['exact', 'taxonomy-consumed']
    assert pair['postPrimaryDiagnostics'] == after['profileDiagnostics']
    assert after['profileDiagnostics']['status'] == 'NOT_RUN_POST_PRIMARY_ORIGIN_DIAGNOSTICS'
    assert after.get('taxonomyReadPolicy') == ('consumed' if pair['allowedTaxonomyWorkDelta'] else 'window')
    old_primary = [row for row in before['rows'] if not row['diagnostic']]
    new_primary = [row for row in after['rows'] if not row['diagnostic']]
    assert [row['label'] for row in old_primary] == [row['label'] for row in new_primary]
    assert pair['rawPrimaryReplyDigestsAllEqual'] is all(
        left['replyDigest'] == right['replyDigest'] for left, right in zip(old_primary, new_primary))

    omitted = approved['omittedPostPrimaryWork']
    for key in ['stateChangingBusinessCallsOmitted', 'primaryCallsOmitted', 'recoveryCallsOmitted']:
        assert omitted[key] == 0, key
    assert omitted['capacityFixturePreserved'] is True
    assert omitted['instructionOriginDiagnostics'] == 'NOT_RUN'
    assert omitted['cacheInvalidatingNoopUpdates'] == 13
    assert after['engagementCapacity']['status'] == 'PASS'
    old_labels = [row['label'] for row in before['rows']]
    new_labels = [row['label'] for row in after['rows']]
    assert len(set(old_labels)) == len(old_labels) and len(set(new_labels)) == len(new_labels)
    assert not set(new_labels) - set(old_labels), 'Adapter adds no measurement rows'
    missing = [row for row in before['rows'] if row['label'] not in set(new_labels)]
    assert all(row['diagnostic'] for row in missing), 'Adapter omits no primary row'
    profiles = [row for row in missing if row.get('profiles')]
    companions = [row for row in missing if not row.get('profiles')]
    assert len(profiles) == omitted['profileQueries'] == 11
    assert len(companions) == omitted['readOnlyCompanionQueries'] == 5
    assert all(row['label'].startswith('diagnostic-graph-') for row in companions)
    assert [label for label in old_labels if label in set(new_labels)] == new_labels
    for row in profiles + companions:
        assert row['calls'] == row['samples'] == 1 and row['warmup'] is False
        assert all(name.startswith('canister_query ') for name in row['functions'])
    receipt_ref = reference(receipt, 'coordinator_qualified_host_adapter', receipt_snapshot['sha256'])
    result.update(status='COORDINATOR_QUALIFIED_EXACT_HOST_ADAPTER', receipt=receipt_ref,
                  candidate=candidate, comparisonMode=pair['mode'],
                  approvedProof={key: pair[key] for key in [
                      'primaryRows', 'primarySamples', 'primaryPhysicalCalls', 'recoveryRecords',
                      'primaryBusinessProtocolComparison', 'allRecoveryStatus',
                      'rawPrimaryReplyDigestsAllEqual', 'allowedTaxonomyWorkDelta']},
                  omittedPostPrimaryWork=omitted, omittedDiagnosticLabels=[row['label'] for row in missing],
                  sourceChanges=approved['sourceChanges'], qualificationBasis=approved['qualificationBasis'],
                  reviewReference=approved['reviewReference'],
                  scope='Approval is limited to this exact measured host-adapter pair and comparison. '
                        'Engine-family qualification and candidate acceptance remain separate; '
                        'post-primary origin diagnostics/companions/cache no-ops are NOT_RUN.')
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--before', required=True, type=Path)
    parser.add_argument('--after', required=True, type=Path)
    parser.add_argument('--comparison', required=True, type=Path)
    parser.add_argument('--candidate', required=True)
    parser.add_argument('--out', required=True, type=Path)
    parser.add_argument('--policy-receipt', type=Path)
    parser.add_argument('--host-adapter-receipt', type=Path)
    parser.add_argument('--coordinator-status', default='PENDING_ACCEPTANCE')
    args = parser.parse_args()
    packet_root = Path(__file__).resolve().parent
    output = args.out.resolve()
    assert output.is_relative_to(packet_root) and output != packet_root
    assert not output.exists(), 'Refusing to reuse an existing packet: ' + str(output)
    before_dir, after_dir = args.before.resolve(), args.after.resolve()
    before, before_snapshot = load_snapshot(before_dir / 'results.json')
    after, after_snapshot = load_snapshot(after_dir / 'results.json')
    comparison, comparison_snapshot = load_snapshot(args.comparison)
    references = {}

    def reference(path, kind, expected=None):
        path = Path(path).resolve()
        assert path.name != FORBIDDEN
        key = str(path)
        if key not in references:
            references[key] = {'localPath': key, 'bytes': path.stat().st_size,
                               'sha256': sha256_file(path), 'kind': kind,
                               'payloadIncluded': False}
        if expected is not None:
            assert references[key]['sha256'] == expected, key
        return references[key]

    for snapshot in [before_snapshot, after_snapshot, comparison_snapshot]:
        reference(snapshot['path'], 'immutable_measured_input', snapshot['sha256'])

    assert comparison['status'] == 'PASS_EXACT_BUSINESS_AND_PROTOCOL_COMPARISON'
    assert before['status'] == after['status'] == 'PASS'
    assert before['businessStatus'] == after['businessStatus'] == 'PASS'
    assert before['fixture'] == after['fixture'] == comparison['fixture']
    assert before['config'] == after['config'] == comparison['config']
    assert before['samples'] == after['samples'] == comparison['samples']
    assert before['session']['binarySha256'] == after['session']['binarySha256'] == comparison['pin']
    assert before['artifact']['wasmSha256'] == comparison['beforeArtifact']
    assert after['artifact']['wasmSha256'] == comparison['afterArtifact']
    assert before['artifact']['interfaceSha256'] == after['artifact']['interfaceSha256']
    host_proof = host_qualification(before, after, comparison, args.candidate,
                                    args.host_adapter_receipt, reference, {
                                        'beforeResult': before_dir / 'results.json',
                                        'afterResult': after_dir / 'results.json',
                                        'comparison': args.comparison})
    old_rows = {row['label']: row for row in before['rows'] if not row['diagnostic']}
    new_rows = {row['label']: row for row in after['rows'] if not row['diagnostic']}
    assert len(old_rows) == sum(not row['diagnostic'] for row in before['rows'])
    assert len(new_rows) == sum(not row['diagnostic'] for row in after['rows'])
    assert list(old_rows) == list(new_rows) == [row['label'] for row in comparison['rows']]
    assert len(old_rows) == comparison['primaryRows']
    assert sum(row['samples'] for row in old_rows.values()) == comparison['primarySamples']
    assert sum(row['calls'] for row in old_rows.values()) == comparison['primaryPhysicalCalls']

    csv_rows, function_rows = {'before': [], 'after': []}, []
    deltas = []
    for compared in comparison['rows']:
        label = compared['label']
        old, new = old_rows[label], new_rows[label]
        for field in ['samples', 'calls', 'callsPerSample', 'warmup']:
            assert old[field] == new[field], (label, field)
        assert old['samples'] == compared['samples'] and old['calls'] == compared['physicalCalls']
        assert sum(old['callsPerSample']) == old['calls']
        assert compared['businessRepliesEqual'] is True
        assert (old['replies'] == new['replies']) == compared['rawRepliesEqual']
        instruction_delta = total(new, 'instructions') - total(old, 'instructions')
        disposition = 'cheaper' if instruction_delta < 0 else 'costlier' if instruction_delta > 0 else 'tied'
        assert disposition == compared['disposition']
        for metric in ['instructions', 'heapPageFees']:
            for side, row in [('before', old), ('after', new)]:
                assert total(row, metric) == int(compared[metric][side + 'Total'])
            assert total(new, metric) - total(old, metric) == int(compared[metric]['deltaTotal'])
        for side, row in [('before', old), ('after', new)]:
            assert sum(value['calls'] for value in row['functions'].values()) == row['calls']
            csv_rows[side].append(primary_record(row))
            for function, value in row['functions'].items():
                function_rows.append({'side': side, 'label': label, 'function': function,
                                      'physical_calls': value['calls'],
                                      'instructions_total': value['instructions']['total'],
                                      'included_heap_page_fees_total': value['pageFees']['total']})
            reference(row['tracePath'], 'primary_raw_trace')
        deltas.append({
            'label': label, 'samples': old['samples'], 'physical_calls': old['calls'],
            'before_instructions_total': total(old, 'instructions'),
            'after_instructions_total': total(new, 'instructions'),
            'instructions_delta_total': instruction_delta,
            'instructions_delta_mean_per_sample': exact_mean(instruction_delta, old['samples']),
            'instructions_delta_percent': compared['instructions']['deltaPercent'],
            'before_heap_page_fees_total_included': total(old, 'heapPageFees'),
            'after_heap_page_fees_total_included': total(new, 'heapPageFees'),
            'heap_page_fees_delta_total': total(new, 'heapPageFees') - total(old, 'heapPageFees'),
            'heap_page_fees_delta_percent': compared['heapPageFees']['deltaPercent'],
            'stable_page_fees_delta_total': (
                None if total(old, 'stablePageFees') is None or total(new, 'stablePageFees') is None
                else total(new, 'stablePageFees') - total(old, 'stablePageFees')),
            'business_replies_equal': compared['businessRepliesEqual'],
            'raw_replies_equal': compared['rawRepliesEqual'], 'disposition': disposition,
        })
    dispositions = Counter(row['disposition'] for row in deltas)
    assert all(dispositions[key] == comparison[key] for key in ['cheaper', 'tied', 'costlier'])

    lifecycle, capacity, run_summaries = [], [], {}
    assert [row['name'] for row in before['lifecycle']] == [row['name'] for row in after['lifecycle']]
    for side, run, directory in [('before', before, before_dir), ('after', after, after_dir)]:
        manifest = load(run['artifact']['manifestPath'])
        assert manifest['sourceUnchangedDuringBuild'] is True
        assert manifest['wasmSha256'] == run['artifact']['wasmSha256']
        reference(run['artifact']['manifestPath'], 'canonical_build_manifest', run['artifact']['manifestSha256'])
        reference(run['artifact']['wasmPath'], 'prepared_wasm', run['artifact']['wasmSha256'])
        reference(run['session']['binaryPath'], 'execution_server', run['session']['binarySha256'])
        for row in run['lifecycle']:
            assert row['status'] == 'PASS'
            stable_before = row.get('stableBefore', row.get('stableBeforeKeep', {}))
            stable_after = row.get('stableAfter', row.get('stableAfterKeep', {}))
            lifecycle.append({'side': side, 'name': row['name'], 'status': row['status'],
                              'stable_before_status': stable_before.get('status'),
                              'stable_after_status': stable_after.get('status'),
                              'stable_before_bytes': stable_before.get('bytes'),
                              'stable_after_bytes': stable_after.get('bytes'),
                              'stable_before_sha256': stable_before.get('sha256'),
                              'stable_after_sha256': stable_after.get('sha256'),
                              'full_stable_byte_verification': row.get('fullStableByteVerification'),
                              'raw_trace_local_path': row.get('tracePath')})
            if row.get('tracePath'):
                reference(row['tracePath'], 'lifecycle_raw_trace')
        for phase in ['installed', 'communityPopulated', 'beforeLifecycle', 'afterLifecycle']:
            status = run[phase]['status']
            capacity.append({'side': side, 'phase': phase, 'ic_total_accounting_memory_bytes': status['memory_size'],
                             'wasm_linear_heap_bytes': status['memory_metrics']['wasm_memory_size'],
                             'stable_memory_bytes': status['memory_metrics']['stable_memory_size'],
                             'wasm_linear_heap_limit_bytes': status['settings']['wasm_memory_limit'],
                             'scope': run['capacityLimitScope']})
        for name in ['results.json', 'receipt.json', 'rows.jsonl', 'accuracy.json', 'qualification-audit.json',
                     'session/receipt.json', 'session/shutdown.json']:
            path = directory / name
            if path.is_file():
                reference(path, 'raw_run_receipt')
        artifact_dir = Path(run['artifact']['manifestPath']).parent
        for suffix in ['source-archive.json.gz', 'source-before.json', 'build.json', 'SHA256SUMS', 'wire.json']:
            path = artifact_dir / ('forum-analytics-bench.' + suffix)
            if path.is_file():
                reference(path, 'local_only_source_or_build_receipt' if suffix.startswith('source-') else 'artifact_receipt')
        run_summaries[side] = {
            'directory': str(directory), 'status': run['status'], 'businessStatus': run['businessStatus'],
            'wholeCallLedgerStatus': run['performanceTraceStatus'], 'allRows': len(run['rows']),
            'primaryRows': len(old_rows), 'lifecycleChecks': len(run['lifecycle']),
            'artifact': run['artifact'], 'sourceUnchangedDuringBuild': manifest['sourceUnchangedDuringBuild'],
            'serverSha256': run['session']['binarySha256'], 'serverVersion': run['session']['binaryVersion'],
            'profileLimits': run['session']['instructionProfileLimits'],
            'profileDiagnostics': {key: value for key, value in run['profileDiagnostics'].items() if key != 'configuration'},
            'hostInputs': run['host'], 'buildProfile': manifest['canonicalBuild']['profile'],
        }
    reference(args.comparison, 'exact_coordinator_comparison')
    if args.policy_receipt:
        policy = load(args.policy_receipt)
        assert policy['preparedWasmSha256'] == after['artifact']['wasmSha256']
        reference(args.policy_receipt, 'actual_compiled_policy_receipt')
    summary = {
        'packetStatus': 'EXTRACTED_LOCAL_PROPOSAL', 'candidate': args.candidate,
        'coordinatorAcceptance': args.coordinator_status, 'exactComparisonStatus': comparison['status'],
        'comparisonMode': comparison['mode'], 'fixture': before['fixture'], 'config': before['config'],
        'primaryRows': comparison['primaryRows'], 'primarySamples': comparison['primarySamples'],
        'primaryPhysicalCalls': comparison['primaryPhysicalCalls'],
        'cheaper': comparison['cheaper'], 'tied': comparison['tied'], 'costlier': comparison['costlier'],
        'lifecycleChecksPerRun': len(before['lifecycle']), 'population': comparison['population'],
        'compiledPolicyStatus': policy['status'] if args.policy_receipt else 'NOT_SUPPLIED',
        'hostQualification': host_proof,
        'runs': run_summaries,
        'scope': comparison['scope'],
        'measurementLimits': [
            'Whole-call instructions already include fees; do not add the heap fee column again.',
            'Stable page fees are not separately exported and remain null, never zero.',
            'Query dirty tracking is unavailable; null dirty fields remain null.',
            'Diagnostic profile rows are excluded from primary CSVs; per-run PARTIAL/NOT_RUN status is preserved.',
            'Host latency is not IC execution cost or throughput and is omitted from these instruction tables.',
            'No sum of unrelated scenario means is presented as workload throughput.',
            'Allocated/accounting memory is neither live payload size nor host RSS.',
            'This packet copies no SDK source, source archive, source patch, Wasm or raw trace payload.',
        ],
    }
    # All validation and hashing above are read-only. Publish only into a fresh
    # folder, using exclusive file creation; failed/older packets stay intact.
    for snapshot in [before_snapshot, after_snapshot, comparison_snapshot]:
        assert sha256_file(snapshot['path']) == snapshot['sha256'], 'Measured input changed during extraction'
    if host_proof['receipt']:
        assert sha256_file(args.host_adapter_receipt) == host_proof['receipt']['sha256']
    output = fresh_output(output)
    for side in csv_rows:
        write_csv(output / ('primary-' + side + '.csv'), csv_rows[side])
    write_csv(output / 'primary-deltas.csv', deltas)
    write_csv(output / 'exact-function-calls.csv', function_rows)
    write_csv(output / 'lifecycle.csv', lifecycle)
    write_csv(output / 'capacity.csv', capacity)
    write_json(output / 'qualification-summary.json', summary)
    write_json(output / 'raw-receipts.json', {'scope': 'SHA256 and local paths only; payloads stay local.',
                                            'files': list(references.values())})
    print(json.dumps({key: summary[key] for key in ['candidate', 'primaryRows', 'primarySamples',
                                                  'primaryPhysicalCalls', 'cheaper', 'tied', 'costlier',
                                                  'coordinatorAcceptance']}))


if __name__ == '__main__':
    main()
