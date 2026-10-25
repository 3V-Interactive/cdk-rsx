#!/usr/bin/env python3
"""Recompute persistent footprint unions, capacities and exact payload ranges."""
import collections
import gzip
import hashlib
import json
import pathlib

EVIDENCE = pathlib.Path(__file__).resolve().parents[1] / 'evidence'
SOURCE = '6c8f9990839637badef9fdd8a98ada9b6f39571e'


def load(name):
    path = EVIDENCE / name
    if path.exists():
        raw = path.read_bytes()
        return json.loads(raw), hashlib.sha256(raw).hexdigest(), name
    path = path.with_suffix(path.suffix + '.gz')
    raw = path.read_bytes()
    return json.loads(gzip.decompress(raw)), hashlib.sha256(raw).hexdigest(), path.name


def footprint(events, tier, kinds, unit):
    pages = set()
    for event in events:
        if event['placement'] != tier or event['kind'] not in kinds:
            continue
        at = event['offset'] + (64 if tier == 0 else 0)
        pages.update(range(at // unit, (at + event['len'] - 1) // unit + 1))
    return sorted(pages)


def shape(blocks):
    # Exclude address/incarnation differences; compare complete static/dynamic
    # node counts, payload capacities and key extents instead.
    return collections.Counter(tuple(b[k] for k in ('category', 'capacity', 'len',
        'count', 'slab_capacity', 'first_key', 'last_key')) for b in blocks)


summary = {'source_commit': SOURCE, 'scope': 'persistent ranges only; no transient '
    'heap or IC page telemetry; +64 retained anchor included', 'inputs': [], 'rows': []}
for name in ('retained100', 'retained49152', 'stable49152'):
    data, digest, filename = load(f'native-ranges-{name}.json')
    assert data['source_commit'] == SOURCE
    assert len(data['rows']) == 4
    summary['inputs'].append({'file': filename, 'sha256': digest})
    for operation in ('insert_maximum', 'remove'):
        rows = {r['mode']: r for r in data['rows'] if r['operation'] == operation}
        assert set(rows) == {'ordinary', 'consuming'}
        for phase in ('before', 'after'):
            assert shape(rows['ordinary'][f'target_blocks_{phase}']) == shape(rows['consuming'][f'target_blocks_{phase}'])
        compared = {'case': name, 'operation': operation,
                    'target_shapes_before_after_equal': True, 'placements': []}
        for tier in (0, 1):
            if not any(e['placement'] == tier for r in rows.values() for e in r['events']):
                continue
            p = {'placement': tier}
            for mode, row in rows.items():
                total = {}
                for kind in ('read', 'lend', 'write'):
                    events = [e for e in row['events'] if e['kind'] == kind and e['placement'] == tier]
                    total[kind] = {'calls': len(events), 'bytes': sum(e['len'] for e in events)}
                for label, kinds in (('access', {'read', 'lend', 'write'}),
                                     ('dirty', {'write'}), ('read_or_lend', {'read', 'lend'})):
                    for size in (4096, 65536):
                        pages = footprint(row['events'], tier, kinds, size)
                        total[f'{label}_{size}'] = {'count': len(pages), 'pages': pages}
                total['categories'] = [c for c in row['summary']['categories'] if c['placement'] == tier]
                p[mode] = total
            compared['placements'].append(p)
        summary['rows'].append(compared)
    if name == 'retained100':
        summary['retained100_source_tail'] = data['rows'][0]['source_rightmost']
        exact = []
        for row in data['rows']:
            if row['operation'] != 'insert_maximum':
                continue
            for event in row['events']:
                if event['kind'] != 'write':
                    continue
                for block in row['target_blocks_after']:
                    if block['category'] != 'target_payload' or not (block['offset'] <= event['offset'] < block['offset'] + block['capacity']):
                        continue
                    physical = (1 << 24) + 64 + event['offset']
                    exact.append({'mode': row['mode'], 'slab': block,
                        'logical_range': [event['offset'], event['offset'] + event['len']],
                        'actual_retained_range': [physical, physical + event['len']],
                        'actual_64k_regions': list(range(physical // 65536, (physical + event['len'] - 1) // 65536 + 1))})
        summary['retained100_maximum_payload_writes'] = exact
print(json.dumps(summary, indent=2))
