# Minima optimization — 21–22 October 2026

**Accepted Minima-only changes reduce complete paper-matrix instructions by
74.1334%: 6,028,095,398→1,559,264,311, with all 32 rows improving.** Native,
matched-trial and main paper/core/sketch independent gates pass. SDK/Store code
is the original `9ede538d` source. Both RRT modules exactly match their qualified
controls, so Heavy16 totals, latency and capacity are reused unchanged; no new
Heavy run is implied.

The aggregate equally weights the fixed 32-case matrix and is strongly
influenced by Aeris range. It is not a deployment frequency model. Complete
instructions include protocol, Store, work, reply and cleanup. Body Counter0,
heap charges and endpoints overlap; no noop or page floor is subtracted.

[Exact data](optimization-2026-10-21.json), the
[experiment index](../../experiments/2026-10-21-minima-optimization/README.md) and
[split tar/SHA evidence](../../experiments/2026-10-21-minima-optimization/evidence/README.md)
retain accepted and rejected cohorts separately. The
[original paper packet](../../experiments/2026-10-21-minima-paper-collections/evidence/README.md)
is reused by hash rather than duplicated.

## Exact accepted scope

Selected code/test source is `954070d9`. Main paper Wasm is
`07d86d24bb2db8866443f07626e7e8b284be18f6d99cece0f699e81cb8a9ee70`;
matched trial Wasm is
`117b917cfb1921369eb2f5c574d7ab6018a5a009de10dfb415d9af6abd1acb6b`.
Their root/stem/compiler classes differ. Each has its own source/archive,
artifact and runtime audit. Their separately captured 32 instruction/body/page
statistics and saved semantic replies match exactly. The main normal/IO/reject
trio has matching compiler/debug/remap settings and admitted class.

The table compares main with frozen full-paper `ic-v3` (6,028,095,398). The
separate matched `baseline-v4` total is 6,028,095,402, four instructions higher;
its history and first-call/noop controls remain separately labelled in JSON.
Matched trial noop is unchanged at 483,273 complete/480,000 heap instructions.
Means round to the nearest instruction; percentages use exact totals.

| Scenario | Canonical control mean | Accepted main mean | Change | Heap fee delta/call |
| --- | ---: | ---: | ---: | ---: |
| ribbon-query | 740,169 | 735,928 | -0.5730% | +0 |
| ribbon-query-32 | 908,575 | 902,631 | -0.6542% | +0 |
| rateless-progress-1 | 909,948 | 904,795 | -0.5663% | +0 |
| rateless-progress-32 | 1,131,792 | 1,110,583 | -1.8739% | +0 |
| memento-point | 875,026 | 758,097 | -13.3629% | +0 |
| memento-range-32 | 5,263,928 | 2,137,246 | -59.3983% | +0 |
| set-sketch-estimate | 975,135 | 970,904 | -0.4339% | +0 |
| set-sketch-duplicate-32 | 22,038,388 | 3,927,497 | -82.1788% | +0 |
| breadcrumb-point | 740,805 | 734,063 | -0.9101% | +0 |
| breadcrumb-count-32 | 940,055 | 859,632 | -8.5552% | +0 |
| qsketch-estimate | 1,900,093 | 966,014 | -49.1597% | +0 |
| qsketch-duplicate-32 | 21,830,454 | 4,436,739 | -79.6764% | +0 |
| omni-sketch-conjunction | 1,054,820 | 1,050,063 | -0.4510% | +0 |
| omni-sketch-conjunction-8 | 1,622,535 | 1,613,781 | -0.5395% | +0 |
| ddsketch-query | 754,229 | 749,994 | -0.5615% | +0 |
| ddsketch-query-32 | 1,376,093 | 1,370,401 | -0.4136% | +0 |
| exaloglog-estimate | 1,416,444 | 1,087,132 | -23.2492% | +0 |
| exaloglog-duplicate-32 | 855,475 | 849,815 | -0.6616% | +0 |
| zor-query | 740,978 | 736,731 | -0.5731% | +0 |
| zor-query-32 | 952,137 | 946,095 | -0.6346% | +0 |
| aeris-point | 4,270,510 | 774,497 | -81.8641% | -640,000 |
| aeris-range-32 | 94,047,040 | 2,118,298 | -97.7476% | -640,000 |
| graph-cutset-cut | 908,139 | 901,624 | -0.7173% | +0 |
| graph-cutset-cut-8 | 2,199,421 | 2,176,762 | -1.0302% | +0 |
| phobic-query | 738,137 | 733,901 | -0.5739% | +0 |
| phobic-query-32 | 859,634 | 853,910 | -0.6659% | +0 |
| set-sketch-joint | 1,616,778 | 1,436,774 | -11.1335% | +0 |
| ribbon-query-8 | 840,094 | 835,477 | -0.5495% | +0 |
| memento-point-32 | 5,264,312 | 1,627,921 | -69.0763% | +0 |
| breadcrumb-point-32 | 947,361 | 860,784 | -9.1388% | +0 |
| omni-sketch-conjunction-32 | 3,561,350 | 3,538,888 | -0.6307% | +0 |
| graph-cutset-cut-32 | 6,098,130 | 6,020,033 | -1.2807% | +0 |

