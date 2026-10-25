#!/usr/bin/env python3
"""Render the dated crate-extraction report from verified measured comparisons."""
from pathlib import Path
import argparse,json,statistics
out=Path(__file__).resolve().parent
repo=next(p for p in out.parents if (p/'ver1/Cargo.toml').exists())
p=argparse.ArgumentParser();p.add_argument('--check',action='store_true');args=p.parse_args()
record=json.loads((out/'comparison.json').read_text()); rows=record['rows']
assert record['status']=='complete' and record['summary']['max_percent']==0
link='research/artifacts/2026-10-16-collection-crate-split'
path=repo/'bench-2026-10-16-201108.md'
lines=[]
add=lines.append
add('# Collection crate extraction: measured performance preserved\n')
add('16 October 2026, 20:11 UTC. Baseline: committed `dac7bd2`; after: the frozen Store/Collections split.\n')
add('Moving built-in structures into `cdk-rsx-collections` produced **no instruction regression in the measured workloads**. Across 390 RSX comparison groups, 270 are exactly unchanged and 120 are slightly cheaper; the largest reduction is 0.248%. Deque, HistoryRing, AppendLog, RTree, Cell and Blob are exactly unchanged throughout the standard suite. This is preservation of performance, not a new algorithmic speedup.\n')
add('Store remains responsible for memory, allocation, ownership, typed objects and scoped access. Collections use its public static interfaces; ordinary services retain the same root/module access pattern. No runtime plugin loader or virtual collection dispatcher was introduced.\n')
add('## What was executed\n')
add('| Cohort | Fresh measured calls | Comparison |')
add('|---|---:|---|')
add('| Eight collection families, both placements, 100/10,000/100,000 | 846 | Previously executed committed baseline |')
add('| Populated Map100k: lookups, inserts, seeking and predicate find | 552 | Previously executed baseline; includes mo:fast/upstream controls |')
add('| Mixed-record fixed-field batches | 36 | Previously executed baseline, plus six fresh lifecycle checks |')
add('| Discovered allocation/reuse gates | 84 | Fresh before and after, both placements |\n')
add('These total **1,518 fresh measured calls**, not 1,518 new-RSX-only calls: Map includes unchanged comparator binaries, and gates include 42 fresh baseline calls. There are three identical instruction-counter trials per case. The main comparison contains 478 groups, including 88 comparator groups; gates add 14 matched before/after groups.\n')
add('All **22 candidate Wasms** were rebuilt and differ from their baseline binaries: 18 standard, two mixed-field and two gate fixtures. Every candidate artifact was executed. Baseline results for the first three rows are reused historical observations, justified by exact frozen-source/artifact identity, not claimed as fresh baseline runs. The fresh gate baseline reproduces all 42 historical accepted samples.\n')
add('Measurements use PocketIC 16 and the pinned Rust nightly, edition 2024, wasm64, SIMD128, thin LTO and one codegen unit. `performance_counter(0)` body intervals include root/service scoped access and finalization. They exclude Candid decoding/replies and are not billed whole-message instructions, cycles or wall-clock latency. Construction totals sum their bounded build messages. Cell/Blob sizes below mean bytes; the other collections use entries.\n')
add('## All collection families\n')
add('| Family | Cases across sizes/placements | Body instruction change range | Exactly unchanged cases |')
add('|---|---:|---:|---:|')
for kind,label in [('set','Set'),('deque','Deque'),('history-ring','HistoryRing'),('append-log','AppendLog'),('node-store','NodeStore'),('rtree','RTree'),('cell','Cell'),('blob','Blob')]:
    group=[v for v in rows if v['cohort']=='collections' and v['implementation'].startswith(kind+'-')]
    low,high=min(v['percent'] for v in group),max(v['percent'] for v in group)
    change='0%' if low==high==0 else f'{low:+.3f}% to {high:.3f}%'
    add(f'| {label} | {len(group)} | {change} | {sum(v["delta"]==0 for v in group)} |')
add('\nThe only standard-suite differences are small decreases in Set and NodeStore. No case or increase has been omitted from the [complete 478-row CSV]('+link+'/all-cases.csv) or [comparison JSON]('+link+'/comparison.json).\n')
add('| Construct 100,000 entries/bytes | Retained before → after | Stable before → after |')
add('|---|---:|---:|')
for kind,label in [('set','Set'),('deque','Deque'),('history-ring','HistoryRing'),('append-log','AppendLog'),('node-store','NodeStore'),('rtree','RTree'),('cell','Cell, bytes'),('blob','Blob, bytes')]:
    cells=[]
    for placement in ['retained','stable']:
        v=next(v for v in rows if v['cohort']=='collections' and v['implementation']==f'{kind}-{placement}' and v['size']==100000 and v['case']=='build')
        cells.append(f'{v["before"]:,} → {v["after"]:,}')
    add(f'| {label} | {cells[0]} | {cells[1]} |')
add('\n## Map with 100,000 existing records\n')
add('| Operation, one timed call | Retained before → after | Stable before → after |')
add('|---|---:|---:|')
for case,label in [('lookup-hit-rank-49999','Single exact hit, middle'),('lookup-miss-rank-49999','Single miss, middle'),('insert-new-rank-49999','Single new insert, middle'),('seek-entries-128-three-quarter','Seek at 75%, consume 128 entries'),('predicate-find-miss','Full predicate scan, no match')]:
    cells=[]
    for placement in ['retained','stable']:
        v=next(v for v in rows if v['cohort']=='map100k' and v['implementation']==f'rsx-{placement}' and v['case']==case)
        cells.append(f'{v["before"]:,} → {v["after"]:,}')
    add(f'| {label} | {cells[0]} | {cells[1]} |')
