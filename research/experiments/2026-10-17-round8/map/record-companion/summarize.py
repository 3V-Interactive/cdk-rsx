#!/usr/bin/env python3
"""Pair identical derived-record cases; publish instruction and memory evidence."""
import json
import os
from pathlib import Path
from statistics import median

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[4]
OUT = Path(os.environ.get('RSX_RECORD_COMPANION_OUT',
    ROOT / 'research/artifacts/2026-10-17-round8/map-records')).resolve()
assert OUT.is_relative_to(ROOT / 'research/artifacts/2026-10-17-round8')


def load(name):
    return json.loads((OUT / name).read_text())


def key(row):
    return row['kind'], row['width'], row['size'], row['operation'], row['repetition']


execution = load('execution.json')
assert execution['status'] == 'complete' and len(execution['workers']) == 4
rows, populations = [], []
for placement in ['retained', 'stable']:
    old = load(f'control-{placement}.json')
    new = load(f'selected-{placement}.json')
    for report in [old, new]:
        assert report['status'] == 'complete'
        assert report['provenance_checked_before_execution_and_report'] is True
        assert len(report['observations']) == 108 and len(report['populations']) == 8
    before = {key(r): r for r in old['observations']}
    after = {key(r): r for r in new['observations']}
    assert len(before) == len(after) == 108 and before.keys() == after.keys()
    groups = {}
    for identity, previous in before.items():
        current = after[identity]
        assert (previous['count'], previous['checksum']) == (current['count'], current['checksum'])
        groups.setdefault(identity[:-1], []).append((previous, current))
    for (kind, width, size, operation), trials in sorted(groups.items()):
        assert sorted(a['repetition'] for a, _ in trials) == [0, 1, 2]
        row = {'placement': placement, 'collection': ['Map', 'NodeStore'][kind],
               'width': width, 'size': size, 'operation': operation, 'trials': trials}
        for counter in ['body_instructions', 'inner_instructions']:
            a, b = (median(t[i][counter] for t in trials) for i in [0, 1])
            row[counter] = {'before_median': a, 'after_median': b, 'change_percent': (b-a)*100/a}
        rows.append(row)
    a = {(r['kind'],r['width'],r['size']): r for r in old['populations']}
    b = {(r['kind'],r['width'],r['size']): r for r in new['populations']}
    assert len(a) == len(b) == 8 and a.keys() == b.keys()
    for identity in sorted(a):
        populations.append({'placement':placement,'collection':['Map','NodeStore'][identity[0]],
            'width':identity[1],'size':identity[2],'before':a[identity],'after':b[identity]})
assert len(rows) == 72 and len(populations) == 16
(OUT / 'comparison.json').write_text(json.dumps({'status':'complete','rows':rows,'populations':populations},indent=2)+'\n')
lines = ['# Ordinary-record object-profile companion', '',
         'IC instructions; medians of three repetitions. Negative changes are improvements.', '',
         '| Collection | Record bytes | Keys | Placement | Operation | Before body | After body | Change | Before inner | After inner |',
         '|---|---:|---:|---|---|---:|---:|---:|---:|---:|']
for row in rows:
    b, i = row['body_instructions'], row['inner_instructions']
    lines.append(f"| {row['collection']} | {row['width']} | {row['size']:,} | {row['placement']} | {row['operation']} | {b['before_median']:,} | {b['after_median']:,} | {b['change_percent']:+.2f}% | {i['before_median']:,} | {i['after_median']:,} |")
lines += ['', 'Committed population memory includes the same three inactive empty collections.', '',
          '| Collection | Record bytes | Keys | Placement | Before allocated bytes | After allocated bytes | Before private slots | After private slots |',
          '|---|---:|---:|---|---:|---:|---:|---:|']
for row in populations:
    a,b=(row[v]['populated']['store'] for v in ['before','after'])
    lines.append(f"| {row['collection']} | {row['width']} | {row['size']:,} | {row['placement']} | {a['allocated_block_bytes']:,} | {b['allocated_block_bytes']:,} | {a['private_slots']:,} | {b['private_slots']:,} |")
lines += ['', 'Full per-trial body/inner measurements, before/after capacities and all Store counters are in `comparison.json`. Setup and independent checks are excluded from measured instructions.']
(OUT / 'comparison.md').write_text('\n'.join(lines)+'\n')
print(f'{len(rows)} paired scenario rows, {len(populations)} population pairs')
