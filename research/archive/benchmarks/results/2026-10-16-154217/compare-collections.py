#!/usr/bin/env python3
"""Create immutable, dated tables from completed, verified matched IC runs."""
import csv
import datetime
import hashlib
import json
import shutil
import statistics
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
paths = [Path(p).resolve() for p in sys.argv[1:]]
assert len(paths) == 4, 'collection before/after and map before/after required'
reports = [json.loads(p.read_text()) for p in paths]


def unit(sample):
    return sample.get('unit', 'entry' if sample['operation'] == 'build' else 'operation')


def keyed(report):
    groups = {}
    for sample in report['samples']:
        assert sample['operations'] > 0
        key = (sample['implementation'], sample['size'], sample['operation'], sample['operations'])
        groups.setdefault(key, []).append(sample)
    assert groups, 'empty report'
    for samples in groups.values():
        assert len(samples) == report['trials'], 'wrong trial count'
        assert sorted(s['trial'] for s in samples) == list(range(1, report['trials'] + 1)), 'missing/duplicate trial'
        assert len({unit(s) for s in samples}) == 1, 'inconsistent units'
    return groups


def median(samples, metric):
    return statistics.median(s[metric] / s['operations'] for s in samples)


for report in reports:
    assert report['status'] == 'complete', 'incomplete run'
    assert all(s.get('verified', s.get('full_contents_verified', False)) for s in report['samples'])
    assert report['finished_unix_ms'] >= report['started_unix_ms']
grouped = [keyed(r) for r in reports]
for index in (0, 2):
    before, after = reports[index:index + 2]
    for field in ('sizes', 'trials', 'workload', 'metric'):
        assert before[field] == after[field], f'unmatched {field}'
    for field in ('toolchain', 'pocketic_version', 'pocketic_sha256'):
        assert before['provenance'][field] == after['provenance'][field], f'unmatched {field}'
    b, a = grouped[index:index + 2]
    assert b.keys() == a.keys(), 'workloads differ'
    for key in b:
        assert unit(b[key][0]) == unit(a[key][0]), 'units differ between runs'
        old = {s['trial']: s.get('trace_sha256') for s in b[key]}
        new = {s['trial']: s.get('trace_sha256') for s in a[key]}
        assert old == new, 'input traces differ'

stamp = datetime.datetime.now(datetime.timezone.utc).strftime('%Y-%m-%d-%H%M%S')
archive = ROOT / 'results' / stamp
archive.mkdir()
for name, path in zip(('collections-before.json', 'collections-after.json', 'map-before.json', 'map-after.json'), paths):
    shutil.copy2(path, archive / name)
script_hash = hashlib.sha256(Path(__file__).read_bytes()).hexdigest()
shutil.copy2(__file__, archive / 'compare-collections.py')
lines = [f'# IC collection performance — {stamp} UTC', '',
    'Actual canisters on PocketIC 16 with the same pinned Rust compiler: cdk-rsx uses wasm64; upstream ic-cdk/stable-structures controls use wasm32. Each point workload restores the populated snapshot; every build checks all contents outside timing. Tables show median instructions per named unit across fresh trials. Body includes scoped access/finalization; loop excludes these boundaries. Neither is total billed IC work or wall time. Negative change means fewer instructions.', '',
    'Cell/Blob size is payload bytes; other sizes are entries. Cell growth doubles the payload, shrink halves it, and each runs one set from the restored state; replacement is 32 sets. Shrinking reuses capacity. Set and RTree use shuffled dense keys. Deque represents the Queue alias. RTree reads are exact-point searches, not window queries. Blob ranges read min(size, 256) bytes; prefix reads min(size, 16000). Read outputs include allocation; NodeStore includes returned ID encoding. Cell replacement input buffers are prepared before timing. Wasm capacity can therefore reflect transient allocations; allocated block bytes measure Store allocations, not process capacity. Placement of all collection resources is asserted at installation.', '',
    'These suites bind typed collection identities once and access them through normal scoped service views. They isolate collection costs; they do not measure every application module record lookup, key/value type, reference graph, async call or upgrade workload. Repeating deterministic traces establishes repeatability, not performance across all workloads.', '',
    f'Raw immutable runs: [before](bench/results/{stamp}/collections-before.json), [after](bench/results/{stamp}/collections-after.json), [Map before](bench/results/{stamp}/map-before.json), [Map after](bench/results/{stamp}/map-after.json). Each includes source/artifact/runner/server hashes. The runs contain {len(reports[0]["samples"]):,} collection and {len(reports[2]["samples"]):,} Map/control observations per side, with {reports[0]["trials"]} trials per case.', '',
    f'Report generator SHA-256: `{script_hash}`; its source is archived alongside the raw runs. Historical Map metric text says “Store opening”; the measured current endpoint uses startup-bound scoped service access.', '']

