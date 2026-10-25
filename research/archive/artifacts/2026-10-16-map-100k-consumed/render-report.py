#!/usr/bin/env python3
"""Render the verified focused cohort; no extrapolation from prior runs."""
import datetime
import hashlib
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
raw = HERE / 'results.json'
d = json.loads(raw.read_text())
assert d['status'] == 'complete'
assert len(d['samples']) == 552 and len(d['summary']) == 184
assert len(d['populations']) == 15
assert all(s['verified'] and s['population_before'] == 100000 for s in d['samples'])
assert all(s['memory_after']['state']['entries'] == 100001 for s in d['samples'] if s['operation'] == 'insert-new')
assert all(r['trials'] == 3 for r in d['summary'])
impls = ['rsx-retained', 'rsx-stable', 'mo-fast', 'upstream-raw', 'upstream-managed']
names = dict(zip(impls, ['RSX retained', 'RSX stable', 'mo:fast', 'Upstream raw stable', 'Upstream managed stable']))
points = {(r['implementation'], r['operation']): r for r in d['point_distributions']}
rows = {(r['implementation'], r['case']): r for r in d['summary']}
fmt = lambda n: f'{n:,.0f}' if n == int(n) else f'{n:,.1f}'
def median(impl, case):
    return rows[impl, case]['instructions']['median']
def point(impl, op):
    return points[impl, op]['instructions']['median_across_probe_medians']
def distribution(impl, op):
    p = points[impl, op]['instructions']
    return f"{fmt(p['median_across_probe_medians'])} ({fmt(p['minimum_probe_median'])}–{fmt(p['maximum_probe_median'])})"
lines = []
def add(s=''):
    lines.append(s)
def table(headers, body):
    add('| ' + ' | '.join(headers) + ' |')
    add('| ' + ' | '.join('---' for _ in headers) + ' |')
    for row in body:
        add('| ' + ' | '.join(str(v) for v in row) + ' |')
    add()
finished = datetime.datetime.fromtimestamp(d['finished_unix_ms'] / 1000, datetime.timezone.utc)
filename = 'bench-' + finished.strftime('%Y-%m-%d-%H%M%S') + '.md'
artifact = HERE.relative_to(REPO).as_posix()
add('# Map operations with 100,000 existing records')
add()
add(f"Measured {finished.strftime('%d %B %Y, %H:%M:%S UTC')} on PocketIC 16.0.0. **552 verified calls, 15 fresh installations, three trials per case.** Every measured call restores the same populated snapshot. Each insertion starts at **100,000** and ends at **100,001** records.")
add()
add('## Single lookup and single insertion')
add()
add('Method-body IC instruction counts, lower is better. Each cell is the **median across probe positions (minimum–maximum across positions)**. Hits and inserts use eight positions; misses use four. These are independent single-operation messages, not batch averages. Each position has three repeated trials; all repeated body and inner counters were identical.')
add()
table(['Implementation', 'One exact hit', 'One exact miss', 'One new-key insert'], [[names[i]] + [distribution(i, op) for op in ['lookup-hit', 'lookup-miss', 'insert-new']] for i in impls])
add(f"At these sampled positions, retained RSX uses **{point('mo-fast', 'lookup-hit') / point('rsx-retained', 'lookup-hit'):.2f}× fewer instructions for a hit** and **{point('mo-fast', 'insert-new') / point('rsx-retained', 'insert-new'):.2f}× fewer for an insert** than mo:fast. Stable RSX factors are {point('mo-fast', 'lookup-hit') / point('rsx-stable', 'lookup-hit'):.2f}× and {point('mo-fast', 'insert-new') / point('rsx-stable', 'insert-new'):.2f}×. Upstream raw stable remains cheaper: stable RSX costs {point('rsx-stable', 'lookup-hit') / point('upstream-raw', 'lookup-hit'):.2f}× for a hit and {point('rsx-stable', 'insert-new') / point('upstream-raw', 'insert-new'):.2f}× for an insert. These ratios describe this fixture and source-level interval, not every key distribution or complete message billing.")
add()
add('All sampled inserts show zero **net** RSX allocated-block/byte growth and zero Wasm/stable capacity growth. These counters do not count allocation calls or independently prove whether internal splitting occurred. Split-triggering/growth worst cases are not qualified by this cohort.')
add()
add('## Seek, then consume a full page')
add()
add('Total method-body instructions include the initial inclusive seek, every advance, result allocation and an ordered checksum of the actual returned payload. Entries consume key and value; Keys consume only key. The first advance is inside timing in both runtimes, including Motoko’s lazy descent. Limits are counts of returned rows, not numbers of independent lookups.')
add()
body=[]
for mode in ['entries', 'keys']:
    for limit in [32, 128]:
        for bound in ['quarter', 'three-quarter', 'interior-gap', 'between-halves']:
            case=f'seek-{mode}-{limit}-{bound}'
            assert all(rows[i, case]['returned_rows'] == limit for i in impls[:3])
            body.append([f'{mode}, {limit}', bound] + [fmt(median(i, case)) for i in impls[:3]])
