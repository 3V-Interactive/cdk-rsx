#!/usr/bin/env python3
"""Export already-audited bounded profiles and retained capacity inspections."""
import argparse
import csv
import hashlib
import json
from collections import Counter
from pathlib import Path

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('study', type=Path)
args = parser.parse_args()
results = args.study.absolute() / 'results'
load = lambda path: json.loads(path.read_bytes())


def pin(path):
    data = path.read_bytes()
    return {'path': str(path), 'bytes': len(data), 'sha256': hashlib.sha256(data).hexdigest()}


def side(cohort, suite):
    directory = results / cohort / (suite + '-run')
    result = load(directory / 'results.json')
    audit_path = results / cohort / (suite + '-audit.json')
    audit = load(audit_path)
    assert audit['status'] == 'PASS' and audit['resultSha256'] == pin(directory / 'results.json')['sha256']
    profiles = []
    for saved in result['profiles']:
        profile = saved['profile']
        trace, = [trace for trace in audit['traces'] if trace['label'] == 'profile-' + saved['label']]
        assert profile['ledger']['reconciled'] and int(profile['ledger']['unexplained_instructions']) == 0
        assert int(saved['observerInstructionDelta']) == 0
        pages = Counter()
        for charge in profile['pageCharges']:
            pages[charge['memory'] + ':' + charge['kind']] += 1
        rule_events = {rule['rule_id']: rule['events'] for rule in profile['rules']}
        profiles.append({'label': saved['label'], 'start': saved.get('start'), 'row': saved.get('row'),
                         'instructions': profile['instructions'], 'bodyCounter0': saved.get('bodyCounter0', saved['measurement'].get('body_instructions')),
                         'ledger': profile['ledger'], 'ruleEvents': rule_events,
                         'generalApiCallsAndInstructionCharges': profile['apiCalls'],
                         'chargedPageRegions': dict(pages), 'observerInstructionDelta': saved['observerInstructionDelta'],
                         'rawTrace': trace,
                         'stableReadWriteByteLengths': None, 'stableDynamicApiNames': None,
                         'unavailableReason': 'These raw profiles expose combined stable-api rule events/charges, direct/native read-rule events and native page charges, without stable API names or per-call byte lengths. No byte/call split is inferred.'})
    inspections = []
    for path in sorted((directory / 'inspection').glob('*.json')):
        value = load(path)
        if 'status' in value:
            inspections.append({'receipt': pin(path), 'memorySize': value['status'].get('memory_size'),
                                'memoryMetrics': value['status'].get('memory_metrics')})
    return {'result': pin(directory / 'results.json'), 'audit': pin(audit_path),
            'profiles': profiles, 'capacity': inspections, 'layout': result.get('layout')}


rows, capacity = [], []
for suite in ['core', 'sketches']:
    before, after = side('ops', suite), side('main', suite)
    assert [p['label'] for p in before['profiles']] == [p['label'] for p in after['profiles']]
    for a, b in zip(before['profiles'], after['profiles']):
        assert a['start'] == b['start'] and a['row'] == b['row']
        rows.append({'suite': suite, 'label': a['label'], 'before': a, 'after': b})
    capacity.append({'suite': suite, 'before': {key: value for key, value in before.items() if key != 'profiles'},
                     'after': {key: value for key, value in after.items() if key != 'profiles'}})
out = results / 'main'
summary = {'format': 'minima-final-bounded-profile-export-v1', 'status': 'PASS',
           'exporter': pin(Path(__file__).absolute()), 'profiles': rows,
           'scope': 'Exactly17 core+9 sketch diagnostic executions per side, each with a matched unprofiled companion and zero observer instruction delta. These are separate bounded scenarios, not the309 primary timing rows or all public APIs.'}
with (out / 'profiles-vs-matched-control.json').open('x') as stream:
    stream.write(json.dumps(summary, indent=2) + '\n')
columns = ['suite', 'label', 'side', 'instructions', 'bodyCounter0', 'static', 'dynamic', 'api', 'stableApi', 'heapFees', 'nativeStableFees', 'stableApiEvents', 'directReadEvents', 'nativeReadEvents', 'heapAccessed', 'heapDirty', 'stableAccessed', 'stableDirty']
with (out / 'profiles-vs-matched-control.csv').open('x', newline='') as stream:
    writer = csv.DictWriter(stream, fieldnames=columns)
    writer.writeheader()
    for row in rows:
        for name in ['before', 'after']:
            value = row[name]
            ledger, events, pages = value['ledger'], value['ruleEvents'], value['chargedPageRegions']
            record = {key: row[key] for key in ['suite', 'label']}
            record.update(side=name, instructions=value['instructions'], bodyCounter0=value['bodyCounter0'])
            for column, key in [('static', 'static'), ('dynamic', 'dynamic'), ('api', 'api'), ('stableApi', 'stable_api'), ('heapFees', 'heap_page'), ('nativeStableFees', 'stable_page')]:
                record[column] = ledger[key + '_instructions']
            for column, key in [('stableApiEvents', 'ic.stable.api.v1'), ('directReadEvents', 'ic.stable.read.direct.v1'), ('nativeReadEvents', 'ic.stable.read.native.v1')]:
                record[column] = events.get(key, '0')
            for column, key in [('heapAccessed', 'heap:access'), ('heapDirty', 'heap:dirty'), ('stableAccessed', 'stable:access'), ('stableDirty', 'stable:dirty')]:
                record[column] = pages.get(key, 0)
            writer.writerow(record)
with (out / 'capacity-vs-matched-control.json').open('x') as stream:
    stream.write(json.dumps({'status': 'RETAINED_INSPECTIONS_EXPORTED', 'rows': capacity,
                            'scope': 'Retained canister status/memory metrics and core layout records. These do not measure peak scratch use, allocator live bytes or native Collection size.'}, indent=2) + '\n')
print(json.dumps({'status': 'EXPORTED', 'profilePairs': len(rows), 'capacitySuites': len(capacity)}))
