# Minima optimization, round three — 22 October 2026

This round compares selected Main **`17c8cec7`** with the last committed best **`b20da386`**. All 26 families retain per-function measurements. These are complete replicated endpoint instructions, including page charges, request/reply work, preparation, verification and cleanup; there is no no-op subtraction. The earlier original-control gains are not attributed to this round.

[Exact data](optimization-2026-10-22-round3.json), [every function](../../experiments/2026-10-22-minima-round-three/functions.csv), [experiment and rejected ideas](../../experiments/2026-10-22-minima-round-three/README.md), and [compact evidence](../../experiments/2026-10-22-minima-round-three/evidence/README.md).

Across 378 measured cases: **349 lower, 29 equal, 0 higher** complete endpoint means. All 335 collection cases improve; the 43 controls comprise 14 lower and 29 unchanged cases. There are 32 fresh calls per case after warmup: 12,096 measured executions and 12,064 saved business replies, excluding the no-op control replies. Core/sketch population is 100,000; paper population is 2,048; temporary-builder sizes are in each label.

## Representative operations

| Complete operation | Previous instructions | Selected instructions | Change | Heap-page fee delta |
| --- | ---: | ---: | ---: | ---: |
| frozen-sorted-build-verify-drop-8192 | 87,250,438.375 | 12,450,021.375 | -85.731% | 160,000 |
| frozen-sorted-build-verify-drop-2048 | 22,281,850.375 | 3,870,878.375 | -82.628% | 160,000 |
| graph-cutset-cut-32 | 5,362,414.312 | 1,068,455 | -80.075% | 0 |
| cuckoo-buckets128-build-insert-full-verify-drop-640 | 9,540,563.781 | 6,321,665.594 | -33.739% | 0 |
| countmin-build-sparsemerge-verify-drop-512 | 4,551,447.875 | 3,931,151.875 | -13.629% | 0 |
| set-sketch-duplicate-32 | 3,924,425.281 | 3,194,080.938 | -18.610% | 0 |
| qsketch-duplicate-32 | 4,433,666.875 | 3,818,670.562 | -13.871% | 0 |
| exaloglog-estimate | 1,082,461.562 | 996,009.562 | -7.987% | 0 |
| hll-p12-estimate | 870,184 | 869,962 | -0.026% | 0 |

Seven cases use equivalent work through new reusable APIs: sorted verification at three sizes, graph prefix queries at two sizes, and 32-item Set/Q observations. The original requests, order and every business reply remain checked. Sorting, scratch preparation and value verification are charged. These are API-assisted workload improvements, not identical scalar-loop or isolated library comparisons.

## Every family

Ranges below cover every recorded case for that family; the best case is not a universal gain. Negative percentages mean fewer complete instructions. The CSV retains exact endpoint, body, heap-page and accessed/dirty-region metrics.

