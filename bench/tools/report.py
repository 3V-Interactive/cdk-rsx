#!/usr/bin/env python3
"""Render only complete measured runs; preserve incompatible memory metric categories."""
from pathlib import Path
import argparse,csv,json,statistics,collections,shutil,hashlib,os,re
from datetime import datetime,timezone
from json_io import load_json
root=Path(__file__).resolve().parents[1]
repo=root.parent
parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument('input',nargs='?',type=Path,default=repo/'research/archive/benchmarks/results/rust.json')
parser.add_argument('--output-dir',type=Path,help='new directory for the copied historical run and summaries')
parser.add_argument('--report',type=Path,help='new historical report path')
args=parser.parse_args()
source=args.input.resolve()
data=load_json(source)
raw_name="rust.json.gz" if source.suffix==".gz" else "rust.json"
assert data['status']=='complete', 'refusing partial run'
stamp=datetime.fromtimestamp(data["finished_unix_ms"]/1000,timezone.utc).strftime("%Y-%m-%d-%H%M%S")
dated=(args.output_dir or repo/'research/archive/benchmarks/results'/stamp).resolve()
report=(args.report or repo/'research/archive/benchmarks/reports'/f'bench-{stamp}.md').resolve()
assert not dated.exists(), f'refusing to overwrite evidence: {dated}'
assert not report.exists(), f'refusing to overwrite report: {report}'
archive=root/'reference/mo-fast'
archive_import=json.loads((archive/'import.json').read_text())
for path,digest in archive_import['verified_files'].items():
    assert hashlib.sha256((archive/path).read_bytes()).hexdigest()==digest, f'changed archive: {path}'
refs=json.loads((archive/'selected.json').read_text())
all_refs=json.loads((archive/'results.json').read_text())
assert refs==[r for r in all_refs if r['family']=='mutable-map' and r['variant']=='direct' and r['size'] in [1000,10000,100000]]
archive_sha=hashlib.sha256((archive/'selected.json').read_bytes()).hexdigest()
groups=collections.defaultdict(list)
for row in data['samples']:
    groups[row['implementation'],row['size'],row['operation'],row['operations']].append(row)
summary=[]
for (name,size,op,operations),rows in sorted(groups.items()):
    assert len(rows)==data['trials']
    med=lambda key:statistics.median(row[key] for row in rows)
    summary.append(dict(implementation=name,size=size,operation=op,operations=operations,trials=len(rows),body_instructions=med('instructions'),loop_instructions=med('loop_instructions'),body_instructions_per_operation=med('instructions')/operations,loop_instructions_per_operation=med('loop_instructions')/operations,instructions_min=min(r['instructions'] for r in rows),instructions_max=max(r['instructions'] for r in rows)))
dated.mkdir(parents=True)
with (dated/'summary.csv').open('x') as f:
    writer=csv.DictWriter(f,fieldnames=summary[0].keys());writer.writeheader();writer.writerows(summary)
lookup={(r['implementation'],r['size'],r['operation'],r['operations']):r for r in summary}
mo={(r['size'],r['operation']):r for r in refs}
names=['rsx-retained','rsx-stable','upstream-raw','upstream-managed']
fmt=lambda v:f'{v:,.1f}' if isinstance(v,float) and v!=int(v) else f'{int(v):,}'
lines=[f'# Historical IC map comparison — {stamp} UTC','','These measurements retain their recorded source and workload; they do not qualify the current SDK.','',f'{data["trials"]} fresh-canister trials per Rust implementation and size; medians below. Raw observations: [rust.json](rust.json); all summaries: [summary.csv](summary.csv).','',
'Rust workloads run on PocketIC 16 with the same pinned Rust compiler and release/SIMD settings. cdk-rsx uses wasm64; upstream ic-cdk 0.20.3 + ic-stable-structures 0.7.2 uses its actual wasm32 IC stable backend. The archived mo:fast cohort uses PocketIC 10 and method-local maps. These are measured storage stacks with different guarantees, not an isolated language or B-tree algorithm ranking.','',
'## Construction: instructions per inserted entry','',
'Build means inserting the complete shuffled population into an initialized empty persistent map. Rust totals sum update bodies across 1,024-key messages; RSX startup-bound services share one write scope per message (up to 1,024 keys); 64-key chunks only group loop measurements. Earlier reports used separate 64-key scopes, so changes do not isolate binding overhead. Map initialization/install, input generation/request decode and replies are outside this total. Motoko’s archived build includes creating its empty local map and inserts in one timed closure.','',
'| Entries | RSX retained body / loop | RSX stable body / loop | Upstream raw body / loop | Upstream managed body / loop | mo:fast archived loop |','| ---: | ---: | ---: | ---: | ---: | ---: |']
for size in data['sizes']:
    cells=[]
    for name in names:
        r=lookup[name,size,'build',size]
        cells.append(f'{fmt(r["body_instructions_per_operation"])} / {fmt(r["loop_instructions_per_operation"])}')
    ref=mo.get((size,'build'))
    lines.append('| '+ ' | '.join([fmt(size),*cells,fmt(ref['instructions']/size) if ref else '—'])+' |')
