# Compact immutable Read admission screen

**Selected for combined qualification; final acceptance remains pending.** The candidate keeps four transient fields after the existing full immutable Read admission. It changes neither the persisted layout nor the benchmark. Against accepted `cf3cede` / `055802`, body results are **1,841 improvements / 1,080 ties / 19 regressions**; inner results are **1,833 / 1,080 / 27**. All 13 families, three sizes and both placements are covered: 2,940 cases, one candidate trial versus three control trials. Candidate repeatability is unestablished.

At 100k entries, cells show **control body/inner → candidate body/inner instructions**. Every displayed workload is one update; batches contain 32 lookups.

| Workload | Retained | Stable |
|---|---:|---:|
| Map: single hit | 421,745/336,471 → 419,399/334,917 | 115,179/29,566 → 112,618/28,034 |
| Map: single miss | 341,227/255,953 → 338,881/254,399 | 114,558/28,945 → 111,997/27,413 |
| Map: 32 hits | 4,428,324/4,343,195 → 4,425,371/4,341,014 | 1,404,266/1,318,776 → 1,401,076/1,316,617 |
| HashMap: single hit | 421,018/335,744 → 418,657/334,199 | 186,180/100,684 → 183,855/99,137 |
| HashMap: 32 hits | 6,648,328/6,563,199 → 6,645,786/6,561,056 | 892,485/807,010 → 889,559/804,841 |
| RadixMap: single hit | 338,625/253,735 → 336,830/252,491 | 107,733/22,493 → 105,712/21,271 |
| RadixMap: 32 hits | 4,065,162/3,980,272 → 4,062,668/3,978,430 | 542,260/457,138 → 539,482/455,142 |
| Deque: single hit | 257,797/172,907 → 256,002/171,663 | 258,530/173,304 → 256,755/172,080 |
| NodeStore: single hit | 422,344/336,857 → 420,066/335,351 | 115,956/30,112 → 113,710/28,619 |
| NodeStore: 32 hits | 6,435,120/6,349,622 → 6,432,253/6,347,538 | 691,065/605,339 → 688,153/603,238 |

The source target is immutable Read admission. All **114 control combinations** of population across 13 families and Map/HashMap/RadixMap new/existing single puts across all sizes/placements remain exactly unchanged in both intervals. Read savings vary by workload and placement; these observations do not identify charged IC regions.

There are **27 body-or-inner residuals, including eight inner-only losses**. Worst body percentage and absolute increase: stable 100k NodeStore `scan-pages-256`, 151,882,053/151,796,196 → 152,280,597/152,195,506 (**+398,544 body / +399,310 inner; +0.2624%/+0.2631%**). Worst inner percentage: stable 100k Map reverse-key range, 191,700/106,087 → 191,434/106,602 (body −266, inner +515/+0.4855%). [All 27 residuals](../../artifacts/2026-10-17-round7/access/comparison/regressions.csv) are linked, including Map/Set reverse ranges and Radix pages.

All **177,696 available operation-memory metrics and 1,584 available population metrics tie**. Bloom cardinality remains unavailable in 324 operation and six population rows, never zero-filled. Committed snapshots exclude temporary peaks, traffic and dirty pages. [115 native checks passed](../../artifacts/2026-10-17-round7/access/native-execution.json); [source guards and cleanup closed](../../artifacts/2026-10-17-round7/access/completed.json).

Reads execute inside updates, not queries. Body includes scope entry/finalization; inner excludes it. Both exclude Candid/host verification and are not whole billed-call costs. These standalone deltas must not be added to other candidates’ gains.

[Full instructions](../../artifacts/2026-10-17-round7/access/comparison/instructions.csv) · [memory](../../artifacts/2026-10-17-round7/access/comparison/population-memory.csv) · [raw run](../results/2026-10-17-113939/merged/api.json.gz) · [candidate/source identity](../../artifacts/2026-10-17-round7/access/candidate.json) · [source patch](../../../experiments/2026-10-17-round7/access/source.patch) · [comparison provenance](../../artifacts/2026-10-17-round7/access/comparison/summary.json).

Comparison SHA-256: `a8d5ba54a59e4385f7c02cebcfc8c877ee768f8cb10630dd7f00f283e7df562d`. Source SHA-256: `c1196f67e84b22b72cbb0b8738e80f888bab8cff5ca89259445cbe4bf6884573`.
