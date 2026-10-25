# Adaptive Hash layout: standalone exploratory screen

The adaptive layout reduces large-table memory and population/clear costs, but makes several insertion paths substantially slower. Against the frozen 022339 control, **345 cases improve, 40 are unchanged, and 137 regress** in both body and inner instructions. The 100,000-entry retained HashMap boundary-insert case grows from 836,335 to 2,145,036 body instructions (+156.48%). This screen is a tradeoff evaluation, not acceptance or combined qualification.

Coverage is HashMap and HashSet, retained and stable, at sizes **100, 10,000 and 100,000**: 12 complete cohorts and 522 cases. Each candidate case has **one trial**, compared with the median of three control trials. Candidate repeatability is unestablished and its repetition fields remain null. This is a selected screen, not the 13-family full suite.

| Interval | Improved | Unchanged | Regressed |
|---|---:|---:|---:|
| Body | 345 | 40 | 137 |
| Inner | 345 | 40 | 137 |

Representative gains and regressions are below. Values are total measured instructions for the workload, including all bounded calls when listed; negative changes are improvements.

| Family / placement | Size | Operation | Calls | Body control → candidate | Body change | Inner control → candidate | Inner change |
|---|---:|---|---:|---:|---:|---:|---:|
| hash-map / retained | 100,000 | `get_hit_single` | 1 | 430,708 → 430,044 | -664 (-0.154%) | 344,881 → 344,217 | -664 (-0.193%) |
| hash-map / stable | 100,000 | `get_hit_single` | 1 | 275,782 → 274,014 | -1,768 (-0.641%) | 189,733 → 187,965 | -1,768 (-0.932%) |
| hash-map / retained | 100,000 | `insert_new_single` | 1 | 684,337 → 1,193,454 | +509,117 (+74.396%) | 598,563 → 1,107,354 | +508,791 (+85.002%) |
| hash-map / stable | 100,000 | `insert_new_single` | 1 | 768,058 → 1,192,322 | +424,264 (+55.239%) | 682,062 → 1,105,989 | +423,927 (+62.154%) |
| hash-map / retained | 100,000 | `insert_partition_boundary_probe` | 1 | 836,335 → 2,145,036 | +1,308,701 (+156.480%) | 750,103 → 2,058,804 | +1,308,701 (+174.470%) |
| hash-map / stable | 100,000 | `insert_partition_boundary_probe` | 1 | 1,072,758 → 2,216,344 | +1,143,586 (+106.602%) | 986,293 → 2,129,879 | +1,143,586 (+115.948%) |
| hash-map / retained | 100,000 | `populate` | 196 | 6,365,218,451 → 5,398,003,512 | -967,214,939 (-15.195%) | 6,348,315,732 → 5,381,098,528 | -967,217,204 (-15.236%) |
| hash-map / stable | 100,000 | `populate` | 196 | 6,505,172,411 → 5,448,150,524 | -1,057,021,887 (-16.249%) | 6,488,199,098 → 5,431,170,599 | -1,057,028,499 (-16.292%) |
| hash-map / retained | 100,000 | `clear_all_bounded` | 98 | 11,091,309,709 → 7,640,046,892 | -3,451,262,817 (-31.117%) | 11,082,903,868 → 7,631,641,051 | -3,451,262,817 (-31.140%) |
| hash-map / stable | 100,000 | `clear_all_bounded` | 98 | 11,718,060,121 → 8,043,897,242 | -3,674,162,879 (-31.355%) | 11,709,632,544 → 8,035,469,665 | -3,674,162,879 (-31.377%) |
| hash-set / retained | 100,000 | `insert_new_single` | 1 | 683,730 → 1,192,819 | +509,089 (+74.458%) | 597,956 → 1,106,719 | +508,763 (+85.084%) |
| hash-set / stable | 100,000 | `insert_new_single` | 1 | 767,451 → 1,191,687 | +424,236 (+55.279%) | 681,455 → 1,105,354 | +423,899 (+62.205%) |
| hash-set / retained | 100,000 | `insert_partition_boundary_probe` | 1 | 835,719 → 2,144,392 | +1,308,673 (+156.592%) | 749,487 → 2,058,160 | +1,308,673 (+174.609%) |
| hash-set / stable | 100,000 | `insert_partition_boundary_probe` | 1 | 1,072,142 → 2,215,700 | +1,143,558 (+106.661%) | 985,677 → 2,129,235 | +1,143,558 (+116.018%) |
| hash-map / retained | 10,000 | `new_empty` | 1 | 733,497 → 242,277 | -491,220 (-66.970%) | 646,222 → 155,002 | -491,220 (-76.014%) |

| hash-map / retained | 100,000 | `put_new_single` | 1 | 683,623 → 1,192,740 | +509,117 (+74.473%) | 597,849 → 1,106,640 | +508,791 (+85.104%) |
| hash-map / stable | 100,000 | `put_new_single` | 1 | 767,569 → 1,191,822 | +424,253 (+55.272%) | 681,459 → 1,105,386 | +423,927 (+62.209%) |