lines += ['', '## Point operations: instructions per operation','',
'Each batch uses 32 probes against a restored copy of the same populated map. Body includes Store reopening, root-access checks and write-scope finalization; services themselves bind at startup. Loop isolates the map calls plus the probe loop, but still includes allocation and reference-accounting work inside those calls. Lookups are update entrypoints for all Rust stacks, matching the archive’s execution mode. A separate single-lookup sample is included in CSV to show amortization.','',
'| Entries | Operation | RSX retained body / loop | RSX stable body / loop | Upstream raw body / loop | Upstream managed body / loop | mo:fast archived loop |','| ---: | --- | ---: | ---: | ---: | ---: | ---: |']
for size in data['sizes']:
    for op in ['lookup-hit','lookup-miss','insert-new','replace','delete-present']:
        cells=[]
        for name in names:
            r=lookup[name,size,op,32]
            cells.append(f'{fmt(r["body_instructions_per_operation"])} / {fmt(r["loop_instructions_per_operation"])}')
        ref=mo.get((size,op))
        lines.append('| '+' | '.join([fmt(size),op,*cells,fmt(ref['instructions']/ref['operations_per_sample']) if ref else '—'])+' |')
lines += ['', '## Single present lookup: instructions for one call', '',
'One probe per canister call makes the fixed scoped-access cost visible. These are body / loop deltas; decode and reply remain excluded.', '',
'| Entries | RSX retained | RSX stable | Upstream raw | Upstream managed |', '| ---: | ---: | ---: | ---: | ---: |']
for size in data['sizes']:
    cells=[]
    for name in names:
        r=lookup[name,size,'lookup-hit',1]
        cells.append(f'{fmt(r["body_instructions"])} / {fmt(r["loop_instructions"])}')
    lines.append('| '+' | '.join([fmt(size),*cells])+' |')
lines += ['', '## Committed memory after construction' ,'',
'Bytes below are management-canister Wasm/stable capacities, not live heap allocation. Δ subtracts the initialized-empty canister. The RSX Wasm prefix reserves stack/statics and runtime allocation capacity below retained data, as specified by the recorded artifact profile; upstream MemoryManager reserves default 8-MiB buckets. Absolute capacity and baseline are both relevant. The logical payload is 16 bytes per entry, excluding every tree/allocator/header overhead.','',
'| Entries | Implementation | Empty Wasm + stable | Loaded Wasm + stable | Δ total | Δ bytes/entry | RSX allocated block bytes |','| ---: | --- | ---: | ---: | ---: | ---: | ---: |']
memrows=[]
for size in data['sizes']:
    for name in names:
        rows=groups[name,size,'build',size]
        median=lambda source,key:statistics.median(r[source][key] for r in rows)
        ew=median('empty_memory','wasm_capacity_bytes');es=median('empty_memory','stable_capacity_bytes')
        w=median('memory','wasm_capacity_bytes');s=median('memory','stable_capacity_bytes');delta=statistics.median(r["memory"]["total_capacity_bytes"]-r["empty_memory"]["total_capacity_bytes"] for r in rows)
        blockvalues=[dict(r['memory']['state']['counters']).get('allocated_block_bytes') for r in rows]
        blocks=statistics.median(blockvalues) if all(x is not None for x in blockvalues) else None
        memrows.append(dict(implementation=name,size=size,logical_payload_bytes=16*size,empty_wasm_bytes=ew,empty_stable_bytes=es,wasm_capacity_bytes=w,stable_capacity_bytes=s,delta_capacity_bytes=delta,delta_bytes_per_entry=delta/size,allocated_block_bytes=blocks))
        lines.append('| '+' | '.join([fmt(size),name,f'{fmt(ew)} + {fmt(es)}',f'{fmt(w)} + {fmt(s)}',fmt(delta),fmt(delta/size),fmt(blocks) if blocks is not None else 'unavailable'])+' |')