| Family | Cases (new API) | Lower/equal/higher | Endpoint change, best to least |
| --- | ---: | --- | ---: |
| FixedVec | 17 (0) | 17/0/0 | -15.060% to -0.010% |
| SlotArena | 13 (0) | 13/0/0 | -1.537% to -0.014% |
| BitmapSet | 12 (0) | 12/0/0 | -1.047% to -0.030% |
| FrozenHashMap | 11 (0) | 11/0/0 | -1.673% to -0.013% |
| FrozenSortedMap | 14 (3) | 14/0/0 | -85.731% to -0.044% |
| FrozenHashSet | 17 (0) | 17/0/0 | -0.772% to -0.005% |
| FrozenPrefixSums | 12 (0) | 12/0/0 | -1.701% to -0.040% |
| BlockedBloomFilter | 75 (0) | 75/0/0 | -5.981% to -0.013% |
| MinimaHll | 31 (0) | 31/0/0 | -14.916% to -0.017% |
| CountMinSketch | 26 (0) | 26/0/0 | -17.890% to -0.059% |
| BlockedCountingBloom | 32 (0) | 32/0/0 | -1.499% to -0.031% |
| CuckooFilter | 19 (0) | 19/0/0 | -33.739% to -0.015% |
| FrozenBinaryFuse | 24 (0) | 24/0/0 | -2.429% to -0.042% |
| FrozenRibbon | 3 (0) | 3/0/0 | -0.409% to -0.015% |
| RatelessIBLT | 2 (0) | 2/0/0 | -2.297% to -0.170% |
| MementoFilter | 3 (0) | 3/0/0 | -0.683% to -0.046% |
| SetSketch | 3 (1) | 3/0/0 | -18.610% to -0.231% |
| BreadcrumbFilter | 3 (0) | 3/0/0 | -0.908% to -0.033% |
| QSketch | 2 (1) | 2/0/0 | -13.871% to -0.338% |
| OmniSketch | 3 (0) | 3/0/0 | -1.231% to -0.100% |
| DDSketch | 2 (0) | 2/0/0 | -0.032% to -0.031% |
| ExaLogLog | 2 (0) | 2/0/0 | -7.987% to -0.051% |
| FrozenZor | 2 (0) | 2/0/0 | -0.426% to -0.017% |
| AerisFilter | 2 (0) | 2/0/0 | -0.525% to -0.045% |
| ExternalGraphSketch | 3 (2) | 3/0/0 | -80.075% to -0.236% |
| FrozenPhobic | 2 (0) | 2/0/0 | -0.393% to -0.014% |

## Selection and remaining costs

The shared engine now uses a genuine live Collection borrow to prove its owner and admitted block remain live. Provider Root and byte bounds remain checked; raw blocks retain owner-generation checks. Collection changes add shared prefix/lookup/observation batches, narrower fixed spans, prepared hashes, sparse/dense CountMin paths and a bounded one-page Cuckoo search snapshot. The unchanged algorithm families receive only shared-path/compiler effects; they do not inherit bespoke algorithm improvements.

The manual HLL histogram unroll was rejected. In the combined trial it increased all three full estimates, reaching +5.315% at P16. Actual Wasm showed extra conversions and loop work; syntactic opcode counts are not IC charge attribution. Main restores the old production loop, keeps the new public-path rank/histogram tests, and improves all recorded HLL cases through the other selected changes.

Two sorted bulk-verification cases use one extra accessed and dirty heap region: **+160,000 heap-page instructions** at sizes 2,048 and 8,192. Their complete costs still improve substantially. Every other recorded heap-page fee is unchanged. Fewer reads/copies/computation, rather than a general reduction in startup pages, account for this round’s gains.

Paper provider diagnostics are a separately instrumented artifact. Set32 reads drop from 32/131,072 bytes to 1/2,048; Q32 to 1/1,024; graph32 from 522/2,107,392 to 32/129,024. These counters are not the primary timing artifact, and stable API calls are not synonymous with charged regions.

## Qualification and limits

Five canonical wasm64 artifacts were built from the committed selected source using the pinned compiler and PocketIC. All four actual-canister suites passed, including normal install, KEEP, contract rejection, mutation/static-build rollback, restored contents and temporary-owner cleanup in their declared scopes. Native selection checks passed 352 tests, with one pre-existing ignore. Core/sketch raw audits replay saved modeled replies and reconcile every recorded execution/profile/page ledger; paper review checks its separate provider diagnostics and 13 profile ledgers.

Nyxus/Hylix RRT runtime inputs are unchanged: the actual saved dependency closures match selected Main. Their prior qualification is reused by exact input proof; no fresh Heavy16 throughput or latency measurement is claimed. Host time is diagnostic because instances ran concurrently.

This matrix does not time every API, encoding, precision, load factor or population. In particular, the key-only frozen-hash membership span is native-traffic tested but its dedicated actor endpoint is not measured here. Dense CountMin fixtures have no zero counters, so they protect the dense path and do not establish the sparse early-zero estimate gain. Large optional operation profiles retain their bounded-stack limits; no complete dynamic attribution is inferred for omitted profiles.
