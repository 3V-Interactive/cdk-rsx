# Minima write pipelines, round 2 — 2026-10-22

Selected compiled source: `6ad75439e82e4ccddcc25c35adce5fc56fc77bae`; matched baseline: `2512e70ea26cf466d612e3302151fc38eafeec0d`.
The default **156 pipelines across all 26 families** record **56 lower, 80 equal and 20 higher** complete instruction costs. All 4,992 saved business replies per side match. The separate eight-row SlotArena supplement records **3 lower, 0 equal and 5 higher** costs, with all 256 replies per side matching. Its four scalar rows overlap the default screen and are not additional independent coverage.

Each row has an unmeasured warm-up followed by 32 fresh ingress calls. Costs include input preparation, construction, mutations or frozen replacement, independent verification, applicable scalar-reference construction, and owner retirement. They do not isolate an insert or establish application throughput. The [CSV](../../experiments/2026-10-22-minima-writes-round2/writes/functions.csv) retains exact before/after means, deltas and percentages for every row at 1, 32, 256 and 1,024 inputs; the matched [default JSON](../../experiments/2026-10-22-minima-writes-round2/writes/default156-comparison.json) and [SlotArena JSON](../../experiments/2026-10-22-minima-writes-round2/writes/slot8-comparison.json) retain all compared statistics.

## All families at 1,024 inputs

Mean instructions per complete call, rounded. The table selects batch APIs where available; the CSV also retains every scalar row. Heap fees are reported counters in instruction units, included in total instructions.

| Family / pipeline | Before | After | Change | Heap fees before → after |
| --- | ---: | ---: | ---: | ---: |
| FixedVec (batch) | 1,801,547 | 1,725,857 | -4.201% | 720,000 → 720,000 |
| SlotArena (slice allocation¹) | 5,687,393 | 5,349,346 | -5.944% | 1,200,000 → 1,200,000 |
| BitmapSet (batch) | 2,064,690 | 2,064,690 | 0.00% | 720,000 → 720,000 |
| FrozenHashMap (build/replace) | 13,343,152 | 13,221,568 | -0.911% | 1,040,000 → 1,040,000 |
| FrozenHashSet (build/replace) | 22,146,705 | 21,907,137 | -1.082% | 1,040,000 → 1,040,000 |
| FrozenSortedMap (build/replace) | 21,521,280 | 21,471,650 | -0.231% | 720,000 → 720,000 |
| FrozenPrefixSums (build/replace) | 2,119,157 | 2,107,845 | -0.534% | 720,000 → 720,000 |
| BlockedBloomFilter (from_keys) | 2,156,619 | 1,694,557 | -21.425% | 720,000 → 720,000 |
| MinimaHll (batch) | 3,202,930 | 3,202,930 | 0.00% | 720,000 → 720,000 |
| CountMinSketch (batch) | 7,763,313 | 7,763,313 | 0.00% | 1,040,000 → 1,040,000 |
| BlockedCountingBloom (batch) | 16,644,736 | 5,306,520 | -68.119% | 1,040,000 → 1,040,000 |
| CuckooFilter (scalar insert/remove) | 5,026,654 | 5,026,654 | 0.00% | 720,000 → 720,000 |
| FrozenBinaryFuse (build/replace) | 9,711,374 | 9,667,709 | -0.450% | 1,040,000 → 1,040,000 |
| FrozenRibbon (build/replace) | 17,631,708 | 17,591,798 | -0.226% | 1,040,000 → 1,040,000 |
| RatelessIBLT (import/encode/decode) | 43,181,192 | 43,181,192 | 0.00% | 720,000 → 720,000 |
| MementoFilter (batch) | 34,078,889 | 34,078,889 | 0.00% | 1,200,000 → 1,200,000 |
| SetSketch (batch) | 100,088,244 | 39,756,179 | -60.279% | 720,000 → 720,000 |
| BreadcrumbFilter (scalar insert/remove) | 9,621,485 | 9,619,437 | -0.021% | 720,000 → 720,000 |
| QSketch (batch) | 43,283,171 | 42,704,908 | -1.336% | 1,040,000 → 1,040,000 |
| OmniSketch (append/merge/clear) | 6,940,510 | 6,940,510 | 0.00% | 720,000 → 720,000 |
| DDSketch (batch) | 4,709,025 | 4,709,025 | 0.00% | 1,040,000 → 1,040,000 |
| ExaLogLog (batch) | 3,887,714 | 3,887,714 | 0.00% | 720,000 → 720,000 |
| FrozenZor (build/replace) | 16,669,740 | 16,643,030 | -0.160% | 1,520,000 → 1,520,000 |
| AerisFilter (batch) | 72,735,365 | 61,612,460 | -15.292% | 1,365,000 → 1,365,000 |
| ExternalGraphSketch (path) | 36,588,206 | 36,588,206 | 0.00% | 1,200,000 → 1,200,000 |
| FrozenPhobic (build/replace) | 16,687,755 | 16,687,755 | 0.00% | 1,200,000 → 1,200,000 |