table(['Returned items', 'Lower bound', 'RSX retained', 'RSX stable', 'mo:fast'], body)
add('Quarter and three-quarter bounds start at sorted ranks 25,000 and 75,000. Interior-gap starts just above the quarter key; between-halves starts in the gap before the unsigned high half. All rows above return the complete requested page. The raw report also records the inner interval and instructions per actual returned row.')
add()
add('### Partial and empty pages')
add()
add('These totals include the terminal attempt that discovers the end. They are not included in the full-page rows or divided by the requested limit.')
add()
body=[]
for mode in ['entries', 'keys']:
    for limit in [32, 128]:
        for bound in ['near-end', 'past-end']:
            case=f'seek-{mode}-{limit}-{bound}'
            count=rows['rsx-retained',case]['returned_rows']
            body.append([f'{mode}, limit {limit}', count] + [fmt(median(i,case)) for i in impls[:3]])
table(['Requested traversal', 'Actually returned', 'RSX retained', 'RSX stable', 'mo:fast'],body)
add('## Predicate find from the beginning')
add()
add('This is ascending predicate traversal using `key == target`, not indexed exact lookup. The checksum consumes only the matching result. A miss compares all visited keys and returns no pair; it is not a full-value checksum scan. Motoko uses native recursive `Map.find`; RSX uses its scoped entry cursor, including value decoding and revision checks.')
add()
table(['Match position', 'Examined entries', 'RSX retained', 'RSX stable', 'mo:fast'], [[position, fmt(rows['rsx-retained', f'predicate-find-{position}']['examined_rows'])] + [fmt(median(i, f'predicate-find-{position}')) for i in impls[:3]] for position in ['first', 'middle', 'last', 'miss']])
add(f"The absent predicate costs **{median('rsx-retained','predicate-find-miss') / median('mo-fast','predicate-find-miss'):.2f}×** mo:fast in retained RSX and **{median('rsx-stable','predicate-find-miss') / median('mo-fast','predicate-find-miss'):.2f}×** in stable RSX. This is the clearest remaining traversal gap; good point lookup results do not imply equally good full scans.")
add()
add('## Memory at 100,000 records')
add()
add('Bytes of committed Wasm/stable capacity reported by the management canister, including runtime reservations. Growth is relative to the initialized empty canister. These are not live heap bytes, resident pages or peak transient allocations.')
add()
body=[]
for i in impls:
    p=next(p for p in d['populations'] if p['implementation']==i and p['trial']==1)
    m,e=p['memory'],p['empty_memory']
    body.append([names[i], fmt(m['wasm_capacity_bytes']), fmt(m['stable_capacity_bytes']), fmt(m['wasm_capacity_bytes']-e['wasm_capacity_bytes']), fmt(m['stable_capacity_bytes']-e['stable_capacity_bytes'])])