with (dated/'memory.csv').open('x') as f:
    writer=csv.DictWriter(f,fieldnames=memrows[0].keys());writer.writeheader();writer.writerows(memrows)
lines += ['', 'RSX allocated block bytes include headers and allocator rounding; group-reserved bytes overlap them and are not added. Additional allocator counters and post-mutation capacities are retained in raw JSON. A zero capacity delta for a small managed map means it fits inside already reserved buckets; it does not mean the map consumes no memory.', '',
'## Archived Motoko allocation measurements','',
'These are allocation/heap-statistic deltas from the archived timed build, not persistent-memory capacities. Do not compare this column as if it were the Rust capacity or RSX allocated-block column.','',
'| Entries | Total allocated bytes during build | Heap-size delta | Max-live-statistic delta |','| ---: | ---: | ---: | ---: |']
for size in data['sizes']:
    if (size,'build') in mo:
        r=mo[size,'build'];m=lambda key:statistics.median(s[key] for s in r['samples'])
        lines.append(f'| {fmt(size)} | {fmt(m("totalAllocatedBytes"))} | {fmt(m("heapBytes"))} | {fmt(m("maxLiveBytes"))} |')
lines += ['', '## Reproduction and interpretation','',
'- The original benchmark executables were retired. This renderer reads archived measurements; it does not run or qualify current canisters.',
'- Keys cross the unsigned 64-bit midpoint and follow the exact archived Fisher–Yates trace. Values are their ordinal: Rust `u64`, Motoko `Nat` (all tested values fit `u64`).',
f'- Archive: comparator-dispatch candidate; compiler banner 2.0.0-13-gfc7612098, actual source commit 92b1bdecbc7bc67fd51ad226f8d147d15494fc09. Verified selected-data SHA-256: `{archive_sha}`.',
'- Three archive trials agree exactly. Rust min/max are preserved in CSV rather than assuming deterministic medians.',
'- Instructions exclude decode, reply and final IC accounting; they are not total billed instructions or latency. Stable-memory syscall charges are part of the measured counter.',
'- Input generation, full build verification, snapshots and memory/stat queries are untimed. Full contents are checked after construction; each point result and expected final map length are checked.',
'- No warmup is run. Snapshot restoration does not promise cold host pages. Snapshots preserve each implementation’s own post-build state, including any cache already stored in that state.',
'- mo:fast data were imported, not rerun here. Its point setup and measurement happen in one message on a local map. Its counter interval includes three RTS-stat reads before the closure. The Rust runs preserve application storage costs and use counter 0; the archive uses synchronous counter 1.',
'- This deterministic trace measures reproducibility, not diverse random populations. Variable-size values, nested modules, ranges and upgrades are outside this suite.',
'- Replacement uses each public API: upstream returns the old value; RSX put discards it. Costs include different storage guarantees.',
'- Missing archived sizes/operations are marked unavailable; no interpolation. No new claim about live heap, transient peak, dirty pages, or cycles is made.',
f'- See [methodology]({Path(os.path.relpath(root / "measurement.md", dated)).as_posix()}), [import provenance]({Path(os.path.relpath(archive / "import.json", dated)).as_posix()}), and [upstream source]({Path(os.path.relpath(root / "four-way/upstream/README.md", dated)).as_posix()}).','']
shutil.copyfile(source,dated/raw_name)
shutil.copyfile(Path(__file__).with_name('json_io.py'),dated/'json_io.py')
text='\n'.join(lines).replace('[rust.json](rust.json)',f'[{raw_name}]({raw_name})')
(dated/'REPORT.md').write_text(text)
text=re.sub(r'(?<=\]\()([^\n)]+)(?=\))',lambda match:Path(os.path.relpath((dated / match.group(1)).resolve(),report.parent)).as_posix(),text)
report.parent.mkdir(parents=True,exist_ok=True)
with report.open('x') as target:
    target.write(text)
print(f'Wrote {report}, {dated / "REPORT.md"}, summary.csv and memory.csv.')
