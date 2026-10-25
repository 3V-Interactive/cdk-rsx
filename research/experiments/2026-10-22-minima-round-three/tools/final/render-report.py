#!/usr/bin/env python3
import json,shutil
from fractions import Fraction
from pathlib import Path
R=next(p for p in Path(__file__).resolve().parents if (p/'ver1').is_dir() and (p/'research').is_dir())
L=R/'playground/minima-next-20261022/results/main/comparison'
S=R/'research/experiments/2026-10-22-minima-round-three'
B=R/'research/benchmarks/minima';d=json.loads((L/'comparison.json').read_bytes());assert d['status']=='PASS'
shutil.copyfile(L/'comparison.json',B/'optimization-2026-10-22-round3.json')
shutil.copyfile(L/'functions.csv',S/'functions.csv')
shutil.copyfile(L/'coverage.md',S/'coverage.md')
rows={r['label']:r for l in d['lanes'] for r in l['rows']}
f=lambda x:f'{float(Fraction(x)):,.3f}'.rstrip('0').rstrip('.')
pct=lambda x:f'{float(x):+.3f}%'
lines=['# Minima optimization, round three — 22 October 2026','',
'This round compares selected Main **`17c8cec7`** with the last committed best **`b20da386`**. All 26 families retain per-function measurements. These are complete replicated endpoint instructions, including page charges, request/reply work, preparation, verification and cleanup; there is no no-op subtraction. The earlier original-control gains are not attributed to this round.','',
'[Exact data](optimization-2026-10-22-round3.json), [every function](../../experiments/2026-10-22-minima-round-three/functions.csv), [experiment and rejected ideas](../../experiments/2026-10-22-minima-round-three/README.md), and [compact evidence](../../experiments/2026-10-22-minima-round-three/evidence/README.md).','',
f"Across {d['summary']['rows']} measured cases: **{d['summary']['instructions']['lower']} lower, {d['summary']['instructions']['equal']} equal, {d['summary']['instructions']['higher']} higher** complete endpoint means. All 335 collection cases improve; the 43 controls comprise 14 lower and 29 unchanged cases. There are 32 fresh calls per case after warmup: 12,096 measured executions and 12,064 saved business replies, excluding the no-op control replies. Core/sketch population is 100,000; paper population is 2,048; temporary-builder sizes are in each label.",'',
'## Representative operations','',
'| Complete operation | Previous instructions | Selected instructions | Change | Heap-page fee delta |','| --- | ---: | ---: | ---: | ---: |']
for label in ['frozen-sorted-build-verify-drop-8192','frozen-sorted-build-verify-drop-2048','graph-cutset-cut-32','cuckoo-buckets128-build-insert-full-verify-drop-640','countmin-build-sparsemerge-verify-drop-512','set-sketch-duplicate-32','qsketch-duplicate-32','exaloglog-estimate','hll-p12-estimate']:
 r=rows[label];m=r['metrics']['instructions'];p=r['metrics']['heapPageFees']
 lines.append(f"| {label} | {f(m['before']['mean'])} | {f(m['after']['mean'])} | {pct(m['percent'])} | {f(p['deltaMean'])} |")
lines+=['','Seven cases use equivalent work through new reusable APIs: sorted verification at three sizes, graph prefix queries at two sizes, and 32-item Set/Q observations. The original requests, order and every business reply remain checked. Sorting, scratch preparation and value verification are charged. These are API-assisted workload improvements, not identical scalar-loop or isolated library comparisons.','',
'## Every family','',
'Ranges below cover every recorded case for that family; the best case is not a universal gain. Negative percentages mean fewer complete instructions. The CSV retains exact endpoint, body, heap-page and accessed/dirty-region metrics.','',
'| Family | Cases (new API) | Lower/equal/higher | Endpoint change, best to least |','| --- | ---: | --- | ---: |']
for c in d['familyCoverage']:
 counts=c['instructions'];lines.append(f"| {c['family']} | {c['rows']} ({c['equivalentWorkRows']}) | {counts['lower']}/{counts['equal']}/{counts['higher']} | {pct(c['instructionPercentMin'])} to {pct(c['instructionPercentMax'])} |")
lines+=['','## Selection and remaining costs','',
'The shared engine now uses a genuine live Collection borrow to prove its owner and admitted block remain live. Provider Root and byte bounds remain checked; raw blocks retain owner-generation checks. Collection changes add shared prefix/lookup/observation batches, narrower fixed spans, prepared hashes, sparse/dense CountMin paths and a bounded one-page Cuckoo search snapshot. The unchanged algorithm families receive only shared-path/compiler effects; they do not inherit bespoke algorithm improvements.','',
'The manual HLL histogram unroll was rejected. In the combined trial it increased all three full estimates, reaching +5.315% at P16. Actual Wasm showed extra conversions and loop work; syntactic opcode counts are not IC charge attribution. Main restores the old production loop, keeps the new public-path rank/histogram tests, and improves all recorded HLL cases through the other selected changes.','',
'Two sorted bulk-verification cases use one extra accessed and dirty heap region: **+160,000 heap-page instructions** at sizes 2,048 and 8,192. Their complete costs still improve substantially. Every other recorded heap-page fee is unchanged. Fewer reads/copies/computation, rather than a general reduction in startup pages, account for this round’s gains.','',
'Paper provider diagnostics are a separately instrumented artifact. Set32 reads drop from 32/131,072 bytes to 1/2,048; Q32 to 1/1,024; graph32 from 522/2,107,392 to 32/129,024. These counters are not the primary timing artifact, and stable API calls are not synonymous with charged regions.','',
'## Qualification and limits','',
'Five canonical wasm64 artifacts were built from the committed selected source using the pinned compiler and PocketIC. All four actual-canister suites passed, including normal install, KEEP, contract rejection, mutation/static-build rollback, restored contents and temporary-owner cleanup in their declared scopes. Native selection checks passed 352 tests, with one pre-existing ignore. Core/sketch raw audits replay saved modeled replies and reconcile every recorded execution/profile/page ledger; paper review checks its separate provider diagnostics and 13 profile ledgers.','',
'Nyxus/Hylix RRT runtime inputs are unchanged: the actual saved dependency closures match selected Main. Their prior qualification is reused by exact input proof; no fresh Heavy16 throughput or latency measurement is claimed. Host time is diagnostic because instances ran concurrently.','',
'This matrix does not time every API, encoding, precision, load factor or population. In particular, the key-only frozen-hash membership span is native-traffic tested but its dedicated actor endpoint is not measured here. Dense CountMin fixtures have no zero counters, so they protect the dense path and do not establish the sparse early-zero estimate gain. Large optional operation profiles retain their bounded-stack limits; no complete dynamic attribution is inferred for omitted profiles.','']
(B/'optimization-2026-10-22-round3.md').write_text('\n'.join(lines))
print(json.dumps({'report':str(B/'optimization-2026-10-22-round3.md'),'summary':d['summary']}))