## What changed and what the counters mean

Minimal A+B authority retains full owner/root/generation/domain/bounds checks
while eliminating a redundant physical Slot read and compacting Slot/free-list
metadata. Compact initialized byte scratch keeps source-node alignment at the
storage boundary. Range code reads selected runs and streams existing encodings;
nonmonotonic multi-node metadata can still refetch a source page.

Set/Q retain their paper sampling and exact register/hash bytes. Prepared XXH64
hoists the source-known first lane; conservative bounds reject only impossible
register increases. Q hoists immutable weight math. Set joint fuses ordered
sums; Q/Exa evaluate occupied likelihood bins with exact power-of-two recurrence
and stop bisection only at a rounded fixed point. Original logarithms and rank
rounding remain for possible updates. Native/reference and numeric boundary
proofs are in the [sketch notes](../../experiments/2026-10-21-minima-optimization/notes/sketches.md).
No duplicate-key set or altered statistical interpretation is used.

The actor-owned Global pool holds 8,192 initialized payload bytes plus metadata
and is recreated after restoration. Populated-use savings are measured after
binding/setup; one-time binding/initialization costs are not separately timed.
Actual KEEP/drop gates pass. The graph fixture constructs its fixed vertex
prefix array inside the measured endpoint with identical requests. This is
fixture preparation/allocation work, not a graph collection algorithm gain.

Matched diagnostic inputs/state show these collection/provider effects:

| Case | Before | Accepted |
| --- | ---: | ---: |
| Aeris point | 5 reads / 20,480 B | 2 reads / 3,080 B |
| Aeris 32 ranges | 160 reads / 655,360 B | 64 reads / 98,560 B |
| Memento point bytes | 8,192 B | 2,060 B |
| Set joint | 4 reads / 16,384 B | 2 reads / 8,192 B |

These counters are not exhaustive IC API counts. Normal timed guests compile
software counters out: matching zeros mean uncollected. Heap fees fall
778,400,000→737,440,000 across the matrix. Aeris point/range fall
1,360,000→720,000 per call. All 13 final profiles retain the common 720,000:
regions 15/17/33/34 read+write and 16 read. Aeris removes four additional old
regions: 32 provider control, 35 zero allocation, 36 decoded Vec and 37 unknown.
They are not all exclusively scratch. Old first origins are not exclusive page
ownership. Every final ledger reconciles; only Exa reaches the final physical
stack cap. Old control Q/Exa/Aeris partial attribution remains historical.

The checked IC uses 64-KiB growth/tracked regions and 4-KiB logical stable
first-read bookkeeping; first access and write each charge 80,000 per tracked
region. Direct first-read eligibility requires the entire logical source range
untouched, independent of destination alignment. Copies still pay API and
heap-destination work, and prior committed calls do not warm later executions.
The non-heap-page remainder may include stable admission/API/copy charges and
is not pure computation. Final paper Wasm/stable capacities remain
16,842,752/1,835,008 bytes; capacity is not live payload or host RSS.

## Qualification and RRT preservation

| Main gate | Rows | Saved primary replies | Profile/control pairs | Lifecycle stages | Raw traces / committed executions |
| --- | ---: | ---: | ---: | ---: | ---: |
| Paper | 32 | 1,024 | 13 | 9 | 91 / 1,083 |
| Core | 159 | 5,056 | 17 | 5 | 193 / 5,122 |
| Sketch suite | 150 | 4,800 | 9 | 4 | 168 / 4,818 |

All three independent source/artifact/raw/semantic/cleanup audits pass: 452
traces, 11,023 committed executions, 78 profile replies, 32 paper I/O companions
and 18 lifecycle stages. Retained snapshots support offline replay; actual
KEEP/rejection/rollback transitions run in the pinned runners. Servers exit 0
and teardown is clean. Native passes are 229 unit + 30 integration + 15 doctests,
one existing ignore; the accepted paper fixture adds four passes and host tests
seven. The 150 same-fixture sketch rows all improve (-49 to -384,005 mean
instructions), with unchanged pages. No core performance comparison is claimed:
the old core `ic-v3` fixture predates the sketch child/API.

[Exact RRT proof](../../experiments/2026-10-21-minima-optimization/notes/accepted-rrt-reuse-both.json)
checks installed **and raw** module equality, compiler/tools/flags/remaps,
source/output archives and application graphs. Qualified control observations
are reused, not remeasured:

| RRT control | Complete instructions | p50/p95/max ms | Wasm/stable capacity B |
| --- | ---: | ---: | ---: |
| Nyxus | 95,877,333,318 | 4,800/11,400/18,600 | 269,484,032 / 0 |
| Hylix | 379,336,556,097 | 20,400/28,200/31,200 | 269,484,032 / 282,853,376 |