if all(100000 in r['sizes'] for r in reports):
    lines += ['## Selected changes at 100,000 entries or payload bytes', '',
        'Percent change in body instructions per unit; all detailed measurements, including regressions, follow.', '',
        '| Collection / operation | Retained | Stable |', '|---|---:|---:|']
    selections = [
        (2, 'rsx', 'Map construction', 'build'),
        (2, 'rsx', 'Map insert', 'insert-new'),
        (0, 'set', 'Set construction', 'build'),
        (0, 'deque', 'Deque construction', 'build'),
        (0, 'append-log', 'AppendLog construction', 'build'),
        (0, 'history-ring', 'HistoryRing overwrite', 'overwrite'),
        (0, 'node-store', 'NodeStore construction', 'build'),
        (0, 'rtree', 'RTree point hit', 'read'),
        (0, 'rtree', 'RTree absent point', 'miss'),
        (0, 'cell', 'Cell read (100,000 bytes)', 'read'),
        (0, 'cell', 'Cell replacement (100,000 bytes)', 'replace'),
        (0, 'blob', 'Blob range read (256 bytes)', 'read-range'),
    ]
    for index, kind, label, operation in selections:
        values = []
        for placement in ('retained', 'stable'):
            b, a = grouped[index:index + 2]
            keys = [k for k in b if k[:3] == (f'{kind}-{placement}', 100000, operation)]
            assert len(keys) == 1
            k = keys[0]
            values.append((median(a[k], 'instructions') / median(b[k], 'instructions') - 1) * 100)
        lines.append(f'| {label} | {values[0]:+.1f}% | {values[1]:+.1f}% |')
    lines += ['', 'The RTree policy improves populated-point traversal but regresses the 100,000-entry absent-point trace. Some sequence single reads/misses also increase slightly; inspect the full tables before applying these results to an application. Map still has a substantial gap to the upstream controls. Archived mo:fast comparisons belong to the separate Map report and are not a matched before/after cohort here.', '']

for title, index in (('Other collections', 0), ('Map and upstream controls', 2)):
    b, a = grouped[index:index + 2]
    lines += [f'## {title}', '',
        '| Implementation | Size | Operation (count) | Unit | Before body/unit | After body/unit | Change | Before loop/unit | After loop/unit |',
        '|---|---:|---|---|---:|---:|---:|---:|---:|']
    for k in sorted(b):
        x, y = median(b[k], 'instructions'), median(a[k], 'instructions')
        u, v = median(b[k], 'loop_instructions'), median(a[k], 'loop_instructions')
        lines.append(f'| {k[0]} | {k[1]:,} | {k[2]} ({k[3]:,}) | {unit(b[k][0])} | {x:,.1f} | {y:,.1f} | {(y/x-1)*100:+.1f}% | {u:,.1f} | {v:,.1f} |')
    lines += ['', '### Populated memory', '',
        'Median bytes across trials. Capacities are management-canister metrics, not live heap or peak memory. Allocated bytes include block headers/slack and shared Store structures, not just user payload. Upstream allocated block bytes are unavailable.', '',
        '| Implementation | Size | Before allocated | After allocated | Before Wasm capacity | After Wasm capacity | Before stable capacity | After stable capacity |',
        '|---|---:|---:|---:|---:|---:|---:|---:|']

    def memory_metrics(samples):
        values = []
        for sample in samples:
            memory = sample['memory']
            counters = dict(memory['state']['counters'])
            values.append((counters.get('allocated_block_bytes'), memory['wasm_capacity_bytes'], memory['stable_capacity_bytes']))
        medians = []
        for column in zip(*values):
            assert all(v is None for v in column) or all(v is not None for v in column)
            medians.append(None if column[0] is None else statistics.median(column))
        return medians

    for k in sorted(b):
        if k[2] != 'build':
            continue
        x, y = memory_metrics(b[k]), memory_metrics(a[k])
        values = (x[0], y[0], x[1], y[1], x[2], y[2])
        cells = ['—' if v is None else f'{v:,.0f}' for v in values]
        lines.append(f'| {k[0]} | {k[1]:,} | ' + ' | '.join(cells) + ' |')
    lines.append('')

lines += ['## RTree traversal evidence', '',
    'IC node visits below include cursor continuation reloads; queries return exact grid points.', '',
    '| Placement | Entries | Before nodes/query | After nodes/query |', '|---|---:|---:|---:|']
b, a = grouped[:2]
for k in sorted(b):
    if k[0].startswith('rtree-') and k[2] == 'read':
        x, y = median(b[k], 'visited_nodes'), median(a[k], 'visited_nodes')
        lines.append(f'| {k[0]} | {k[1]:,} | {x:,.2f} | {y:,.2f} |')

native = []
for name in ('rtree-policy-before.csv', 'rtree-policy-after.csv'):
    path = ROOT / 'results' / name
    shutil.copy2(path, archive / name)
    with path.open() as source:
        native.append({r['geometry']: r for r in csv.DictReader(source)})
shutil.copy2(ROOT.parent / 'ver1/crates/cdk-rsx-bench/src/bin/spatial.rs', archive / 'spatial-probe.rs')
lines += ['',
    'The native six-geometry diagnostic measures traversal shape only, not IC instructions. Each trace builds 10,000 entries, reopens the Store and checks 32 queries against brute-force intersections. Raw CSVs and the probe source are archived with this report. These native CSVs do not carry the IC runner’s per-run provenance metadata.', '',
    '| Geometry | Before total node loads | After total node loads | Returned results |', '|---|---:|---:|---:|']
assert native[0].keys() == native[1].keys()
for name, r in native[0].items():
    t = native[1][name]
    assert r['result_count'] == t['result_count']
    lines.append(f'| {name} | {int(r["visited_nodes"]):,} | {int(t["visited_nodes"]):,} | {r["result_count"]} |')
lines.append('')
out = ROOT.parent / f'bench-{stamp}.md'
with out.open('x') as target:
    target.write('\n'.join(lines) + '\n')
print(out)
