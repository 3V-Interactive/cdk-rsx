#!/usr/bin/env python3
"""Render saved round-four comparisons; never builds or executes a canister."""
import json
import shutil
from fractions import Fraction
from pathlib import Path

ROOT = next(p for p in Path(__file__).resolve().parents if (p / 'ver1').is_dir() and (p / 'research').is_dir())
LOCAL = ROOT / 'playground/minima-r4-20261022/results/main'
STUDY = ROOT / 'research/experiments/2026-10-22-minima-round-four'
BENCH = ROOT / 'research/benchmarks/minima'
d = json.loads((LOCAL / 'comparison/comparison.json').read_bytes())
b = json.loads((LOCAL / 'batches-comparison/comparison.json').read_bytes())
assert d['status'] == b['status'] == 'PASS'
assert d['candidateSource'].startswith('53f7b15f')
shutil.copyfile(LOCAL / 'comparison/comparison.json', BENCH / 'optimization-2026-10-22-round4.json')
shutil.copyfile(LOCAL / 'batches-comparison/comparison.json', STUDY / 'batch-queries.json')
for source, dest in [('comparison/functions.csv', 'functions.csv'), ('comparison/coverage.md', 'coverage.md'), ('batches-comparison/functions.csv', 'batch-queries.csv')]:
    shutil.copyfile(LOCAL / source, STUDY / dest)
rows = {r['label']: r for lane in d['lanes'] for r in lane['rows']}
fmt = lambda value: f'{float(Fraction(value)):,.3f}'.rstrip('0').rstrip('.')
pct = lambda value: f'{float(value):+.3f}%'
summary = d['summary']
lines = ['# Minima optimization, round four — 22 October 2026', '',
'Selected source **`53f7b15f`** is compared with the previous qualified compiled source **`17c8cec7`** (starting Main `ea1bf9f5` has identical measured inputs). Controls are reused by exact artifact, source and workload identity. These are mean complete replicated endpoint instructions: page charges, request/reply, preparation, sorting, verification and cleanup are included. There is no no-op subtraction.', '',
'[Exact existing-function data](optimization-2026-10-22-round4.json), [every existing case](../../experiments/2026-10-22-minima-round-four/functions.csv), [new query cases](../../experiments/2026-10-22-minima-round-four/batch-queries.csv), [selection/rejections](../../experiments/2026-10-22-minima-round-four/README.md), and [evidence](../../experiments/2026-10-22-minima-round-four/evidence/README.md).', '',
f"The existing matrix has **{summary['rows']} cases across all 26 families**: {summary['instructions']['lower']} lower, {summary['instructions']['equal']} equal and {summary['instructions']['higher']} higher endpoint means. This includes 43 controls. A separate 48-case query lane adds 100,000-key frozen-map/set workloads at batch sizes 32 and 256: {b['summary']['instructions']['lower']} lower and {b['summary']['instructions']['higher']} higher. Each case uses 32 fresh calls after an unmeasured warmup. Persistent fixture population happens in earlier calls; temporary-builder input generation, population, verification and destruction remain measured. The 426 cases contain 13,632 measured executions and 13,600 saved business replies, excluding no-op replies.", '',
'## Representative existing operations', '',
'Frozen builders include construction, verification of every original key/value and destruction. Six hash map/set builder cases use the new reusable bulk API for equivalent work; their gains are not isolated construction-algorithm speedups.', '',
'| Complete operation | Before instructions | Selected instructions | Change | Heap-page fee delta |',
'| --- | ---: | ---: | ---: | ---: |']
for label in ['frozen-map-build-verify-drop-8192', 'frozen-set-build-verify-drop-8192', 'hll-p12-estimate', 'hll-p14-estimate', 'hll-p16-estimate', 'count-min-merge', 'countmin-build-sparsemerge-verify-drop-512', 'memento-range-32', 'aeris-range-32', 'qsketch-duplicate-32']:
    # Match exact recorded labels rather than silently omitting an operation.
    assert label in rows, label
    r = rows[label]; m = r['metrics']['instructions']; h = r['metrics']['heapPageFees']
    lines.append(f"| {label} | {fmt(m['before']['mean'])} | {fmt(m['after']['mean'])} | {pct(m['percent'])} | {fmt(h['deltaMean'])} |")
