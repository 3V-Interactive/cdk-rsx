#!/usr/bin/env python3
"""Create immutable, dated tables from completed, verified matched IC runs."""
import argparse
import csv
import datetime
import hashlib
import json
import os
import shutil
import statistics
from pathlib import Path

from json_io import load_json

ROOT = Path(__file__).resolve().parents[1]
REPO = ROOT.parent
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('collections_before', type=Path)
parser.add_argument('collections_after', type=Path)
parser.add_argument('map_before', type=Path)
parser.add_argument('map_after', type=Path)
parser.add_argument('--store-before', type=Path, help='optional native store_trace CSV')
parser.add_argument('--store-after', type=Path, help='matched native store_trace CSV')
parser.add_argument('--check-only', action='store_true', help='validate matched inputs without writing a report')
parser.add_argument('--output-dir', type=Path, help='new directory for copied historical inputs and summaries')
parser.add_argument('--report', type=Path, help='new historical report path')
args = parser.parse_args()
paths = [p.resolve() for p in (args.collections_before, args.collections_after, args.map_before, args.map_after)]
reports = [load_json(p) for p in paths]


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
    # Runtime sources are expected to change. Timed canisters, workload generators,
    # runners and build settings must not silently change in a matched comparison.
    def harness_manifest(report):
        shared_build_inputs = {
            '../ver1/.cargo/config.toml', '../ver1/Cargo.toml', '../ver1/Cargo.lock',
            '../ver1/rust-toolchain.toml', '../ver1/tools/env.sh',
            '../ver1/tools/wasm-retain/env.sh',
        }
        return {
            path: digest for path, digest in report['provenance']['source_manifest'].items()
            if (not path.startswith('../') or path.startswith('../../cdk-rs-bench/') or path in shared_build_inputs)
            and Path(path).suffix in {'.rs', '.toml', '.lock', '.sh'}
        }
    assert harness_manifest(before) == harness_manifest(after), 'timed harness or build settings changed'
    b, a = grouped[index:index + 2]
    assert b.keys() == a.keys(), 'workloads differ'
    for key in b:
        assert unit(b[key][0]) == unit(a[key][0]), 'units differ between runs'
        old = {s['trial']: s.get('trace_sha256') for s in b[key]}
        new = {s['trial']: s.get('trace_sha256') for s in a[key]}
        assert old == new, 'input traces differ'

native_store = []
assert bool(args.store_before) == bool(args.store_after), 'both native Store traces are required'
for path in (args.store_before, args.store_after):
    if path:
        with path.open() as source:
            rows = list(csv.DictReader(source))
        assert len({row['case'] for row in rows}) == len(rows), 'duplicate native Store case'
        native_store.append({row['case']: row for row in rows})
if native_store:
    assert native_store[0].keys() == native_store[1].keys(), 'native Store workloads differ'
    for case, row in native_store[0].items():
        assert row['operations'] == native_store[1][case]['operations'], 'native Store operation counts differ'

historical = []
reference_directories = [ROOT / 'reference/mo-fast', ROOT / 'reference/mo-fast-collections']
for directory in reference_directories:
    imported = json.loads((directory / 'import.json').read_text())
    for name, digest in imported['verified_files'].items():
        assert hashlib.sha256((directory / name).read_bytes()).hexdigest() == digest, f'changed historical archive: {directory / name}'
historical.extend(json.loads((reference_directories[1] / 'selected.json').read_text()))
for row in json.loads((reference_directories[0] / 'results.json').read_text()):
    if row['family'] == 'mutable-map' and row['variant'] == 'direct' and row['size'] in (1000, 10000, 100000):
        historical.append(dict(kind='rsx', size=row['size'], operation=row['operation'],
            instructions=row['instructions'], operations=row['size'] if row['operation'] == 'build' else row['operations_per_sample'],
            source='results.json', source_operation=row['operation'], counter=1))

if args.check_only:
    print('Matched report inputs verified; no output written.')
    raise SystemExit

stamp = datetime.datetime.now(datetime.timezone.utc).strftime('%Y-%m-%d-%H%M%S')
archive = (args.output_dir or REPO / 'research/archive/benchmarks/results' / stamp).resolve()
out = (args.report or REPO / 'research/archive/benchmarks/reports' / f'bench-{stamp}.md').resolve()
assert not out.exists(), f'refusing to overwrite a report: {out}'
archive.mkdir(parents=True)
out.parent.mkdir(parents=True, exist_ok=True)
def link(name):
    return Path(os.path.relpath(archive / name, out.parent)).as_posix()
raw_names = [name + ('.gz' if path.suffix == '.gz' else '')
    for name, path in zip(('collections-before.json', 'collections-after.json', 'map-before.json', 'map-after.json'), paths)]
