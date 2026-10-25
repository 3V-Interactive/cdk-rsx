# Ordered Map/Set prefix clear: standalone exploratory screen

This shortlisted candidate substantially reduces bounded clearing. Against the accepted `041451` control, **84 cases improve, 524 are unchanged and none regress**, in both body and inner instructions. At 100,000 entries, full Map clear improves **49.16% retained / 51.38% stable** in body instructions; Set improves **55.59% / 57.46%**. All observed committed memory metrics are unchanged. Selection is provisional pending the measured final combination.

The change specializes right-leaf borrowing during bounded prefix deletion: it transfers the useful donor surplus together, subject to the remaining budget and minimum occupancy, instead of repeatedly moving one entry and rewriting both leaves. Ordinary deletion retains its single-entry repair policy. Coverage is the complete Map and Set catalogs at sizes 100 and 100,000, in both placements: **8 cohorts / 608 cases**. One candidate trial is compared with the median of three control trials; candidate repeatability remains unestablished/null.

| Interval | Improved | Unchanged | Regressed |
|---|---:|---:|---:|
| Body | 84 | 524 | 0 |
| Inner | 84 | 524 | 0 |

Absolute instructions follow. Full clear removes all entries across **98 separate bounded updates** at 100,000 entries, or one update at 100 entries. Budget/prefix32 removes 32 entries in one update; Set remove-miss32 attempts 32 absent keys in one update. These totals are not a single time-sliced update. Negative changes are improvements.

| Collection | Placement | Size | Operation | Calls | Body control → candidate (change) | Inner control → candidate (change) |
|---|---|---:|---|---:|---:|---:|
| map | retained | 100 | `clear_all_bounded1024` | 1 | 2,341,571 → 1,387,050 (-40.7641%) | 2,255,797 → 1,301,276 (-42.3141%) |
| map | stable | 100 | `clear_all_bounded1024` | 1 | 2,604,955 → 1,523,723 (-41.5067%) | 2,518,842 → 1,437,610 (-42.9258%) |
| map | retained | 100,000 | `clear_all_bounded1024` | 98 | 5,551,155,149 → 2,821,931,266 (-49.1650%) | 5,542,749,297 → 2,813,525,414 (-49.2395%) |
| map | stable | 100,000 | `clear_all_bounded1024` | 98 | 6,132,845,335 → 2,981,723,573 (-51.3811%) | 6,124,406,261 → 2,973,284,499 (-51.4519%) |
| set | retained | 100 | `clear-full-bounded` | 1 | 2,424,043 → 1,111,193 (-54.1595%) | 2,338,269 → 1,025,419 (-56.1462%) |
| set | stable | 100 | `clear-full-bounded` | 1 | 2,856,666 → 1,357,292 (-52.4869%) | 2,770,553 → 1,271,179 (-54.1182%) |
| set | retained | 100,000 | `clear-full-bounded` | 98 | 4,661,982,337 → 2,070,324,930 (-55.5913%) | 4,653,576,496 → 2,061,919,089 (-55.6917%) |
| set | stable | 100,000 | `clear-full-bounded` | 98 | 5,278,742,508 → 2,245,522,213 (-57.4610%) | 5,270,303,434 → 2,237,083,139 (-57.5530%) |
| map | retained | 100,000 | `clear_budget32` | 1 | 3,210,113 → 1,960,245 (-38.9353%) | 3,124,339 → 1,874,471 (-40.0042%) |
| map | stable | 100,000 | `clear_budget32` | 1 | 3,630,459 → 2,186,672 (-39.7687%) | 3,544,346 → 2,100,559 (-40.7349%) |
| set | retained | 100,000 | `clear-prefix-32` | 1 | 1,724,986 → 1,202,830 (-30.2702%) | 1,639,212 → 1,117,056 (-31.8541%) |
| set | stable | 100,000 | `clear-prefix-32` | 1 | 2,022,072 → 1,410,426 (-30.2485%) | 1,935,959 → 1,324,313 (-31.5940%) |
| map | retained | 100 | `clear_budget32` | 1 | 656,695 → 656,637 (-0.0088%) | 570,921 → 570,863 (-0.0102%) |
| set | retained | 100 | `clear-prefix-32` | 1 | 1,559,886 → 573,727 (-63.2199%) | 1,474,112 → 487,953 (-66.8985%) |
| map | retained | 100,000 | `remove_hit_single` | 1 | 545,377 → 545,349 (-0.0051%) | 459,603 → 459,575 (-0.0061%) |
| set | retained | 100,000 | `remove-miss-32` | 1 | 1,222,308 → 1,221,732 (-0.0471%) | 1,136,679 → 1,136,103 (-0.0507%) |
| map | stable | 100,000 | `get_hit_single` | 1 | 205,018 → 205,018 (+0.0000%) | 119,405 → 119,405 (+0.0000%) |
| map | stable | 100,000 | `insert_new_single` | 1 | 625,396 → 625,396 (+0.0000%) | 539,283 → 539,283 (+0.0000%) |

