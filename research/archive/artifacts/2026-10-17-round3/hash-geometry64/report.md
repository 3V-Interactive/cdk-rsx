# Adaptive Hash geometry64: rejected standalone screen

**Rejected for the combined candidate.** Wider adaptive leaves reduce memory and clear/population costs at 100,000 entries but retain material insertion and scan regressions. Against the frozen 022339 control, **238 cases improve, 38 are unchanged, and 246 regress** in both measured instruction intervals. The ordinary 100,000-entry stable HashMap `put_new_single` rises from 767,569 to 867,090 body instructions; the partition-boundary probe rises from 1,072,758 to 1,931,324. The proposed 32-position companion was cancelled before build or execution; no companion measurement supports this report.

Coverage is HashMap and HashSet, retained and stable, at sizes **100, 10,000 and 100,000**: 12 complete cohorts and 522 cases. Each candidate case has **one trial**, compared with the median of three control trials. Candidate repeatability is unestablished and repetition fields remain null. This selected screen does not constitute a 13-family qualification.

| Comparison | Interval | Improved | Unchanged | Regressed |
|---|---|---:|---:|---:|
| Geometry64 versus 022339 | Body | 238 | 38 | 246 |
| Geometry64 versus 022339 | Inner | 238 | 38 | 246 |
| Geometry64 versus layout16 | Body | 204 | 96 | 222 |
| Geometry64 versus layout16 | Inner | 199 | 96 | 227 |

The layout16 comparison is a separate **one-trial versus one-trial** selection table, derived from the two independently validated comparisons to the identical 022339 control. It is not an additional measurement, and the baseline pin is unchanged. [Selection receipt](selection-vs-layout16/summary.json), [all 522 selection rows](selection-vs-layout16/instructions.csv), and [all 227 selection residuals](selection-vs-layout16/regressions.csv) preserve that distinction.

Representative absolute measurements against 022339 follow. Values total all measured instructions for the workload, including bounded calls where shown; negative changes are improvements.

| Family / placement | Size | Operation | Calls | Body control → candidate | Body change | Inner control → candidate | Inner change |
|---|---:|---|---:|---:|---:|---:|---:|
| hash-map / retained | 100,000 | `get_hit_single` | 1 | 430,708 → 430,101 | -607 (-0.141%) | 344,881 → 344,274 | -607 (-0.176%) |
| hash-map / stable | 100,000 | `get_hit_single` | 1 | 275,782 → 277,089 | +1,307 (+0.474%) | 189,733 → 190,935 | +1,202 (+0.634%) |
| hash-map / retained | 100,000 | `put_new_single` | 1 | 683,623 → 702,667 | +19,044 (+2.786%) | 597,849 → 616,893 | +19,044 (+3.185%) |
| hash-map / stable | 100,000 | `put_new_single` | 1 | 767,569 → 867,090 | +99,521 (+12.966%) | 681,459 → 780,989 | +99,530 (+14.605%) |
| hash-map / retained | 100,000 | `insert_partition_boundary_probe` | 1 | 836,335 → 1,771,505 | +935,170 (+111.818%) | 750,103 → 1,685,273 | +935,170 (+124.672%) |
| hash-map / stable | 100,000 | `insert_partition_boundary_probe` | 1 | 1,072,758 → 1,931,324 | +858,566 (+80.034%) | 986,293 → 1,844,742 | +858,449 (+87.038%) |
| hash-map / retained | 100,000 | `populate` | 196 | 6,365,218,451 → 5,348,656,684 | -1,016,561,767 (-15.971%) | 6,348,315,732 → 5,331,758,805 | -1,016,556,927 (-16.013%) |
| hash-map / stable | 100,000 | `populate` | 196 | 6,505,172,411 → 5,746,046,016 | -759,126,395 (-11.670%) | 6,488,199,098 → 5,729,080,643 | -759,118,455 (-11.700%) |
| hash-map / retained | 100,000 | `clear_all_bounded` | 98 | 11,091,309,709 → 6,760,318,618 | -4,330,991,091 (-39.049%) | 11,082,903,868 → 6,751,912,777 | -4,330,991,091 (-39.078%) |
| hash-map / stable | 100,000 | `clear_all_bounded` | 98 | 11,718,060,121 → 7,784,580,956 | -3,933,479,165 (-33.568%) | 11,709,632,544 → 7,776,141,810 | -3,933,490,734 (-33.592%) |
| hash-set / retained | 100,000 | `insert_partition_boundary_probe` | 1 | 835,719 → 1,770,856 | +935,137 (+111.896%) | 749,487 → 1,684,624 | +935,137 (+124.770%) |
| hash-set / stable | 100,000 | `insert_partition_boundary_probe` | 1 | 1,072,142 → 1,930,675 | +858,533 (+80.076%) | 985,677 → 1,844,093 | +858,416 (+87.089%) |