for name, path in zip(raw_names, paths):
    shutil.copy2(path, archive / name)
script_hash = hashlib.sha256(Path(__file__).read_bytes()).hexdigest()
shutil.copy2(__file__, archive / 'compare-collections.py')
shutil.copy2(Path(__file__).with_name('json_io.py'), archive / 'json_io.py')
for directory in reference_directories:
    shutil.copytree(directory, archive / directory.name)
lines = [f'# IC collection performance — {stamp} UTC', '',
    'Historical measured inputs retain their recorded source and workload; this comparison does not qualify the current SDK.', '',
    'Actual canisters on PocketIC 16 with the same pinned Rust compiler: cdk-rsx uses wasm64; upstream ic-cdk/stable-structures controls use wasm32. Each point workload restores the populated snapshot; every build checks all contents outside timing. Tables show median instructions per named unit across fresh trials. Body includes scoped access/finalization; loop excludes these boundaries. Neither is total billed IC work or wall time. Negative change means fewer instructions.', '',
    'Cell/Blob size is payload bytes; other sizes are entries. Cell growth doubles the payload, shrink halves it, and each runs one set from the restored state; replacement is 32 sets. Shrinking reuses capacity. Set and RTree use shuffled dense keys. Deque represents the Queue alias. RTree reads are exact-point searches, not window queries. Blob ranges read min(size, 256) bytes; prefix reads min(size, 16000). Read outputs include allocation; NodeStore includes returned ID encoding. Cell replacement input buffers are prepared before timing. Wasm capacity can therefore reflect transient allocations; allocated block bytes measure Store allocations, not process capacity. Placement of all collection resources is asserted at installation.', '',
    'These suites bind typed collection identities once and access them through normal scoped service views. They isolate collection costs; they do not measure every application module record lookup, key/value type, reference graph, async call or upgrade workload. Repeating deterministic traces establishes repeatability, not performance across all workloads.', '',
    f'Raw immutable runs: [before]({link(raw_names[0])}), [after]({link(raw_names[1])}), [Map before]({link(raw_names[2])}), [Map after]({link(raw_names[3])}). Each includes source/artifact/runner/server hashes. The runs contain {len(reports[0]["samples"]):,} collection and {len(reports[2]["samples"]):,} Map/control observations per side, with {reports[0]["trials"]} trials per case.', '',
    f'Report generator SHA-256: `{script_hash}`; its source is archived alongside the raw runs. Services bind at startup, but root access scopes still reopen Store with fixed anchor checks. Body includes that work; loop excludes it.', '']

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
            if not keys:
                values.append(None)
                continue
            assert len(keys) == 1
            k = keys[0]
            values.append((median(a[k], 'instructions') / median(b[k], 'instructions') - 1) * 100)
        if any(value is not None for value in values):
            cells = ['—' if value is None else f'{value:+.1f}%' for value in values]
            lines.append(f'| {label} | ' + ' | '.join(cells) + ' |')
    lines += ['', 'These are selected cases from the full cohort below. They do not establish performance across all key distributions, payloads or operations.', '']

regressions = []
for index in (0, 2):
    b, a = grouped[index:index + 2]
    for key in b:
        if key[0].startswith('upstream-'):
            continue
        change = (median(a[key], 'instructions') / median(b[key], 'instructions') - 1) * 100
        if change > 0.5:
            regressions.append((change, key))
lines += ['## Regressions', '']
if regressions:
    lines += ['Every RSX case with more than a 0.5% body-instruction increase is listed here; this threshold only keeps rounding-scale differences out of this summary. Full tables retain all cases.', '',
        '| Implementation | Size | Operation (count) | Body change |', '|---|---:|---|---:|']
    for change, key in sorted(regressions, reverse=True):
        lines.append(f'| {key[0]} | {key[1]:,} | {key[2]} ({key[3]:,}) | {change:+.1f}% |')
else:
    lines += ['No measured RSX case increased body instructions by more than 0.5%. This is limited to the workloads and sizes measured here.']
lines.append('')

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