Ordinary `put_new_single` also regresses: this tradeoff is not limited to the partition-boundary probe.

[All 137 body-or-inner regressions](comparison/regressions.csv) retain absolute before/after values, deltas, family, placement, size and operation. [All 522 instruction rows](comparison/instructions.csv) include unchanged cases and exact operation counts. These are matched changes within each collection’s frozen workload, not cross-collection speed ratios.

After populating 100,000 entries, allocated bytes decrease by 16,968,960 and the affected IC memory capacity decreases by 16 MiB. Exact bytes follow:

| Family / placement | Allocated bytes control → candidate | Private slot bytes control → candidate | Wasm capacity control → candidate | Stable capacity control → candidate |
|---|---:|---:|---:|---:|
| hash-map / retained | 28,651,264 → 11,682,304 | 27,476,272 → 10,847,440 | 46,465,024 → 29,687,808 | 65,536 → 65,536 |
| hash-map / stable | 28,651,264 → 11,682,304 | 27,476,272 → 10,847,440 | 18,153,472 → 18,153,472 | 29,687,808 → 12,910,592 |
| hash-set / retained | 28,651,264 → 11,682,304 | 27,476,272 → 10,847,440 | 46,465,024 → 29,687,808 | 65,536 → 65,536 |
| hash-set / stable | 28,651,264 → 11,682,304 | 27,476,272 → 10,847,440 | 18,153,472 → 18,153,472 | 29,687,808 → 12,910,592 |

The small-table tradeoff goes the other way: at 100 entries, both families and placements use 36,608 → 41,216 allocated bytes (+4,608), 19 → 22 allocated blocks, and 16,384 → 20,480 pool-reserved bytes (+4,096). [All 240 population metrics](comparison/population-memory.csv) contain 84 decreases, 12 increases and 144 unchanged values. [All 31,320 operation-memory rows](comparison/operation-memory.csv) contain 10,842 decreases, 1,578 increases and 18,900 unchanged values; no metric is missing or added. [Every changed memory row](comparison/memory-changes.csv) remains available.

Store allocation figures and IC Wasm/stable capacities overlap and must not be summed. Memory records committed before/after and maximum observed message-boundary snapshots, not allocation traffic, an intra-call peak, or dirty-page work. Body includes scoped access entry/exit; inner excludes them. Both exclude Candid/host-oracle work and are not the complete billed IC call. Read workloads run inside updates with immutable Store access, not actual query execution.

The matched validator checked the frozen runner, protocol, timed fixture, catalog, PocketIC and source/build/archive receipts, complete selected catalogs, actual Wasms and worker cleanup. Production source may now contain another candidate; this report uses the archived build and measurements. Each run passes the unchanged logical oracle, including unordered Hash results.

Evidence: [candidate identity](candidate.json), [source patch](candidate.patch), [41 native passing executions](native.log), [run](run.json), [completed receipt](completed.json), [raw candidate](../../../../bench/results/2026-10-17-025616/merged/api.json.gz), [raw control](../../../../bench/results/2026-10-17-022339/merged/api.json.gz), [matched validation receipt](comparison/summary.json), [repetition fields](comparison/repetition.csv), [independent review](../../../2026-10-17-round3-review.md).

Exact immutable input and output hashes:

| File | SHA-256 |
|---|---|
| [baseline.json](../baseline.json) | `80d2de8e809043d1f5960d4051063d35227a9925d8a4eb7b951661b70d9ea914` |
| [api.json.gz](../../../../bench/results/2026-10-17-022339/merged/api.json.gz) | `5af6edcd490df6e8cfcde890573e8324f98213689f72e5ebfddf1997279fd9d1` |
| [api.json.gz](../../../../bench/results/2026-10-17-025616/merged/api.json.gz) | `a9c00bff0c0347d9fa55d65c5eae2063e8e129e00814081c434cc6259a7c23a0` |
| [candidate.json](candidate.json) | `39bc26f0816ea84da808e330530dbe36a98a7ea084fef7a8f5b2ebef71441c32` |
| [summary.json](comparison/summary.json) | `8589d22b76dbef186eefff6d72a68f00b89e0b80784da7665d6e9070b8f11221` |
| [instructions.csv](comparison/instructions.csv) | `edb4301a791597a335b68db0fb80751d409dfe7851bff3b117b5cbfa9901af76` |
| [regressions.csv](comparison/regressions.csv) | `52c694bdf72bbf5a8b9fb29419768723ffcc0a1695a8134427fffbeba366bd57` |
| [population-memory.csv](comparison/population-memory.csv) | `a3857242dd9dcd5c89395bf76b362bc19f2f7a355299ae45560ce4607130737f` |
| [operation-memory.csv](comparison/operation-memory.csv) | `667fa140ff1dd6e0cb41fa5e6cb2b3af807643cf8abb93ccfad6014dc267049f` |
