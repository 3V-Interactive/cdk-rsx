# Object-only Map profile: 135730

**The scalar control screen improves 150 cases, ties 948 and regresses none in both intervals. The separate record companion has material point-operation regressions.** Root rejected the automatic object-value profile after the separate [packed+object comparison](bench-2026-10-17-140222-comparison.md); neither dataset below measures that combination.

The ordinary screen compares accepted `80b18c3` / `114639` with the object-value profile alone: 1,098 Map/Set/NodeStore cases, 100/10k/100k entries, both placements, one candidate trial versus three control trials. This does not establish candidate repeatability. At 100k, cells show **control body/inner → candidate body/inner instructions**; each row is one update except the population total.

| Scalar operation | Retained | Stable |
|---|---:|---:|
| Map: single hit | 419,399/334,917 (unchanged) | 112,618/28,034 (unchanged) |
| Map: new put | 671,732/585,970 → 671,463/585,701 | 525,026/438,925 → 524,757/438,656 |
| Map: edit existing | 707,950/622,188 → 707,681/621,919 | 561,362/475,261 → 561,093/474,992 |
| Map: insert32 | 2,083,509/1,997,747 → 2,074,901/1,989,139 | 2,488,981/2,402,880 → 2,480,373/2,394,272 |
| NodeStore: edit single | 675,296/589,238 → 674,979/588,921 | 696,490/610,062 → 696,173/609,745 |
| NodeStore: populate (196 updates) | 2,810,028,512/2,793,206,292 → 2,778,328,504/2,761,506,284 | 3,568,430,568/3,551,553,106 → 3,536,730,560/3,519,853,098 |

At 100k, scalar Map put/edit saves 269 instructions; NodeStore edit saves 317. Map/NodeStore single-get and full-iteration controls tie; all 360 Set cases tie. All **65,880 operation-memory and 360 population-memory metrics tie**. [98 native executions passed](../../artifacts/2026-10-17-round8/map-object/native-execution.json).

The [separate record report](../../artifacts/2026-10-17-round8/map-records/comparison.md) and [complete measurements](../../artifacts/2026-10-17-round8/map-records/comparison.json) compare fresh baseline and object-only canisters with identical derived `Record8`/`Record16` fixtures. They cover Map and NodeStore, 100/100k keys and both placements: 72 scenario medians from three repetitions on each side, 432 measured calls total. These are 8/16-byte object layouts without a fixed wire layout. All eight body-or-inner regressions occur at **100k with Record16**:

| Record16 operation | Placement | Control → object body | Control → object inner | Body change |
|---|---|---:|---:|---:|
| Map edit | retained | 549,981 → 690,393 | 464,755 → 605,167 | +25.53% |
| Map get | retained | 338,000 → 417,631 | 253,671 → 333,302 | +23.56% |
| Map replace | retained | 549,994 → 690,406 | 464,768 → 605,180 | +25.53% |
| NodeStore edit | retained | 551,648 → 673,157 | 466,422 → 587,931 | +22.03% |
| NodeStore get | retained | 338,169 → 417,800 | 253,840 → 333,471 | +23.55% |
| Map edit | stable | 403,287 → 543,759 | 317,700 → 458,172 | +34.83% |
| Map replace | stable | 403,300 → 543,772 | 317,713 → 458,185 | +34.83% |
| NodeStore edit | stable | 572,802 → 694,371 | 487,226 → 608,795 | +21.22% |

The other 64 record scenarios improve. At 100k, full record iteration improves approximately **18.56–31.12% body** across widths, families and placements; all prefix32 scenarios improve. Committed allocated bytes at 100k fall **13,218,048 → 10,018,560** for Record8 and **19,617,024 → 13,218,048** for Record16, in both families and placements. These totals include the same three inactive empty collections; they are separate from the scalar screen’s unchanged memory. Neither committed snapshots nor backing capacities measure transient peaks or allocation traffic.

Both fixtures time reads inside updates using immutable access, not query execution. Body includes scope entry/finalization; inner brackets the collection work. Candid, setup and independent verification are excluded; these are not whole billed-call costs. Record mutations are restored outside timing between repetitions. This companion does not establish arbitrary key/variable-value performance or upgrade correctness. The subsequently measured packed+object combination also remains rejected; packed editing alone stays selected.

[Scalar instructions](../../artifacts/2026-10-17-round8/map-object/comparison/instructions.csv) · [scalar memory](../../artifacts/2026-10-17-round8/map-object/comparison/population-memory.csv) · [raw run](../results/2026-10-17-135730/merged/api.json.gz) · [source identity](../../artifacts/2026-10-17-round8/map-object/candidate.json) · [completed guards](../../artifacts/2026-10-17-round8/map-object/completed.json) · [scalar comparison](../../artifacts/2026-10-17-round8/map-object/comparison/summary.json) · [record methodology](../../../experiments/2026-10-17-round8/map/record-companion/README.md).

Scalar comparison SHA-256: `deb2c67669b17889b59a86b72888155d0a8edb5ea48c675ecac226aeaa1d9dcc`; record comparison SHA-256: `3c31001eb3eb4472ced89e9787838654553f8f1057ab2a306e4c1716efac60cb`.
