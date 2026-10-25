# Runtime recovery and allocation placement — 22 October 2026

Combined product source `c5c905dc`, measured from Main with receipt HEAD
`904f811d`. The [experiment](../experiments/2026-10-22-sdk-entry/bulk-recovery/README.md)
adds optional Nyxus allocation priorities and recovers leftover transient page
runs at executable replacement. Build-time persistent-data admission excludes
Runtime pointers; meaningful owner, callback, task, loan and Hylix flush checks
remain. A forgotten ordinary byte buffer no longer has to block an upgrade.

| Complete operation | Earlier baseline 614 | Previous SDK c865 | Combined SDK c5 |
| --- | ---: | ---: | ---: |
| No-op | 483,273 | 163,211 | 163,211 |
| FixedVec distant get, 100k entries | 736,703.375 | 414,746.375 | 414,705.375 |
| FrozenSortedMap distant get, 100k entries | 830,595.65625 | 508,638.65625 | 508,597.65625 |
| Nyxus Heavy16 | 95,877,333,318 | 93,250,369,865 | 93,131,411,948 |
| Hylix Heavy16 | 379,336,556,097 | 371,741,160,372 | 370,685,292,676 |

All values are instructions. Lookup means use 32 fresh awaited updates after
warmup, with decoding, preparation, operation, reply and cleanup included. Heavy16
totals cover the complete replicated workload and maintenance; discarded queries
are separate. Controls are reused by verified artifact/source hashes. No no-op
cost is subtracted. [Exact qualification](../experiments/2026-10-22-sdk-entry/bulk-recovery/qualification-final.json)
and [all 590 function cases](../experiments/2026-10-22-sdk-entry/bulk-recovery/all-functions.csv)
retain the workload sizes and measurement boundaries.

Against the immediately previous SDK, **535 cases improve, 48 tie and seven cost
more**. Each higher-cost case acquires one extra 80k heap access fee: FrozenZor
build/replace at 1,024 inputs, two ExternalGraph 1,024-edge ingestion patterns,
and FrozenPhobic build/replace at all four sizes. The largest relative increase
is PHOBIC at one input, +8.176%. Every incremental result remains in
[the comparison CSV](../experiments/2026-10-22-sdk-entry/bulk-recovery/incremental-vs-c865.csv).

Against 614, 589 complete cases improve and one costs more: ordinary Hylix Map
scan at 4,096 entries, +104,003.0625 instructions (+1.889%). All 547 Minima cases
improve against that earlier baseline. Heap fees decrease in 583 cases and tie
in seven. These counts do not imply a pooled production performance score.

Nyxus Heavy16 improves a further **0.128%** against c865 with the same 49 rounds
and latency. Hylix improves a further **0.284%**, with p50/p95/max workflow latency
21.6/28.8/33.0s → 20.4/28.2/31.2s. Hylix finishes cleanup in **68 rounds rather
than 67** and uses **5 MiB more stable capacity** than c865; both engines retain
269,484,032 bytes of Wasm capacity. Relative to 614, Hylix's completion increases
64 → 68 rounds, while its workflow latency quantiles tie. The original Heavy
gate remains `REGRESSION`; selecting the instruction/recovery gains is an
explicit tradeoff. [Heavy comparison](../experiments/2026-10-22-sdk-entry/bulk-recovery/heavy-comparison.json)
and [incremental Heavy results](../experiments/2026-10-22-sdk-entry/bulk-recovery/incremental-heavy-vs-c865.json)
preserve work, physical calls, memory, latency and errors separately.

Native validation passes 434 checks. Actual-Wasm tests cover leaked Vec/Box
recovery, repeated KEEP, rollback, skipped teardown rejection, Hylix loans,
callbacks, timers and both populated engine roots. All 18,848 saved business
replies match across the 590-case suite. All 48 paired profiles reconcile with
zero observer delta; 35 physical-stack and 35 runtime-origin tables remain
partial. Correctness, attribution and performance gates remain distinct.

Qualification uses pinned PocketIC `2e1dae35…`. The separate
[bounded entry diagnostic](../experiments/2026-10-22-sdk-entry/bulk-recovery/diagnostic/README.md)
uses `48c5543e…` and refreshes [the maintained call path](../../docs/initpath.md).
Its two individual calls are not substituted for the qualification means.
The [previous report](sdk-entry-2026-10-22.md) and its lossless evidence remain
frozen. Later forum application measurements are independent of this gate.
