# Rejected packed+object Map combination: 140222

**Root rejected the automatic Map object-value profile, both alone and combined with packed editing.** Record16 point regressions remain despite better scans and smaller allocations. [Packed Map editing alone remains selected](bench-2026-10-17-131802-comparison.md); these combined results do not replace that independent decision.

The ordinary scalar screen has **198 improvements, 890 ties and ten regressions in both intervals**, against accepted `80b18c3` / `114639`. It covers all 1,098 Map/Set/NodeStore cases at 100/10k/100k and both placements. One candidate trial versus three controls does not establish repeatability. At 100k, cells show **control body/inner → combined body/inner instructions**; each row is one update, edit32 contains 32 edits.

| Scalar operation | Retained | Stable |
|---|---:|---:|
| Map: single hit | 419,399/334,917 (unchanged) | 112,618/28,034 (unchanged) |
| Map: new put | 671,732/585,970 → 671,417/585,655 | 525,026/438,925 → 524,711/438,610 |
| Map: edit existing | 707,950/622,188 → 583,689/497,927 | 561,362/475,261 → 357,194/271,093 |
| Map: replace existing | 707,903/622,141 → 664,253/578,491 | 561,315/475,214 → 517,665/431,564 |
| NodeStore: edit32 | 11,583,977/11,497,905 → 9,064,830/8,978,758 | 12,159,710/12,073,400 → 5,797,668/5,711,358 |

The ten scalar losses are retain cases: worst relative is retained10k retain32, **+20 instructions** (+0.001033% body/+0.001081% inner); largest absolute is full100k retain, **+27,602** in both placements and intervals across 98 updates. [Every scalar residual](../../artifacts/2026-10-17-round8/map-combined/comparison/regressions.csv) is retained. All **65,880 operation-memory and 360 population-memory metrics tie**; all 360 Set cases tie.

The separate [derived-record companion](../../artifacts/2026-10-17-round8/map-records-combined/comparison.md) measures 72 scenarios with three repetitions per side, 432 calls total: 66 improve and six regress in both intervals. It covers Record8/Record16, Map/NodeStore, 100/100k keys and both placements. All six losses occur at **100k with Record16**:

| Record16 operation | Placement | Control → combined body | Control → combined inner | Body change |
|---|---|---:|---:|---:|
| Map edit | retained | 549,981 → 581,914 | 464,755 → 496,688 | +5.81% |
| Map get | retained | 338,000 → 417,631 | 253,671 → 333,302 | +23.56% |
| Map replace | retained | 549,994 → 662,543 | 464,768 → 577,317 | +20.46% |
| NodeStore edit | retained | 551,648 → 582,132 | 466,422 → 496,906 | +5.53% |
| NodeStore get | retained | 338,169 → 417,800 | 253,840 → 333,471 | +23.55% |
| Map replace | stable | 403,300 → 515,909 | 317,713 → 430,322 | +27.92% |

Packed editing reduces the object-only edit penalties, but retained Record16 get still costs **+23.55–23.56% body**, and Map replace **+20.46% retained/+27.92% stable**. Record iteration and prefix32 improve. At 100k, record allocated bytes fall **13,218,048 → 10,018,560** for Record8 and **19,617,024 → 13,218,048** for Record16 in both families/placements, including identical inactive collections. These record-layout savings are separate from unchanged scalar memory. Committed snapshots do not measure transient peaks or allocation traffic.

[100 native executions passed](../../artifacts/2026-10-17-round8/map-combined/native-execution.json); [ordinary source/runtime guards and cleanup closed](../../artifacts/2026-10-17-round8/map-combined/completed.json). Both fixtures time reads inside updates, not queries. Body includes scope entry/finalization; inner excludes it. Setup, Candid and independent verification are excluded; these are not whole billed-call costs. Record mutations are restored outside timing. The 98 retain updates are separate calls, not DTS. Gains from independent screens are not added together.

[Scalar instructions](../../artifacts/2026-10-17-round8/map-combined/comparison/instructions.csv) · [scalar memory](../../artifacts/2026-10-17-round8/map-combined/comparison/population-memory.csv) · [raw run](../results/2026-10-17-140222/merged/api.json.gz) · [combined source identity](../../artifacts/2026-10-17-round8/map-combined/candidate.json) · [scalar provenance](../../artifacts/2026-10-17-round8/map-combined/comparison/summary.json) · [all record measurements](../../artifacts/2026-10-17-round8/map-records-combined/comparison.json) · [object-only result](bench-2026-10-17-135730-comparison.md).

Scalar comparison SHA-256: `7f0b96900d8cdd81c9f7314dd3ad349ac71d4061151f98456bdb5b5deeb05fc7`; record comparison SHA-256: `1be73bd10995de7a4d250ac9af579a0c2535767e2a0187cab05e94b5d7d6505a`.