The 16 clear improvements include different tree shapes: the 100-entry Map budget32 case saves only 58 instructions, whereas the 100-entry Set prefix32 case improves by 63.22% retained. A fixed clear budget therefore does not imply a fixed speedup. The remaining **68 improvements** are small removal/take/pop/retain effects, no larger than **0.0472% body / 0.0514% inner**. They accompany the generic rebalance refactor; this screen does not isolate their compiler-level cause.

Population, insertion, ordinary lookup and scan cases are unchanged in both intervals. These results do not establish point-read, insertion or scan acceleration. [All 608 instruction rows](comparison/instructions.csv) retain every absolute value, operation, size, placement and call count; the [body-or-inner residual CSV](comparison/regressions.csv) has no data rows in this finite screen.

All **36,480 operation-memory rows** and **160 population-memory rows** are unchanged, with no unavailable, added or removed metrics. [Operation memory](comparison/operation-memory.csv) and [population memory](comparison/population-memory.csv) include IC capacities and Store counters. Overlapping allocation views must not be summed; before/after and maximum-observed message-boundary snapshots do not measure allocation traffic, transient peaks or dirty pages.

Body includes scoped access entry/finalization; inner excludes them. Both exclude Candid and host verification, and neither is a complete billed IC call. Read workloads execute inside updates with immutable Store access, not actual queries. Standalone gains are not additive with other candidates.

This report uses the already-published comparison; no benchmark or comparison was rerun to generate it. The strict receipt binds unchanged runner/protocol/fixture/catalog/runtime inputs to **414 archived source inputs**, four actual Wasms, compiler closure, eight shards and cleanup evidence. The source guard closed before restoration. [Native validation](native.log) records **54 passing executions**, including donor/budget, odd-capacity topology and variable reference-bearing payload coverage. These correctness cases do not establish IC performance for those additional payload widths. Final-combination qualification remains separate.

Evidence: [candidate patch](candidate.patch), [candidate identity](candidate.json), [completed receipt](completed.json), [raw candidate](../../../../bench/results/2026-10-17-045029/merged/api.json.gz), [raw control](../../../../bench/results/2026-10-17-041451/merged/api.json.gz), [matched receipt](comparison/summary.json), [repetition fields](comparison/repetition.csv), [independent review](../../../2026-10-17-round5-review.md).

Exact immutable input and output hashes:

| File | SHA-256 |
|---|---|
| [baseline.json](../baseline.json) | `8003f39865cafd2ae2f45aeee2846f538bee6fc6f199a70e5b74e3dcec5a260f` |
| [api.json.gz](../../../../bench/results/2026-10-17-041451/merged/api.json.gz) | `f8f708c6f8cffeb11e4f711f2158a68cc119b31a8c576c08aa2b670728e6abc1` |
| [api.json.gz](../../../../bench/results/2026-10-17-045029/merged/api.json.gz) | `8c821346c8f0c2f8a84ac045c45f27a076f0d16515b61e790a5ce4edc5aca890` |
| [candidate.json](candidate.json) | `b38ca42dfde6bae99f96096df0ba064433d7e7d85bc01578a8c6ccba3908d209` |
| [summary.json](comparison/summary.json) | `11b46274f16c80d224e7dd2f04dbf0f2a8b509a45d3f3e4be16f4fad878acfee` |
| [instructions.csv](comparison/instructions.csv) | `ff7cde45a8414923eb6d1dc9ce3f09cc78641363e61b3d933021e1c73f85ffe0` |
| [regressions.csv](comparison/regressions.csv) | `524919e0a250056a0f6b907077ec670356ed5d89ed18b9aaa4ec903e2f0ebc98` |
| [population-memory.csv](comparison/population-memory.csv) | `1e2ab1fe18f90344e78724e6b6e1637b95daf0e6c29992e2c931ca58441a642d` |
| [operation-memory.csv](comparison/operation-memory.csv) | `6af38ca6129798c114cfd44ccec28667c1e1f0d42b4f46e284b463bfc95170ff` |
| [native.log](native.log) | `ea4fdd9569373141da50f7dd0d1974938fce47cace9e84a0e99469102aa8ca50` |
