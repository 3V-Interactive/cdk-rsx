#!/usr/bin/env python3
"""Compare frozen PocketIC cohorts; no estimates of instruction-to-cycle cost."""
import json, statistics, sys
from pathlib import Path

base, candidate = map(Path, sys.argv[1:])
kinds = ('native-hash', 'heap-native-hash', 'heap-hash-map', 'native-vec', 'heap-native-vec', 'heap-vec')
selected = ('get-middle', 'get-miss', 'insert-one', 'replace-one', 'insert-128', 'get-1024', 'far-keys-point-get-32', 'scan', 'warm-get-16384')
output = {}

def mean(rows, field):
    return statistics.mean(int(row['sample'][field]) if field in ('body', 'hot') else int(row[field]) for row in rows)

def summary(rows):
    return {'body': mean(rows, 'body'), 'hot': mean(rows, 'hot'), 'cycles': mean(rows, 'observed_cycle_debit'), 'body_min': min(r['sample']['body'] for r in rows), 'body_max': max(r['sample']['body'] for r in rows), 'samples': len(rows)}

for kind in kinds:
    if not all((folder / f'{kind}-100000.json').exists() for folder in (base, candidate)): continue
    data = [json.loads((folder / f'{kind}-100000.json').read_text()) for folder in (base, candidate)]
    result = {}
    for case in dict.fromkeys(row['case'] for row in data[0]['samples']):
        rows = [[row for row in item['samples'] if row['case'] == case] for item in data]
        if not all(rows): continue
        result[case] = {'baseline': summary(rows[0]), 'candidate': summary(rows[1])}
    for case in ('same-key-32', 'near-keys-32', 'far-keys-32', 'spread-keys-32'):
        rows = [[row for sequence in item['consecutive_samples'] if sequence['case'] == case for row in sequence['calls']] for item in data]
        if not all(rows): continue
        result['separate-' + case] = {'baseline': summary(rows[0]), 'candidate': summary(rows[1])}
    output[kind] = {'operations': result, 'memory': [item['populated_memory'] for item in data], 'population': [{'body': item['population']['body'], 'hot': item['population']['hot'], 'steps': len(item['population']['steps']), 'largest_body_step': max(item['population']['steps'], key=lambda step: step['body'])} for item in data]}
    print('\n## ' + kind + '\n')
    print('| Operation | Baseline body | Candidate body | Body change | Baseline cycles | Candidate cycles | Cycle change |')
    print('|---|---:|---:|---:|---:|---:|---:|')
    for case, values in result.items():
        a, b = values['baseline'], values['candidate']
        print(f"| {case} | {a['body']:,.1f} | {b['body']:,.1f} | {100*(b['body']/a['body']-1):+.1f}% | {a['cycles']:,.1f} | {b['cycles']:,.1f} | {100*(b['cycles']/a['cycles']-1):+.1f}% |")
(candidate.parent / 'comparison.json').write_text(json.dumps(output, indent=2) + '\n')