table(['Implementation', 'Wasm capacity', 'Stable capacity', 'Wasm growth', 'Stable growth'],body)
body=[]
for i in impls[:2]:
    p=next(p for p in d['populations'] if p['implementation']==i and p['trial']==1)
    c=dict(p['memory']['state']['counters'])
    body.append([names[i]]+[fmt(c[k]) for k in ['allocated_block_bytes','allocated_blocks','group_reserved_bytes','live_resources']])
table(['RSX placement', 'Allocated block bytes', 'Allocated blocks', 'Group reservation bytes', 'Live resources'],body)
add('Logical scalar payload is 1,600,000 bytes. RSX block totals include rounded allocations and metadata; group reservations overlap those allocations and must not be added. Retained RSX includes its 16-MiB Wasm prefix. Upstream managed stable reserves buckets, so total stable capacity exceeds its map region. Motoko live heap and upstream live B-tree allocation are unavailable here, not zero. No sampled insertion increased Wasm/stable capacity in any implementation.')
add()
add('## Method, qualification and limits')
add()
add('- Dataset: deterministic Fisher–Yates shuffled full-width keys, doubled within each unsigned half to leave interior gaps; values are `ordinal(key)`. Trace SHA-256: `' + d['workload']['trace_sha256'] + '`. This differs from the previous dense-key trace and is not a before/after optimization comparison.')
add('- All 100,000 baseline pairs are verified once per installation. Every returned search result, examined count and checksum is independently checked. Each insertion verifies its new value, final length and eight unchanged baseline keys; it does not rescan all 100,001 pairs afterward.')
add('- Body and inner intervals use `performance_counter(0)`. RSX body includes root scope acquisition/finalization. Both include actual payload consumption and result allocation for search. Request decoding, runtime work before the first counter, reply encoding and later runtime work remain excluded. These are metered instruction intervals, not complete billed cost, cycles, latency or physical page-fault measurements.')
add('- Queries are measured through update endpoints. Snapshot restoration prevents one probe changing the next probe’s state; it does not prove cold physical memory or cold runtime metadata.')
add('- RSX and Motoko artifacts use wasm64; archived upstream controls use wasm32 and their qualified original binaries. This compares actual stacks, not the same tree algorithm or equal SDK guarantees. Upstream search rows are absent because its archived comparator endpoint only covers point operations; the library itself supports ranges.')
add('- The initial cohort let Motoko Entries return tuple references without forcing payload reads before the timer stopped. It is retained as [diagnostic evidence](research/artifacts/2026-10-16-map-100k/README.md), with [the source-level explanation](research/2026-10-16-map-iteration-consumption.md). All tables here use only the corrected consumed-output cohort.')
add('- Additive scoped API checks passed: 25 native binding/Map tests, 71 invalid-contract compile fixtures and four positive controls; three benchmark-native tests independently verify search and checksum semantics. The new benchmark Wasms ran in PocketIC. The previous full application/upgrade qualification is separate; it was not rerun for this additive cursor facade.')
add()
add('## What to improve next')
add()
add('Prioritize traversal through shared Store access: amortize admission/revision work over a bounded read session and read value ranges in useful batches, while retaining the current cursor’s safety when services can mutate between steps. These are proposals, not implemented wins. Keep exact lookup, single insertion and memory overhead as regression gates. Add deliberate split/growth insertion cases before claiming worst-case insertion performance. See [the source trace and next-step options](research/2026-10-16-map-scan-next-steps.md).')
add()
add('## Reproduction and evidence')
add()
add('Run `bash bench/run-map-search.sh` from the repository root. It builds the current artifacts and checks source fingerprints around the build and execution; inspect the script’s output directory before rerunning so historical evidence is preserved.')
add()
add(f"[Raw results]({artifact}/results.json), [frozen inputs and execution notes]({artifact}/README.md), [independent review]({artifact}/review.md), and [table renderer]({artifact}/render-report.py). Raw result SHA-256: `{hashlib.sha256(raw.read_bytes()).hexdigest()}`. The exact executed runner, PocketIC hash, installed module hashes and source archive are recorded with the raw results.")
add()
path=REPO/filename
path.write_text('\n'.join(lines))
print(path)
