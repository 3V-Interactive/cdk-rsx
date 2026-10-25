# Hash borrowed reads: standalone exploratory screen

This read-path candidate changes no layout or schema. Against the frozen 022339 control, **270 cases improve, 186 are unchanged, and 66 regress** in both measured instruction intervals. Stable 100,000-entry HashMap `get_hit_batch32` falls from 3,561,492 to 909,234 body instructions (−74.47%); single-hit lookup falls by 31.86%. Recorded committed memory is unchanged. The candidate is provisionally shortlisted, pending combined confirmation and qualification.

Coverage is HashMap and HashSet, retained and stable, at sizes **100, 10,000 and 100,000**: 12 complete cohorts and 522 cases. Each candidate case has **one trial**, compared with the median of three control trials. Candidate repeatability is unestablished and repetition fields remain null. This is a selected screen, not the 13-family full suite.

| Interval | Improved | Unchanged | Regressed |
|---|---:|---:|---:|
| Body | 270 | 186 | 66 |
| Inner | 270 | 186 | 66 |

Representative absolute measurements follow. Values are total measured instructions for the named workload, including all bounded calls where shown; negative changes are improvements. Batch32 measures all 32 lookups, not one lookup.

| Family / placement | Size | Operation | Calls | Body control → candidate | Body change | Inner control → candidate | Inner change |
|---|---:|---|---:|---:|---:|---:|---:|
| hash-map / retained | 100,000 | `get_hit_single` | 1 | 430,708 → 422,940 | -7,768 (-1.804%) | 344,881 → 337,113 | -7,768 (-2.252%) |
| hash-map / stable | 100,000 | `get_hit_single` | 1 | 275,782 → 187,925 | -87,857 (-31.857%) | 189,733 → 101,876 | -87,857 (-46.306%) |
| hash-map / retained | 100,000 | `get_miss_single` | 1 | 349,527 → 342,132 | -7,395 (-2.116%) | 263,700 → 256,305 | -7,395 (-2.804%) |
| hash-map / stable | 100,000 | `get_miss_single` | 1 | 194,361 → 186,973 | -7,388 (-3.801%) | 108,312 → 100,924 | -7,388 (-6.821%) |
| hash-map / retained | 100,000 | `get_hit_batch32` | 1 | 6,897,893 → 6,650,002 | -247,891 (-3.594%) | 6,812,211 → 6,564,320 | -247,891 (-3.639%) |
| hash-map / stable | 100,000 | `get_hit_batch32` | 1 | 3,561,492 → 909,234 | -2,652,258 (-74.470%) | 3,475,464 → 823,206 | -2,652,258 (-76.314%) |
| hash-map / retained | 100,000 | `put_new_single` | 1 | 683,623 → 683,623 | +0 (+0.000%) | 597,849 → 597,849 | +0 (+0.000%) |
| hash-map / stable | 100,000 | `put_new_single` | 1 | 767,569 → 767,569 | +0 (+0.000%) | 681,459 → 681,459 | +0 (+0.000%) |
| hash-set / retained | 100,000 | `contains_hit_single` | 1 | 430,199 → 422,711 | -7,488 (-1.741%) | 344,372 → 336,884 | -7,488 (-2.174%) |
| hash-set / stable | 100,000 | `contains_hit_single` | 1 | 195,169 → 187,688 | -7,481 (-3.833%) | 109,120 → 101,639 | -7,481 (-6.856%) |
| hash-set / retained | 100 | `clear_all_bounded` | 1 | 2,919,586 → 2,925,202 | +5,616 (+0.192%) | 2,833,812 → 2,839,428 | +5,616 (+0.198%) |
| hash-set / stable | 100 | `clear_all_bounded` | 1 | 3,349,820 → 3,355,447 | +5,627 (+0.168%) | 3,263,710 → 3,269,337 | +5,627 (+0.172%) |
| hash-set / stable | 100,000 | `populate` | 196 | 6,440,397,691 → 6,442,999,810 | +2,602,119 (+0.040%) | 6,423,443,207 → 6,426,045,326 | +2,602,119 (+0.041%) |

The largest relative residual is HashSet retained `clear_all_bounded` at size 100: +0.1924% body and +0.1982% inner. HashMap ordinary insertion and population totals are unchanged; HashSet mutation paths have small increases. [All 66 body-or-inner regressions](comparison/regressions.csv) retain absolute before/after values, deltas, family, placement, size and operation. [All 522 instruction rows](comparison/instructions.csv) include unchanged cases and exact operation counts. These are matched changes within each collection’s frozen workload, not cross-collection speed ratios.

All [240 population-memory metrics](comparison/population-memory.csv) and [31,320 operation-memory metrics](comparison/operation-memory.csv) are unchanged. No metric is missing, added or removed. Store allocation figures and IC Wasm/stable capacities overlap and must not be summed. Memory records committed before/after and maximum observed message-boundary snapshots, not allocation traffic, an intra-call peak, or dirty-page work.

Body includes scoped access entry/exit; inner excludes them. Both exclude Candid/host-oracle work and are not the complete billed IC call. Read workloads run inside updates with immutable Store access, not actual query execution. Gains in one workload or placement do not imply the same percentage for every lookup.

The matched validator checked the frozen runner, protocol, timed fixture, catalog, PocketIC and source/build/archive receipts, complete selected catalogs, actual Wasms and worker cleanup. Production source may now contain another candidate; this report uses the archived build and measurements. Each run passes the unchanged logical oracle, including unordered Hash results.

Evidence: [candidate identity](candidate.json), [source patch](candidate.patch), [41 native passing executions](native.log), [run](run.json), [completed receipt](completed.json), [raw candidate](../../../../bench/results/2026-10-17-025816/merged/api.json.gz), [raw control](../../../../bench/results/2026-10-17-022339/merged/api.json.gz), [matched validation receipt](comparison/summary.json), [repetition fields](comparison/repetition.csv), [independent review](../../../2026-10-17-round3-review.md).

Exact immutable input and output hashes:

| File | SHA-256 |
|---|---|
| [baseline.json](../baseline.json) | `80d2de8e809043d1f5960d4051063d35227a9925d8a4eb7b951661b70d9ea914` |
| [api.json.gz](../../../../bench/results/2026-10-17-022339/merged/api.json.gz) | `5af6edcd490df6e8cfcde890573e8324f98213689f72e5ebfddf1997279fd9d1` |
| [api.json.gz](../../../../bench/results/2026-10-17-025816/merged/api.json.gz) | `2d7fbad7f3d79cbf0ec2adb1fdd2e42dffd54006eefd7bc814d6b45bfc8b32d2` |
| [candidate.json](candidate.json) | `4bb97346e03e97d8ebe17bf5fef0cffd317a33b45f03873338510c449640851f` |
| [summary.json](comparison/summary.json) | `dab13da095bd8e8d01bed501b026b8767148f354cf6f90039985de91b01b799f` |
| [instructions.csv](comparison/instructions.csv) | `ffbe923e924194e849d1aa7c1cb8be20d599f8ad1804507239fbe52d978e3600` |
| [regressions.csv](comparison/regressions.csv) | `577394fb67323c97e5b43c96a1fc04cf5d3a50041b5869f734a2322801930baf` |
| [population-memory.csv](comparison/population-memory.csv) | `aab19f88035640cf7fd2e49649ec9ff0bc5fdac5c6fb9e83afdb2f74d8698f6b` |
| [operation-memory.csv](comparison/operation-memory.csv) | `43d59e9f7bff44a2f627cc344a2005f76227fd6da8341557f11d2c600791ec61` |