Exact work remains 19,200 workflows, 594,000 steps, 202,800 attempts, 180,000
endpoint messages, 27,600 dispatches, 360,000 wire items and 1,024 verified
blocks, with zero recorded traps/reoffers. Finished replicated totals include
ordinary maintenance tails; discarded queries, aborted DTS and scheduler-only
accounting stay separate. Simulated IC latency is not mainnet throughput. The
[earlier Heavy report](../heavy16/bench-2026-10-21-page-bins.md) retains its strict
regression flags and original Hylix latency/capacity tradeoffs.

## Other core and sketch collections

The [full accepted core table](../../experiments/2026-10-21-minima-optimization/notes/accepted-core-results.md)
and [full accepted sketch table](../../experiments/2026-10-21-minima-optimization/notes/accepted-sketch-results.md)
retain every endpoint row. All [150 sketch comparisons](../../experiments/2026-10-21-minima-optimization/notes/accepted-sketches-comparison.json)
are saved with exact inputs and page metrics. Representative current 100,000-key
core single-operation costs follow (32 samples, scalar repeat pattern). These are
current full-call costs; no matched old core speedup is claimed.

| Core operation | Complete mean | Heap fee mean |
| --- | ---: | ---: |
| fixed-vec | 816,867 | 800,000 |
| slot-arena | 817,038 | 800,000 |
| bitmap | 736,490 | 720,000 |
| frozen-hash | 821,492 | 800,000 |
| frozen-sorted | 830,973 | 800,000 |
| hylix-map | 1,205,409 | 1,120,000 |
| hylix-vec | 1,179,413 | 1,120,000 |
| hylix-set | 1,203,599 | 1,120,000 |
| nyxus-map | 997,345 | 980,000 |
| prefix-sums | 817,140 | 800,000 |
| frozen-hash-set | 900,882 | 880,000 |

## Rejected experiments and setup failures

This frozen 14-trial history uses its own matched baseline-v4 denominator:

| Historical trial | Complete case instructions | Change vs baseline-v4 | Heap fee delta |
| --- | ---: | ---: | ---: |
| baseline-v4 | 6,028,095,402 | control | +0 |
| authority-v2 | 6,024,802,170 | -0.054631% | +0 |
| alignment-v1 | 6,028,087,658 | -0.000128% | +0 |
| heap-v1 | 6,039,590,986 | +0.190700% | +10,240,000 |
| loan-v1 | 6,028,972,384 | +0.014548% | +0 |
| combined-v2 | 1,566,059,790 | -74.020654% | -41,120,000 |
| combined-v3 | 1,564,859,596 | -74.040564% | -40,960,000 |
| cached-global | 1,560,444,076 | -74.113813% | -40,960,000 |
| cached-nyxus | 1,560,444,076 | -74.113813% | -40,960,000 |
| main-inline-v1 | 1,562,392,780 | -74.081486% | -40,960,000 |
| cached-global-inline | 1,557,977,260 | -74.154735% | -40,960,000 |
| cached-nyxus-inline | 1,557,977,260 | -74.154735% | -40,960,000 |
| control-placement-global | 1,558,178,849 | -74.151390% | -40,960,000 |
| control-placement-nyxus | 1,425,953,113 | -76.344881% | -174,080,000 |

Authority-v2 is A only. Combined-v3 contains the rejected lazy SDK and is an
intermediate, not the accepted final artifact. Full C/D/E metadata lost to A+B;
per-call heap scratch and isolated loans regress all 32 rows despite smaller
frames. Cached Global/Nyxus tie before placement. Placed Nyxus saves page fees
in 29 workloads but regresses all three graph rows; those losses remain in JSON.
Inline codec saves 2,409 per populated case call but adds 80,000 noop page fees.
Its earlier allocator first touch did not exclusively own the populated region.

All shared SDK/Store changes were rejected on complete Heavy16 performance:

| Rejected shared cohort | Nyxus complete / change | Hylix complete / change |
| --- | ---: | ---: |
| Lazy executor only | 95,966,847,966 / +0.093364% | 382,083,278,828 / +0.724086% |
| Inline codec | 96,464,272,566 / +0.612177% | 382,387,956,191 / +0.804404% |
| Placed controls | 96,476,810,479 / +0.625254% | 381,883,215,545 / +0.671346% |

Their complete page, latency, capacity, work and source pins remain in JSON and
preserved audits. Placed Nyxus has no latency gain and +505,040,000 heap fees.
Placed Hylix has -550,480,000 heap fees and -1,245,184 stable capacity bytes, but
p50/p95/max rise 1200/1200/2400 ms. All shared SDK/Store/annotation/placement
changes are removed from the accepted source.

[Failures](../../experiments/2026-10-21-minima-optimization/failure-notes.md)
include initial harness setup, Rateless initialization, rejected implicit
`Option<Block>` ABI representation, prototype test errors, pre-canister deep
state-path Heavy launches and a correctly rejected mixed-debug compiler class.
The accepted trio uses identical debug/root/target settings; no safety waiver.
One post-gate package README correction is recorded separately: 449/450 current
project inputs match the exact qualified source, with no Rust/Cargo/tool change.
The archived source remains authoritative for each prepared artifact.