lines += ['', '## New grouped query measurements', '',
'Both artifacts receive identical keys, order, missing-key patterns and expected values. The old artifact uses its scalar fallback when the grouping flag is set. The selected artifact calls `get_many`/`contains_many`; the sorted-map API already existed. Sorting, allocation, hashing and result-order restoration are charged inside the endpoint. Scalar alternatives remain measured.', '',
'| Complete query | Old scalar fallback | Selected grouped API | Change |',
'| --- | ---: | ---: | ---: |']
for kind, pattern, count in [(3, 0, 256), (3, 2, 256), (10, 0, 256), (4, 0, 256), (4, 1, 256), (4, 2, 32), (4, 3, 32)]:
    matches = [r for r in b['rows'] if r['grouped'] and (r['kind'], r['pattern'], r['count']) == (kind, pattern, count)]
    assert len(matches) == 1
    r = matches[0]; m = r['metrics']['instructions']
    lines.append(f"| {r['label']} | {fmt(m['before'])} | {fmt(m['after'])} | {pct(m['percent'])} |")
lines += ['', 'Grouping is optional. The two 32-key distant/missing sorted batches regress by roughly 1.5%: their limited source-node reuse does not repay preparation/sorting. Scalar query/control endpoints also have small positive instruction deltas from the changed compiled dispatch, recorded in full rather than rounded away. These do not establish a regression in unmodified Nyxus/Hylix implementations.', '',
'## Every family', '',
'Ranges below cover the existing matrix only; the separate query CSV adds 16 cases each for FrozenHashMap, FrozenHashSet and FrozenSortedMap. Lower percentages mean fewer complete instructions. Unchanged algorithms receive only shared-path/compiler effects.', '',
'| Family | Cases | Lower/equal/higher | Endpoint change, best to least |',
'| --- | ---: | --- | ---: |']
for family in d['familyCoverage']:
    c = family['instructions']
    lines.append(f"| {family['family']} | {family['rows']} | {c['lower']}/{c['equal']}/{c['higher']} | {pct(family['instructionPercentMin'])} to {pct(family['instructionPercentMax'])} |")
lines += ['', '## What changed and what did not', '',
'The engine dispatches a whole single-block byte range after one admitted-directory lookup; checked cross-block handling remains separate. CountMin reads directly into initialized little-endian typed scratch and joins exactly adjacent commit spans after global overflow preflight. HLL uses a wider safe histogram with per-page invalid-rank detection. Memento/Aeris decode their selected packed spans directly; QSketch hoists an unchanged-register guard. Frozen hash batches group primary buckets, compact misses, group backups and restore original output positions.', '',
'The candidate SetSketch cutoff cache and OmniSketch intersection rewrite were rejected after actual IC measurements: they increased their target calls. Selected Main restores their original kernels. Their code, measurements and reasons remain in the experiment evidence.', '',
'Every recorded heap-page access/write charge is unchanged in both matrices. Gains therefore reduce the non-heap-page instruction remainder, which still includes stable/helper/API charges; this is not isolated CPU or per-patch attribution. The source changes target computation, copies and repeated provider work rather than startup pages. Bounded repeated-32 profiles show frozen hash map/set reads falling from 32 to one, and sorted reads from 96 to three, with unchanged 800,000 heap-page instructions. Profile/provider counts are diagnostic and do not imply that every stable API call pays a native admission fee.', '',
'## Qualification and limits', '',
'All five canonical wasm64 artifacts and five actual-canister suites passed at selected Main. The core, sketch and paper suites retain their scoped install, KEEP, contract rejection, rollback, restoration and temporary-owner checks; the operation and query-only lanes add no independent upgrade claim. Native checks passed 360 tests with one pre-existing ignore. Independent reviewers replayed business outputs, source/measurement pins, raw core/sketch/query ledgers, paper diagnostics and bounded profiles. Exact bounds, ownership, live generations and overflow preflight remain enforced.', '',
'Nyxus/Hylix RRT dependency inputs are unchanged by exact source-closure proof. Their existing qualification is reused; this round claims no fresh Heavy16 throughput or latency measurement. Concurrent host timings are diagnostic. The matrix does not time every API/type/population or prove a universal gain; full per-function deltas and the rejected combined candidate are retained.', '']
(BENCH / 'optimization-2026-10-22-round4.md').write_text('\n'.join(lines))
print(json.dumps({'report': str(BENCH / 'optimization-2026-10-22-round4.md'), 'existing': summary['instructions'], 'newQueries': b['summary']['instructions']}))