¹ SlotArena uses the separately matched new mode-1 supplement. The old guest accepts that flag and performs scalar allocations; the selected guest calls `allocate_from_slice`. Input-to-handle order and all set/remove/stale-handle/reuse checks match. The two guests therefore perform the same checked logical work through different allocation APIs.

Graph path and star are distinct access patterns, not scalar/batch equivalents. Both admit and remove every edge, flush bounded buffers, and verify every exact path-prefix crossing edge or star-leaf singleton cut, then empty samples after deletion. The alternate star and the costly scalar range-filter paths are retained below.

| Additional pipeline at 1,024 | Before | After | Change | Heap fees before → after |
| --- | ---: | ---: | ---: | ---: |
| ExternalGraphSketch (star) | 43,719,619 | 43,719,619 | 0.00% | 1,200,000 → 1,200,000 |
| MementoFilter (scalar) | 271,238,437 | 271,238,437 | 0.00% | 720,000 → 720,000 |
| AerisFilter (scalar) | 8,455,675,492 | 7,263,337,480 | -14.101% | 1,335,000 → 1,335,000 |

## Regressions and limits

All **20 default instruction regressions** remain in the CSV and [summary](../../experiments/2026-10-22-minima-writes-round2/writes/summary.json). The largest is **+0.545874%**, `slotarena-allocate-set-remove-reuse-1024-prepare-verify-drop` (5687392.875 → 5718438.875 instructions per call). The SlotArena supplement has 5 regressions including its four shared scalar rows; its new slice row at 1 input rises **+0.165790%**. The preliminary screen's SetSketch batch singleton increase of **+1.670454%** compares with **+0.074481%** in the selected source. The preliminary `14c503b2` screen had no actual rejected-contract companion (`NOT_RUN`) and is not final qualification.

Default heap fees are **0 lower, 155 equal and 1 higher**. Counting Bloom batch at 256 inputs changes from **720,000 to 1,040,000** fee instructions per call (**+320,000; +44.444444%**), while its total instructions fall **47.35%**. All eight SlotArena page-fee rows are equal. Total instructions and known page counters include every attempt; body Counter0, committed/discarded costs, attempt counts, work and reservations remain separate columns. Accessed/dirty region counts cover committed attempts; unavailable discarded ranges stay explicit in the raw audits. Reservations are observed before retirement, not allocation peaks. No no-op or page-fee subtraction is used; heap fees are one component, not a proxy for stable-write traffic.

The preliminary `14c503b2` raw-Wasm inspection proves identical direct SlotArena `allocate`, `get` and `set` bodies after proven static relocations, while observing extra SlotId stack copies and outlined fixture loops. It does not prove whole-pipeline equality or attribute the full selected-source regression dynamically. The scalar cost remains a reported regression. Aeris still validates complete deletion backing; its search improvement does not remove that required work. Fixed geometries and deterministic inputs do not qualify arbitrary precision, saturation, builder exhaustion, Breadcrumb promotion, Aeris duplicate stored identities, arbitrary graph cuts or interrupted graph/IBLT progress across KEEP.

Intermediate source `5f53f02f` passed the earlier complete audits but its HLL singleton shortcut increased the persistent duplicate-1,000 scalar control by **3.347629%** (+40,000 instructions per call). That shortcut was rejected; selected HLL source and tests were restored exactly to the prior base. The intermediate report and costs remain preserved separately and are not substituted for the selected measurements.

## Qualification

Both final write cohorts pass install, stable-write trap rollback, same-Wasm KEEP, actual rejected-contract rollback, and post-pipeline KEEP/fresh-write checks; both owned PocketIC servers shut down successfully. Native selected-source checks pass **407 tests with one ignored**, plus **nine Node checks**. Full raw/source audits are separate from the matched-output comparator and are linked in the study evidence.

The separate [426-case comparison](../../experiments/2026-10-22-minima-writes-round2/existing426/comparison.json) passes at the same selected source: **12 lower, 396 equal and 18 higher** instruction rows, with **2 lower, 424 equal and 0 higher** heap-fee rows. All **43 ordinary collection/no-op controls remain exactly equal**. The audit compares **13,600 saved business replies** and validates **13,632 complete primary executions per side**, reusing the qualified baseline by exact hashes. Its persistent workloads remain separate from these temporary pipelines.

All **18 existing-case instruction regressions** remain in the [complete CSV](../../experiments/2026-10-22-minima-writes-round2/existing426/functions.csv). The largest is **+0.186573%**, `set-sketch-duplicate-32` (3193995.9375 → 3199955.0625; +5959.125 per call). These persistent-workload regressions are part of the selected result, even where complete write lifecycles improve.

The selected-source RRT proof finds Minima outside the actual Nyxus/Hylix dependency closures and preserves all qualified dependency trees and build controls. It reuses their prior artifact qualification; no new Heavy benchmark is claimed. Exact result, comparator, fixture, native and runtime-proof hashes are recorded in [inputs](../../experiments/2026-10-22-minima-writes-round2/writes/inputs.json).