add('\nAll sampled exact hits and misses are unchanged. The eight insertion positions per placement save 206–332 instructions each; seek/key/predicate cases save 23 instructions per call. Those differences are tiny. Each insert starts at 100,000 records and ends at 100,001; construction is outside timing.\n')
add('Full predicate scan means testing every entry in ascending order because the condition never matches, not looking up one key through the tree. Search intervals consume returned results inside timing. mo:fast and upstream control counters are unchanged. The prior mo:fast performance gaps therefore remain; this extraction does not resolve them or establish that all structures are faster than mo:fast. Upstream point-operation controls remain wasm32, while RSX and mo:fast are wasm64.\n')
add('## Mixed fields and allocation boundaries\n')
add('| Work beside an 8 KiB dynamic payload, 2,048 operations in one scope | Retained before → after | Stable before → after |')
add('|---|---:|---:|')
for case,label in [('ScalarRead','Scalar reads'),('ScalarWrite','Scalar writes'),('DuplicateHandleWrite','Duplicate child-handle writes')]:
    cells=[]
    for placement in ['retained','stable']:
        v=next(v for v in rows if v['cohort']=='mixed' and v['implementation']==placement and v['case']==case and v['operations']==2048)
        cells.append(f'{v["before"]:,} → {v["after"]:,}')
    add(f'| {label} | {cells[0]} | {cells[1]} |')
add('\nAll mixed-field body/inner counters, memory snapshots and six lifecycle checks match exactly. The other batch size is 100. This fixture does not measure an isolated single setter.\n')
add('| Sequence gate | Retained before → after | Stable before → after | Net allocated bytes |')
add('|---|---:|---:|---:|')
for label,ret,stable,delta in [('Reuse a drained queue',357941,519278,'0'),('First pop',270815,352780,'0'),('First push',350856,512738,'0'),('Push 400 → 401, new slab',369770,531754,'+4,096'),('Rotate 32 entries',652494,801684,'0')]:
    add(f'| {label} | {ret:,} → {ret:,} | {stable:,} → {stable:,} | {delta} |')
add('\nThe unchanged discovery runner finds the union of allocation boundaries before measuring both versions at the same logical positions. The fresh-slab gate has actual 4,096-byte backing growth in every variant. The two Map gates save 314/461 instructions, with the same +0/+1,280 live-byte changes. See [all gate counters and validation]('+link+'/mutation-gates/comparison.md). Net live bytes are not allocation traffic; zero net growth does not prove no allocation occurred. No selected gate grows committed IC memory capacity.\n')
add('## Memory and qualification limits\n')
add('Every recorded memory snapshot in all **394 main comparison groups with memory evidence** is identical, including empty collection state, Store counters, private-slot/reservation counters and IC capacities. The 84 main search groups have no per-call memory snapshots; their result content and examined/returned counts are verified. All gate memory counters are identical too. Pool reservation counters overlap physical allocated bytes and must not be added to them.\n')
add('The extraction also replaces a collection-dependent upgrade alias index with private Store metadata. Ordinary collection parity does **not** establish upgrade peak-memory or upgrade-performance parity. Source/allocation review estimates roughly 512 bytes of temporary index backing per distinct converted identity (leaf/branch blocks); this is not a measured upgrade memory bound. Existing finite IC upgrade limits still apply.\n')
add('[Final correctness qualification]('+link+'/qualification/qualification.md) passed 856 overlapping native test executions, 81 invalid/five valid static contracts, three invalid/one valid Wasm contracts, and **13 additional freshly built application/IC Wasms** through PocketIC. It covers composed upgrades, three-round IC time slicing, async callback recovery, alias preservation and mixed-memory trap rollback. The custom third-party Stack has native/build-time qualification, not its own IC performance cohort.\n')
add('The prior small-queue reuse cost and mo:fast gaps remain. These experiments establish preservation for the measured static crate boundary, not a speed guarantee for every future collection, compiler option, value shape or upgrade graph.\n')
add('## Evidence and reproduction\n')
add('- [Evidence and run guide]('+link+'/README.md), [post-run verification]('+link+'/verification.json), [numeric comparison]('+link+'/comparison.json).')
add('- [Committed baseline proof]('+link+'/baseline/provenance.json): all 359 prior accepted source/config inputs exactly match `dac7bd2`.')
add('- [Final source manifest]('+link+'/source.json): 379 frozen source/config inputs; [compiler audit]('+link+'/compiler-input-audit.json) covers 118 actual standard-benchmark dependencies.')
add('- [Timed-harness parity]('+link+'/harness-parity.json): 96 benchmark inputs preserve operation bodies, protocols, runners and build settings; only collection crate paths/import order/local dependency wiring change.')
add('- [Fresh artifact comparison]('+link+'/artifact-build-comparison.json), [mixed artifacts]('+link+'/mixed-artifact-comparison.json), [gate provenance]('+link+'/mutation-gates/outcome.json).\n')
add('Source guards passed before and after builds/execution. Exact Wasms, metadata, source snapshots, runners and server hashes are recorded; large binaries/archives remain local ignored evidence. The pre-cleanup source freeze is retained separately: its only change moved a fixture-only unused import, and no benchmark ran on that superseded tree.\n')
text='\n'.join(lines)+'\n'
if args.check:assert path.read_text()==text;print('PASS: dated report matches verified data')
else:assert not path.exists();path.write_text(text);print(path)
