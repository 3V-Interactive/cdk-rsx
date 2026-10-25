# Minima write pipelines — 2026-10-22

Matched wasm64 PocketIC results for all 26 families: **156 pipelines**, each
with **32 fresh calls**, after an unmeasured warm-up. Selected compiled source:
`f8c8d2fae2af4942bc8f41e5f56525824dde388c`. Instructions: **127 lower,
0 equal, 29 higher**. Every saved business output matches.

These are complete temporary lifecycles: construction, input preparation,
mutations or frozen replacement, verification and retirement. They are not
isolated insert costs or a throughput average. Tables show mean instructions per
call, rounded; the [CSV](../../experiments/2026-10-22-minima-writes/writes/functions.csv)
and [matched JSON](../../experiments/2026-10-22-minima-writes/writes/comparison.json)
retain every function at 1, 32, 256 and 1,024 inputs, including positive deltas.

## Scalar / build pipelines at 1,024 inputs

| Collection / pipeline | Before | After | Change | Heap fees before → after |
| --- | ---: | ---: | ---: | ---: |
| FixedVec | 2,370,859 | 2,289,918 | -3.41% | 720,000 → 720,000 |
| SlotArena | 5,770,376 | 5,687,384 | -1.44% | 1,200,000 → 1,200,000 |
| BitmapSet | 3,441,129 | 3,267,038 | -5.06% | 720,000 → 720,000 |
| FrozenHashMap | 13,343,386 | 13,343,134 | -0.00% | 1,040,000 → 1,040,000 |
| FrozenHashSet | 22,146,939 | 22,146,687 | -0.00% | 1,040,000 → 1,040,000 |
| FrozenSortedMap | 21,521,514 | 21,521,262 | -0.00% | 720,000 → 720,000 |
| FrozenPrefixSums | 2,119,391 | 2,119,139 | -0.01% | 720,000 → 720,000 |
| BlockedBloomFilter | 2,188,992 | 2,188,866 | -0.01% | 720,000 → 720,000 |
| MinimaHll | 3,511,140 | 3,510,804 | -0.01% | 720,000 → 720,000 |
| CountMinSketch | 9,065,004 | 9,064,626 | -0.00% | 1,040,000 → 1,040,000 |
| BlockedCountingBloom | 7,282,260 | 7,282,134 | -0.00% | 720,000 → 720,000 |
| CuckooFilter | 5,854,689 | 5,026,645 | -14.14% | 720,000 → 720,000 |
| FrozenBinaryFuse | 9,711,608 | 9,711,356 | -0.00% | 1,040,000 → 1,040,000 |
| FrozenRibbon | 17,690,582 | 17,631,690 | -0.33% | 1,040,000 → 1,040,000 |
| RatelessIBLT | 43,841,297 | 43,181,147 | -1.51% | 720,000 → 720,000 |
| MementoFilter | 6,848,899,906 | 271,351,013 | -96.04% | 1,200,000 → 720,000 |
| SetSketch | 45,136,522 | 45,265,084 | +0.28% | 720,000 → 720,000 |
| BreadcrumbFilter | 9,632,853 | 9,677,741 | +0.47% | 720,000 → 720,000 |
| QSketch | 45,993,598 | 46,122,160 | +0.28% | 720,000 → 720,000 |
| OmniSketch | 39,359,711 | 7,053,013 | -82.08% | 720,000 → 720,000 |
| DDSketch | 4,844,640 | 4,825,767 | -0.39% | 720,000 → 720,000 |
| ExaLogLog | 4,053,119 | 4,181,681 | +3.17% | 720,000 → 720,000 |
| FrozenZor | 16,669,974 | 16,669,722 | -0.00% | 1,520,000 → 1,520,000 |
| AerisFilter | 8,930,361,843 | 8,455,788,142 | -5.31% | 1,377,500 → 1,335,000 |
| ExternalGraphSketch | 36,582,275 | 36,642,900 | +0.17% | 1,200,000 → 1,200,000 |
| FrozenPhobic | 16,704,827 | 16,687,737 | -0.10% | 1,200,000 → 1,200,000 |

## Batch pipelines at 1,024 inputs

| Collection / pipeline | Before | After | Change | Heap fees before → after |
| --- | ---: | ---: | ---: | ---: |
| FixedVec | 1,801,661 | 1,801,538 | -0.01% | 720,000 → 720,000 |
| BitmapSet | 3,441,129 | 2,064,681 | -40.00% | 720,000 → 720,000 |
| BlockedBloomFilter | 2,156,736 | 2,156,610 | -0.01% | 720,000 → 720,000 |
| MinimaHll | 3,459,664 | 3,202,958 | -7.42% | 720,000 → 720,000 |
| CountMinSketch | 7,763,664 | 7,763,286 | -0.00% | 1,040,000 → 1,040,000 |
| BlockedCountingBloom | 16,618,073 | 16,644,727 | +0.16% | 1,040,000 → 1,040,000 |
| MementoFilter | 6,848,899,906 | 34,078,935 | -99.50% | 1,200,000 → 1,200,000 |
| SetSketch | 100,115,219 | 100,200,857 | +0.09% | 720,000 → 720,000 |
| QSketch | 43,310,146 | 43,395,784 | +0.20% | 1,040,000 → 1,040,000 |
| DDSketch | 4,756,389 | 4,708,998 | -1.00% | 1,040,000 → 1,040,000 |
| ExaLogLog | 3,914,689 | 4,000,327 | +2.19% | 720,000 → 720,000 |
| AerisFilter | 8,805,361,842 | 72,735,512 | -99.17% | 1,335,000 → 1,365,000 |
| ExternalGraphSketch | 43,839,110 | 43,781,353 | -0.13% | 1,200,000 → 1,200,000 |

The new BitmapSet, Memento and Aeris batch rows compare scalar baseline work
with the grouped API. They preserve business results and logical operations,
but move positive probes before deletion; their intermediate I/O order differs.
The other rows retain their original scenario definitions.

## Accounting and qualification

Complete logical-call instructions and known page counters include discarded
IC execution attempts. Committed and discarded costs and attempt counts are
separate CSV/JSON columns. Accessed/dirty heap-region counts describe committed
attempts; unavailable discarded ranges remain explicit in raw audits. A stable
write/read still incurs API/copy work, and repeated writes do not automatically
repay a whole page fee. **Heap fees are only one component**; subtracting them
does not isolate computation or remove stable-memory costs.

The [study](../../experiments/2026-10-22-minima-writes/README.md) owns selected
and rejected approaches, exact source/artifact and raw-audit proofs, native
tests, install/KEEP/rejection/rollback checks, and the separate 426 existing-case
comparison. Neither this fixed mix nor its concurrent host timings establishes
application throughput or latency. Unchanged RRT dependencies reuse their
existing qualification by source/artifact proof.
