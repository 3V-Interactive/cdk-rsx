# Populated Hylix mutation results

21 October 2026. Three matching runtime variants use the same frozen probe. Each has three interleaved maps with **100k or 1M records per map** (300k/3M total), populated before measurements. Values are `u64`; the population order is ascending, interleaved across maps. These results do not cover random population or other key/value geometries.

**Every table entry is mean complete metered instructions per public call**, rounded to the nearest integer, including SDK/Wire and both memories. Batched rows report the complete batch, not instructions per item. All samples count toward each mean; no state-dependent noop is subtracted. The first-lookup row has one sample and is diagnostic. Each run has 753 measured calls plus 15 separately recorded loading noops.

Variants: encoded insertion control `b5b4cf05`; encoded removal `6f459a30` (integrated at `3e3215de`); bottom-up single-search plus encoded removal `5a9cee40`. The latter changes split policy, occupancy and resulting tree shape; its effects cannot be attributed solely to doing one search.

## 100,000 records per map (300,000 total)

| Complete call | Encoded control | Encoded removal | Bottom-up combined | Combined vs removal |
| --- | ---: | ---: | ---: | ---: |
| First lookup (one diagnostic call) | 1,230,973 | 1,230,973 | 1,146,258 | -6.88% |
| Same key ×32 | 1,347,664 | 1,347,664 | 1,287,608 | -4.46% |
| Neighboring keys ×32 | 1,427,371 | 1,427,371 | 1,327,116 | -7.02% |
| Distant keys ×32 | 2,687,253 | 2,687,253 | 2,675,146 | -0.45% |
| Three-map lookups ×128 | 5,546,913 | 5,546,913 | 5,666,817 | +2.16% |
| Distant lookup, separate calls | 1,242,171 | 1,242,171 | 1,280,801 | +3.11% |
| Scan 4,096 rows | 7,465,826 | 7,465,826 | 7,307,119 | -2.13% |
| Single transfer | 1,612,496 | 1,612,496 | 1,821,245 | +12.95% |
| Transfers ×32 | 10,308,692 | 10,308,692 | 10,757,428 | +4.35% |
| Single insertion | 1,659,800 | 1,659,800 | 1,720,719 | +3.67% |
| Distributed single removal | 2,483,568 | 2,438,092 | 1,797,553 | -26.27% |
| Distributed removals ×32 | 13,184,765 | 12,473,053 | 16,172,394 | +29.66% |
| Absent removals ×32 | 2,362,227 | 1,998,763 | 1,978,987 | -0.99% |
| Alternating edge, single | 1,562,206 | 1,546,300 | 1,498,194 | -3.11% |
| Alternating edges ×32 | 3,409,365 | 2,918,767 | 2,753,861 | -5.65% |

| Whole screen / capacity | Encoded control | Encoded removal | Bottom-up combined |
| --- | ---: | ---: | ---: |
| Instructions, 753 measured calls | 2,443,649,707 | 2,345,461,273 | 2,418,038,149 |
| Grown stable bytes | 41,025,536 | 41,025,536 | 38,469,632 |
| Grown heap bytes | 16,842,752 | 16,842,752 | 16,842,752 |

All variants return identical expected results and final contents. Exhaustive final queries, performed after tracing stops, check 296,576 rows per variant.

## 1,000,000 records per map (3,000,000 total)

| Complete call | Encoded control | Encoded removal | Bottom-up combined | Combined vs removal |
| --- | ---: | ---: | ---: | ---: |
| First lookup (one diagnostic call) | 1,316,810 | 1,316,810 | 1,154,030 | -12.36% |
| Same key ×32 | 1,587,494 | 1,587,494 | 1,404,091 | -11.55% |
| Neighboring keys ×32 | 1,676,970 | 1,676,970 | 1,443,657 | -13.91% |
| Distant keys ×32 | 2,925,026 | 2,925,026 | 3,166,287 | +8.25% |
| Three-map lookups ×128 | 6,414,604 | 6,414,604 | 6,335,462 | -1.23% |
| Distant lookup, separate calls | 1,227,790 | 1,227,790 | 1,252,553 | +2.02% |
| Scan 4,096 rows | 7,480,124 | 7,480,124 | 7,276,872 | -2.72% |
| Single transfer | 1,690,837 | 1,690,837 | 1,727,190 | +2.15% |
| Transfers ×32 | 10,751,058 | 10,751,058 | 11,191,418 | +4.10% |
| Single insertion | 1,738,335 | 1,738,335 | 1,647,151 | -5.25% |
| Distributed single removal | 2,837,549 | 2,771,315 | 1,796,069 | -35.19% |
| Distributed removals ×32 | 24,693,070 | 23,155,399 | 9,158,228 | -60.45% |
| Absent removals ×32 | 2,576,965 | 2,193,529 | 2,240,331 | +2.13% |
| Alternating edge, single | 1,681,738 | 1,664,678 | 1,700,864 | +2.17% |
| Alternating edges ×32 | 3,619,936 | 3,100,273 | 3,043,804 | -1.82% |

| Whole screen / capacity | Encoded control | Encoded removal | Bottom-up combined |
| --- | ---: | ---: | ---: |
| Instructions, 753 measured calls | 3,339,938,845 | 3,181,219,348 | 2,039,048,378 |
| Grown stable bytes | 409,665,536 | 409,665,536 | 384,040,960 |
| Grown heap bytes | 16,842,752 | 16,842,752 | 16,842,752 |

All variants return identical expected results and final contents. Exhaustive final queries, performed after tracing stops, check 2,996,576 rows per variant.

## Interpretation

Encoded removal preserves all ten earlier lookup/scan/transfer/insertion cases exactly at both scales and improves every new deletion sequence. Bottom-up combined is a qualified alternative with different split policy: it costs **3.09% more** over the 300k screen but **35.90% less** over the 3M screen than removal. Its distributed batch deletion changes +29.66% / −60.45%, respectively. Neither size alone establishes a universal tree-layout benefit.

On the separately pinned complete Heavy16 workload, bottom-up combined saves **2.40%** against removal (382.012B vs 391.405B), both at 66 rounds, with admission p50/p95/max higher by 0.6/0.6/1.2 seconds. It grows 6,225,920 more stable bytes in RRts despite using fewer stable bytes in both business-map screens. These are explicit workload tradeoffs, not gains to add together or automatic rejection gates. An additional experiment keeps the original preemptive split shape while eliminating the second search; it has no IC performance claim yet.

The diagnostic map server is `2e1dae35…`, generation `a518b258-1c43-4226-bafc-f4c37e5233f2`; complete Heavy16 uses the separate older pinned server. Only like-for-like variants within each measurement are compared. Heap fees are exported separately but remain included; their residual does not isolate computation. Client wall times were collected during concurrent runs and are not used to claim replica latency changes.

See [machine-readable summaries and proof hashes](results.json), the [probe methodology](README.md), [encoded removal qualification](../2026-10-21-hylix-encoded-removal/README.md) and [current experiment assessment](../2026-10-21-hylix-assessment/README.md). Raw bounded trace shards, actual build manifests and independent audits remain linked by exact path/hash in the receipt.
