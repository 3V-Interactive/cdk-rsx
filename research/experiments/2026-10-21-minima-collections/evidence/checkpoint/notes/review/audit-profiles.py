#!/usr/bin/env python3
"""Audit only bounded profiles and their one-execution companions.

Truncated stack details are explicitly reported as a failed qualification even
when complete cost ledgers independently reconcile. No IC/server mutation.
"""
import collections
import datetime
import gzip
import json
from pathlib import Path
import runpy
import sys

OUT = Path('/srv/shared/code/icrustmem/playground/minima-collections-20261021/results/review')
lib = runpy.run_path(str(OUT / 'audit-ic.py'))
packet = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else lib['PACKET']
load, digest, receipt, model = [lib[name] for name in ['load', 'digest', 'receipt', 'model']]
complete = (packet / 'results.json').exists()
result = load(packet / ('results.json' if complete else 'failure.json'))
rows = result['rows'] if complete else result['completedRows']
profiles = result['profiles'] if complete else result['completedProfiles']
row_by_label = {row['label']: row for row in rows}
saved_by_label = {row['label']: row for row in profiles}
module = result['artifacts']['normal']['wasmSha256']
checks = []
sum_fields = ['static_instructions', 'dynamic_instructions', 'api_instructions',
              'stable_api_instructions', 'heap_page_instructions',
              'stable_page_instructions', 'other_known_instructions']

for directory in sorted((packet / 'traces').glob('profile-*')):
    if not (directory / 'receipt.json').exists():
        continue
    label = directory.name.removeprefix('profile-')
    source_row = row_by_label.get(label)
    if source_row is None and label in ['bloom-99miss-32-scalar', 'bloom-99miss-32-grouped']:
        source_row = {**row_by_label[label.replace('-32-', '-100-')], 'count': 32, 'label': label}
    if source_row is None and label == 'hll-p16-duplicate-32-batch':
        source_row = {**row_by_label['hll-p16-duplicate-1000-batch'], 'count': 32, 'label': label}
    if source_row is None:
        raise AssertionError(f'Bounded profile lacks declared source row: {label}')
    profile_receipt, profile_rows = receipt(directory / 'receipt.json', 1, source_row['method'], module)
    reference_receipt, reference_rows = receipt(packet / 'traces' / ('reference-' + label) / 'receipt.json', 1, source_row['method'], module)
    assert profile_receipt['profile'] is True and reference_receipt['profile'] is False
    compressed = (directory / 'trace.json.gz').read_bytes()
    raw = gzip.decompress(compressed)
    assert digest(raw) == profile_receipt['rawSha256'] and len(raw) == profile_receipt['rawBytes']
    trace = json.loads(raw)
    assert len(trace['executions']) == 1
    execution = trace['executions'][0]
    assert execution['instructions'] == profile_rows[0]['instructions']
    profile = execution['instruction_profile']
    assert profile['truncated'] is False and profile['page_details_truncated'] is False
    ledger = profile['ledger']
    assert ledger['reconciled'] is True
    assert int(ledger['unexplained_instructions']) == 0
    assert int(ledger['adjustment']) == 0
    assert sum(int(ledger[key]) for key in sum_fields) == int(ledger['raw_instructions'])
    assert int(ledger['raw_instructions']) == int(ledger['reported_instructions']) == int(execution['instructions'])
    assert sum(int(row['instructions']) for row in profile['blocks']) == int(ledger['static_instructions'])
    assert all(int(row['instructions']) == int(row['weight']) * int(row['hits']) for row in profile['blocks'])
    dynamic = collections.Counter()
    for row in profile['dynamic_charges']:
        dynamic[row['category']] += int(row['instructions'])
    assert dynamic['stable_api'] == int(ledger['stable_api_instructions'])
    assert dynamic['bulk_length'] == int(ledger['dynamic_instructions'])
    assert sum(dynamic.values()) == int(ledger['stable_api_instructions']) + int(ledger['dynamic_instructions'])
    assert sum(sum(int(row[field]) for field in ['base_instructions', 'byte_instructions', 'direct_instructions']) for row in profile['api_calls']) == int(ledger['api_instructions'])
    assert sum(int(row['instructions']) for row in profile['rules']) == int(ledger['raw_instructions'])
    pages = collections.Counter()
    for row in profile['page_charges']:
        assert int(row['instructions']) == 80_000
        pages[row['memory']] += int(row['instructions'])
    assert pages['heap'] == int(ledger['heap_page_instructions']) == int(execution['page_access_instructions'])
    assert pages['stable'] == int(ledger['stable_page_instructions'])
    # Stack cost buckets remain complete even if individual attribution frames
    # were bounded away. Completeness flags still determine qualification.
    assert sum(int(row['instructions']) for row in profile['stack_charges']) == int(ledger['raw_instructions'])
    rules = {row['rule_id']: row for row in profile['rules']}
    direct = int(rules.get('ic.stable.read.direct.v1', {}).get('events', 0))
    native = int(rules.get('ic.stable.read.native.v1', {}).get('events', 0))
    saved = saved_by_label.get(label)
    observer_delta = int(profile_rows[0]['instructions']) - int(reference_rows[0]['instructions'])
    if saved is not None:
        assert saved['profile']['ledger'] == ledger
        assert int(saved['observerInstructionDelta']) == observer_delta
        assert saved['profile']['stackDetailsTruncated'] == profile['stack_details_truncated']
        assert saved['measurement'] == saved['unprofiledCompanion']['measurement']
        measurement = saved['measurement']
        wanted = model(source_row, int(saved['start']))
        if wanted[0] is not None:
            assert int(measurement['checksum']) == wanted[0]
        assert int(measurement['found']) == wanted[1]
    checks.append({'label': label, 'instructions': int(execution['instructions']),
                   'static': int(ledger['static_instructions']),
                   'dynamic': int(ledger['dynamic_instructions']),
                   'api': int(ledger['api_instructions']),
                   'stableApi': int(ledger['stable_api_instructions']),
                   'heapFees': pages['heap'], 'stableFees': pages['stable'],
                   'directStableReads': direct, 'nativeStableReads': native,
                   'observerInstructionDelta': observer_delta,
                   'stackDetailsTruncated': profile['stack_details_truncated'],
                   'acceptedByRunner': saved is not None,
                   'costLedgerArithmetic': 'PASS'})

degraded = [row['label'] for row in checks if row['stackDetailsTruncated']]
report = {'status': 'PASS' if complete and not degraded else 'PARTIAL_QUALIFICATION_FAILED',
          'recordedUtc': datetime.datetime.now(datetime.timezone.utc).isoformat(),
          'packet': str(packet), 'boundedProfiles': len(checks), 'degradedStackProfiles': degraded,
          'profiles': checks,
          'scope': 'All seven ledger components, block weights, dynamic categories, API costs, rule totals, page charges, and stack cost bucket sums independently reconcile. Full trace decompression is restricted to these one-execution profiles. Complete costs do not erase incomplete stack attribution.'}
destination = OUT / ('profiles-' + packet.name + '.json')
destination.write_text(json.dumps(report, indent=2) + '\n')
print(json.dumps(report, indent=2))
