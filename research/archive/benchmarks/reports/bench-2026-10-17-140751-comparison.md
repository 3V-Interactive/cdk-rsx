# Fresh-allocation admission screen: 140751

**Rejected.** The complete 2,940-case screen has **28 improvements, 2,706 ties and 206 regressions in both instruction intervals**, versus accepted `80b18c3` / `114639`. All 13 families, 100/10k/100k sizes and both placements are included. One candidate trial versus three controls does not establish repeatability.

The candidate admits a fully initialized ordinary allocation into the existing Write block cache. It adds no new cache or public API. The measured point controls below remain unchanged; population effects are mixed, with material RTree regressions.

At 100k entries, cells show **control body/inner → candidate body/inner instructions**. Each row is one update except the explicitly counted population totals; insert32 inserts 32 entries.

| Operation | Retained | Stable |
|---|---:|---:|
| Map single hit | 419,399/334,917 (unchanged) | 112,618/28,034 (unchanged) |
| Map new put | 671,732/585,970 (unchanged) | 525,026/438,925 (unchanged) |
| HashMap new put | 438,326/352,564 (unchanged) | 443,492/357,384 (unchanged) |
| RTree insert32 | 3,544,977/3,459,232 → 3,557,285/3,471,540 | 3,789,349/3,703,258 → 3,801,657/3,715,566 |
| RTree populate (196 updates) | 8,561,954,745/8,545,145,349 → 8,691,915,099/8,673,761,927 | 8,804,573,872/8,787,698,626 → 8,934,539,711/8,916,323,972 |
| Radix populate (196 updates) | 7,096,466,167/7,079,705,009 → 7,096,386,651/7,079,625,146 | 7,498,072,736/7,481,268,258 → 7,498,099,362/7,481,294,645 |

The largest relative loss is 100-entry retained RTree population: **2,810,027/2,724,397 → 2,908,282/2,821,814**, adding **98,255 body / 97,417 inner** (+3.4966%/+3.5757%). The largest absolute loss is stable 100k RTree population: **+129,965,839 body / +128,625,346 inner** (+1.4761%/+1.4637%). At 100k, RTree insert32 adds 12,308 in each interval; its single-insert control ties.

The largest relative improvement is stable 100-entry Radix population: **2,966,851/2,880,792 → 2,941,099/2,854,785** (−0.8680% body/−0.9028% inner). Retained 100k Radix population saves only 79,516 body / 79,863 inner, about 0.0011%. These gains do not establish a general allocation speedup. [All 206 residuals](../../artifacts/2026-10-17-round8/admission/comparison/regressions.csv) remain available.

**All observed committed-memory metrics tie:** 177,696 operation and 1,584 population rows. Another 324 operation and six population cardinality rows remain unavailable for Bloom; they are not zero-filled. These snapshots do not measure transient peaks, allocation traffic or dirty pages. [128 native executions passed](../../artifacts/2026-10-17-round8/admission/native-execution.json); correctness evidence does not change the performance rejection.

Ordinary read cases execute inside updates, not queries. Body includes scope entry/finalization; inner excludes it. Both exclude Candid and host verification and are not whole billed-call costs. No instruction difference here is attributed to an instrumented IC page charge.

[All instructions](../../artifacts/2026-10-17-round8/admission/comparison/instructions.csv) · [population memory](../../artifacts/2026-10-17-round8/admission/comparison/population-memory.csv) · [raw run](../results/2026-10-17-140751/merged/api.json.gz) · [completed guards](../../artifacts/2026-10-17-round8/admission/completed.json) · [candidate source](../../artifacts/2026-10-17-round8/admission/candidate.json) · [comparison provenance](../../artifacts/2026-10-17-round8/admission/comparison/summary.json).

Comparison SHA-256: `80ef674fee3ee228a8affd05448b34abe441d833617876cca153b9312ee60956`. Store source SHA-256: `4f0d46067b68481b0b4f221e5e84f023005def2cb6b65a9875d32a8f2bcd4071`.