[All 246 body-or-inner regressions against 022339](comparison/regressions.csv) retain absolute before/after values, deltas, family, placement, size and operation. [All 522 instruction rows](comparison/instructions.csv) include unchanged cases and exact operation counts. Population body costs also regress at smaller sizes: +45.29% to +48.60% at 100 entries and +4.69% to +13.71% at 10,000 entries across the two families and placements. At 100,000 entries, `iter_prefix32` regresses +10.40% retained / +4.30% stable for HashMap and +10.61% / +4.43% for HashSet. The partition-probe name identifies the frozen workload; it does not claim a split in every candidate geometry. The source-only 32-key classification establishes fitting and growing cases, not measured instruction costs or allocation traffic.

After populating 100,000 entries, each family/placement uses 28,651,264 → 10,697,216 allocated bytes (−17,954,048). Retained Wasm capacity falls from 46,465,024 to 28,639,232; stable placement’s stable capacity falls from 29,687,808 to 11,862,016 (each −17 MiB). Stable placement’s Wasm capacity remains 18,153,472, and retained placement’s stable capacity remains 65,536. Compared with layout16, geometry64 saves another 985,088 allocated bytes and 1 MiB of the affected capacity at this size.

[All 240 population metrics](comparison/population-memory.csv) contain 92 decreases, 12 increases and 136 unchanged values. [All 31,320 operation-memory rows](comparison/operation-memory.csv) contain 11,870 decreases, 1,578 increases and 17,872 unchanged values; no metric is missing, added or removed. Small-table costs still grow: at 100 entries, allocated bytes rise 36,608 → 42,752 (+6,144), allocated blocks 19 → 22, and pool-reserved bytes 16,384 → 20,480 for both families and placements. [Population memory versus layout16](selection-vs-layout16/population-memory.csv) is separate.

Store allocation figures and IC Wasm/stable capacities overlap and must not be summed. Memory records committed before/after and maximum observed message-boundary snapshots, not allocation traffic, an intra-call peak, or dirty-page work. Body includes scoped access entry/exit; inner excludes them. Both exclude Candid/host-oracle work and are not the complete billed IC call. Read workloads run inside updates with immutable Store access, not actual query execution.

The matched validator checked the frozen runner, protocol, timed fixture, catalog, PocketIC and source/build/archive receipts, complete selected catalogs, actual Wasms and worker cleanup. Production source may now contain another candidate; this report uses the archived build and measurements. Each run passes the unchanged logical oracle, including unordered Hash results.

Evidence: [candidate identity](candidate.json), [source patch](candidate.patch), [41 native passing executions](native.log), [run](run.json), [completed receipt](completed.json), [raw candidate](../../../../bench/results/2026-10-17-030005/merged/api.json.gz), [raw control](../../../../bench/results/2026-10-17-022339/merged/api.json.gz), [matched validation receipt](comparison/summary.json), [independent review](../../../2026-10-17-round3-review.md), [source-only shape classification](../../../experiments/2026-10-17-round3/hash/companion-insert-shapes.json).

Exact immutable input and output hashes:

| File | SHA-256 |
|---|---|
| [baseline.json](../baseline.json) | `80d2de8e809043d1f5960d4051063d35227a9925d8a4eb7b951661b70d9ea914` |
| [api.json.gz](../../../../bench/results/2026-10-17-022339/merged/api.json.gz) | `5af6edcd490df6e8cfcde890573e8324f98213689f72e5ebfddf1997279fd9d1` |
| [api.json.gz](../../../../bench/results/2026-10-17-030005/merged/api.json.gz) | `9dabdf393a3e68df53d0294934dc34f989d8b9bffe0bef22f7b4edf31dbb09f8` |
| [candidate.json](candidate.json) | `5df262e61d94fcb7cfaad12d7fc01c922bcd4f8b9306ca2b13b9fce9dddb4d96` |
| [summary.json](comparison/summary.json) | `e406386b2978b6831128745d001b1b4feb00c0a399257c6bd369db3820208ce6` |
| [instructions.csv](comparison/instructions.csv) | `0f865e7eeee38685ceb8fe6647b4eeed17a6c0fd2488d8b17b70d006e3ec01e4` |
| [regressions.csv](comparison/regressions.csv) | `fdd36d471d2015741fbc1098cc1c3583bc74d5b7933e68ea163f0adf61db12e1` |
| [population-memory.csv](comparison/population-memory.csv) | `5c62a37a478d117c128b521ccd7bfd3e74028ef7027d24fc6d57f9faacf201ca` |
| [operation-memory.csv](comparison/operation-memory.csv) | `4c4eb7f874bc076c82b25333eabc2238841d7107ed8791dccdc148c74105d224` |
| [summary.json](selection-vs-layout16/summary.json) | `b0d6919560966ed20a6b28350996e0dbb86666d2bb620303a52a4bad650463fd` |
