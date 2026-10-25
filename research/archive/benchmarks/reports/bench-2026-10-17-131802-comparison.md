# Packed Map edit screen: 131802

**138 improvements, 950 ties and 10 regressions in both instruction intervals**, versus accepted `80b18c3` / `114639`. This candidate adds packed fixed-value Map editing and one-descent NodeStore editing. The object-value profile successor is **not included**. Selected for combined qualification; final acceptance remains pending. The complete 1,098-case Map/Set/NodeStore catalog covers all three sizes and both placements; one candidate trial versus three control trials does not establish repeatability.

At 100k entries, cells show **control body/inner → candidate body/inner instructions**. Every row is one update; batch rows contain 32 operations.

| Operation | Retained | Stable |
|---|---:|---:|
| Map: single hit | 419,399/334,917 (unchanged) | 112,618/28,034 (unchanged) |
| Map: edit existing | 707,950/622,188 → 583,689/497,927 | 561,362/475,261 → 357,194/271,093 |
| Map: edit missing | 355,515/269,753 → 340,935/255,173 | 129,010/42,909 → 114,430/28,329 |
| Map: new put | 671,732/585,970 → 671,686/585,924 | 525,026/438,925 → 524,980/438,879 |
| Map: existing put | 670,351/584,589 → 670,305/584,543 | 523,645/437,544 → 523,599/437,498 |
| Map: replace existing | 707,903/622,141 → 664,253/578,491 | 561,315/475,214 → 517,665/431,564 |
| Map: insert32 | 2,083,509/1,997,747 (unchanged) | 2,488,981/2,402,880 (unchanged) |
| NodeStore: single hit | 420,066/335,351 (unchanged) | 113,710/28,619 (unchanged) |
| NodeStore: edit single | 675,296/589,238 → 584,038/497,980 | 696,490/610,062 → 357,614/271,186 |
| NodeStore: edit32 | 11,583,977/11,497,905 → 9,064,830/8,978,758 | 12,159,710/12,073,400 → 5,797,668/5,711,358 |

At 100k, Map existing-edit body falls **17.55% retained / 36.37% stable**; NodeStore single edit falls **13.51%/48.65%**, and edit32 **21.75%/52.32%**. Existing-edit cases also improve at 100 and 10k in both placements. Ordinary Map new/existing put saves only **46 instructions** per call. Map insert32, lookups and scans are unchanged; all **360 Set cases tie**. NodeStore population improves 0.128%/0.101% body, separately from its larger edit gains.

All ten losses are Map retain cases. Worst relative: retained10k retain32, **1,936,542/1,850,780 → 1,936,562/1,850,800**, +20 instructions (+0.001033% body/+0.001081% inner). Largest absolute: full100k retain adds **27,602** in each placement and interval across 98 bounded updates; retained body is 5,884,443,046 → 5,884,470,648 (+0.000469%). [All ten residuals](../../artifacts/2026-10-17-round8/map-packed/comparison/regressions.csv) remain available.

All **65,880 operation-memory and 360 population-memory metrics tie**. Committed snapshots exclude temporary peaks, allocation traffic and dirty pages. [33 native executions passed](../../artifacts/2026-10-17-round8/map-packed/native-execution.json); [source guards and cleanup closed](../../artifacts/2026-10-17-round8/map-packed/completed.json). Native correctness and this scalar screen do not establish derived-object performance or final combined qualification.

Reads execute inside updates, not queries. Body includes scope admission/finalization; inner excludes it. Both exclude Candid and host verification and are not whole billed-call costs. The separate retain updates are not DTS. Only the approved exact runner-description successor differs from the historical benchmark wording.

[All instructions](../../artifacts/2026-10-17-round8/map-packed/comparison/instructions.csv) · [memory](../../artifacts/2026-10-17-round8/map-packed/comparison/population-memory.csv) · [raw run](../results/2026-10-17-131802/merged/api.json.gz) · [candidate/source identity](../../artifacts/2026-10-17-round8/map-packed/candidate.json) · [patch](../../../experiments/2026-10-17-round8/map/packed-edit/candidate.patch) · [comparison provenance](../../artifacts/2026-10-17-round8/map-packed/comparison/summary.json).

Comparison SHA-256: `81c1b658c6f053b261735d9311bff41dd4ad1629ad94d8fd3810a24bf06998b7`. Map source SHA-256: `29f9808877147ddba15eab212a81243372e548cb68fd8d4ede8436751b556ff8`; the candidate identity also pins packed-leaf, NodeStore and test sources.