if native_store:
    for name, path in (('store-trace-before.csv', args.store_before), ('store-trace-after.csv', args.store_after)):
        shutil.copy2(path, archive / name)
    shutil.copy2(ROOT.parent / 'ver1/crates/cdk-rsx-bench/src/bin/store_trace.rs', archive / 'store-trace-probe.rs')
    lines += ['', '## Native shared-Store structural diagnostic', '',
        'These raw-Store traces count logical backing requests and cumulative native System-allocator requests, not IC instructions, copy volume, live heap or the canister transient allocator. Each row is the entire named operation or batch, including access-scope teardown; setup and Store opening are excluded. Store location caches are warm and per-scope access caches start fresh. No backing growth occurs in these measured operations. The native CSVs do not carry the IC runner’s per-run provenance metadata.', '',
        f'Raw traces: [before]({link("store-trace-before.csv")}), [after]({link("store-trace-after.csv")}).', '',
        '| Case | Operations | Reads before → after | Read bytes before → after | Writes before → after | Write bytes before → after | Allocations before → after | Requested allocation bytes before → after |',
        '|---|---:|---:|---:|---:|---:|---:|---:|']
    for case, before in native_store[0].items():
        after = native_store[1][case]
        values = [f'{int(before[field]):,} → {int(after[field]):,}' for field in ('reads', 'read_bytes', 'writes', 'write_bytes', 'allocations', 'allocated_bytes')]
        lines.append(f'| {case} | {int(before["operations"]):,} | ' + ' | '.join(values) + ' |')
    lines += ['', 'Reallocation/deallocation counts and requested reallocation sizes remain in the raw CSVs. Allocation bytes are requested sizes, not measured physical copying. The post-change probe source is archived for inspection.', '']

lines += ['## Historical mo:fast reference — separate, unmatched cohort', '',
    'These ratios indicate the remaining gap, not a controlled language or collection ranking. mo:fast was not rerun: its archived canisters used PocketIC 10, while these RSX runs use PocketIC 16. Tables compare RSX loop instructions per operation with the archived counter interval, excluding the outer RSX access scope. Construction divides by inserted entries. No interpolation fills missing sizes or operations.', '',
    'Map and Set use the comparator-dispatch candidate capture (compiler source 92b1bde with a dirty checkout; banner 2.0.0-13-gfc7612098). Queue and HistoryRing use their round-two final captures (compiler banner 2.0.0-14-g92b1bdecb). Raw results, available selected sources and provenance are copied into this report’s immutable archive: '
    f'[Map/Set import]({link("mo-fast/import.json")}), [Set/Queue/Ring import]({link("mo-fast-collections/import.json")}).', '',
    'Archived Map/Set are method-local structures; Queue/Ring are transient actor fields configured before the measured call. Each historical bulk workload runs in one timed message. RSX retains root-attached collections across messages, inserting at most 1,024 entries per Map message and at most 512 for the other construction workloads. Archived Map/Set use synchronous counter 1 and include RTS-stat reads; Queue/Ring and RSX use counter 0. Queue/Ring force GC increments before timing and exclude end-message collection. Historical Queue/Ring elements are compact Nat; RSX uses u64.', '',
    'Set key/probe distributions differ: archived keys span the unsigned range and probes use the first shuffled keys; RSX Set uses shuffled dense keys and distributed probes. Its build creates the empty Set before timing; the historical Set creates it inside timing. RSX point loops allocate result vectors. Ring overwrite measures 100,000 operations in the archive versus 32 in RSX; archived Ring loops calculate a checksum, while RSX collects sequence IDs. Queue push-back is the closest sequence construction match. Unmatched peek/random-read, full-scan/page, and absent-key cases are omitted. No ratios compare Motoko allocation/heap deltas with RSX capacities or allocated block bytes.', '',
    '| Collection | Size | Operation | Placement | mo:fast archived/unit | RSX before loop/unit | RSX after loop/unit | After / archive |',
    '|---|---:|---|---|---:|---:|---:|---:|']
for reference in sorted(historical, key=lambda r: (r['kind'], r['size'], r['operation'])):
    index = 2 if reference['kind'] == 'rsx' else 0
    b, a = grouped[index:index + 2]
    operations = reference['size'] if reference['operation'] == 'build' else 32
    archived = reference['instructions'] / reference['operations']
    for placement in ('retained', 'stable'):
        key = (f'{reference["kind"]}-{placement}', reference['size'], reference['operation'], operations)
        if key not in b:
            continue
        before = median(b[key], 'loop_instructions')
        after = median(a[key], 'loop_instructions')
        name = 'Map' if reference['kind'] == 'rsx' else reference['kind']
        lines.append(f'| {name} | {reference["size"]:,} | {reference["operation"]} | {placement} | {archived:,.2f} | {before:,.2f} | {after:,.2f} | {after / archived:.2f}× |')
lines += ['', 'No directly matching mo:fast benchmark counterpart was found for AppendLog, NodeStore, RTree, Cell or Blob in the inspected package. The historical reference is a target for further matched measurements, not proof that a particular amount of the gap belongs to Store, the compiler, the allocator or a collection algorithm.', '']
with out.open('x') as target:
    target.write('\n'.join(lines) + '\n')
print(out)
