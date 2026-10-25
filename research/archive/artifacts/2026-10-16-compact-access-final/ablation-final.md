# Six-stage Map point ablation

Final reserve improves all **104 placement/case rows** against the old baseline, in both body and inner instruction intervals. This statement covers the completed Map point experiment; the full API matrix and application qualification are separate. Earlier [four-stage ablation](../2026-10-16-compact-access/ablation.md) remains unchanged.

There are **1,872 verified measured calls**: six frozen stages × two placements × 52 cases × 3 trials. Every call starts from a restored, fully verified 100,000-entry map. Runner, PocketIC 16 binary, key trace, logical requests/results, checked neighbors and resulting lengths match. Counters and committed memory repeat exactly across each stage’s three trials. Body includes root scope; inner includes service/collection work. Candid, host snapshots and verification are excluded. These are not whole IC-call totals.

## Median point costs

Insert/hit medians cover eight positions; misses cover four. Values are body / inner instructions. The separate historical split candidate does not enter these medians.

| Stage | Placement | One insert | Hit | Miss |
|---|---|---:|---:|---:|
| Old baseline | retained | 1,039,549.5 / 942,085.5 | 664,611.5 / 570,925.5 | 656,970.5 / 563,284.5 |
| Old baseline | stable | 1,034,049 / 936,218 | 706,449.5 / 612,434.5 | 624,026.5 / 530,011.5 |
| Rejected prefix | retained | 928,954.5 / 673,818.5 | 690,334 / 438,214 | 609,014.5 / 356,894.5 |
| Rejected prefix | stable | 1,093,883 / 838,273 | 856,986 / 604,430 | 775,718.5 / 523,162.5 |
| Corrected 512 B | retained | 735,965.5 / 640,788.5 | 455,490.5 / 363,349.5 | 446,992.5 / 354,851.5 |
| Corrected 512 B | stable | 854,566 / 758,914 | 579,843 / 487,265 | 533,697.5 / 441,119.5 |
| Rejected 4 KiB | retained | 769,015 / 673,838 | 493,190 / 401,049 | 449,058.5 / 356,917.5 |
| Rejected 4 KiB | stable | 853,944.5 / 758,292.5 | 617,023 / 524,445 | 535,763.5 / 443,185.5 |
| Fanout only | retained | 729,556.5 / 634,379.5 | 444,157 / 352,016 | 361,865 / 269,724 |
| Fanout only | stable | 821,891.5 / 726,504.5 | 541,966.5 / 449,367.5 | 457,809 / 365,210 |
| Final reserve | retained | 605,883 / 510,706 | 370,081.5 / 277,940.5 | 364,623 / 272,482 |
| Final reserve | stable | 698,218 / 602,831 | 463,196.5 / 370,597.5 | 458,151 / 365,552 |

## Tail, split candidate and batches

| Stage | Placement | Tail body | Tail Δblocks / bytes | Split-candidate body | Candidate Δblocks / bytes |
|---|---|---:|---:|---:|---:|
| Old baseline | retained | 1,104,904 | 0 / 0 | 1,675,532 | 2 / 1,280 |
| Old baseline | stable | 1,029,239 | 0 / 0 | 1,756,674 | 2 / 1,280 |
| Rejected prefix | retained | 1,658,056 | 0 / 256 | 1,395,971 | 2 / 1,280 |
| Rejected prefix | stable | 1,899,235 | 0 / 256 | 1,797,224 | 2 / 1,280 |
| Corrected 512 B | retained | 1,498,212 | 0 / 256 | 1,556,127 | 2 / 1,280 |
| Corrected 512 B | stable | 1,819,392 | 0 / 256 | 1,717,381 | 2 / 1,280 |
| Rejected 4 KiB | retained | 1,498,212 | 0 / 256 | 1,556,127 | 2 / 1,280 |
| Rejected 4 KiB | stable | 1,659,392 | 0 / 256 | 1,717,381 | 2 / 1,280 |
| Fanout only | retained | 1,254,021 | 0 / 256 | 1,518,191 | 2 / 1,280 |
| Fanout only | stable | 1,581,899 | 0 / 256 | 1,772,196 | 2 / 1,280 |
| Final reserve | retained | 641,960 | 0 / 0 | 1,117,617 | 2 / 1,536 |
| Final reserve | stable | 734,295 | 0 / 0 | 1,291,622 | 2 / 1,536 |

Tail inserts one missing key beyond baseline rank 99,999. Key 651/rank 325 is a historically selected split candidate, not an instrumented assertion about the current tree. Allocation deltas are **net committed** values, not allocation/free traffic or transient peaks.

| Stage | Placement | Neighbor 32 body / inner | Scatter 32 body / inner | Append 32 body / inner |
|---|---|---:|---:|---:|
| Old baseline | retained | 6,595,507 / 6,497,348 | 15,304,900 / 15,199,792 | 5,886,256 / 5,788,803 |
| Old baseline | stable | 6,914,622 / 6,816,096 | 15,616,428 / 15,511,199 | 5,967,056 / 5,869,225 |
| Rejected prefix | retained | 4,282,606 / 4,026,658 | 11,959,968 / 11,698,146 | 3,716,543 / 3,461,418 |
| Rejected prefix | stable | 4,673,159 / 4,416,888 | 12,547,004 / 12,284,799 | 4,075,479 / 3,819,880 |
| Corrected 512 B | retained | 4,282,873 / 4,186,884 | 13,080,528 / 12,978,665 | 3,716,927 / 3,621,761 |
| Corrected 512 B | stable | 4,433,427 / 4,337,114 | 13,347,565 / 13,245,318 | 4,155,864 / 4,060,223 |
| Rejected 4 KiB | retained | 4,122,873 / 4,026,884 | 12,840,528 / 12,738,665 | 3,716,927 / 3,621,761 |
| Rejected 4 KiB | stable | 4,433,427 / 4,337,114 | 13,027,565 / 12,925,318 | 3,995,864 / 3,900,223 |
| Fanout only | retained | 4,208,964 / 4,112,978 | 13,024,271 / 12,923,201 | 3,437,466 / 3,342,300 |
| Fanout only | stable | 4,640,486 / 4,544,290 | 13,367,953 / 13,266,673 | 4,110,504 / 4,015,128 |
| Final reserve | retained | 3,733,920 / 3,638,754 | 12,182,927 / 12,081,910 | 3,467,989 / 3,372,823 |
| Final reserve | stable | 4,255,583 / 4,160,207 | 12,606,873 / 12,505,646 | 3,985,327 / 3,889,951 |

Each batch is **32 inserts in one call**. The total is not a standalone single-insert cost.

## Every measured row, including regressions

Counts cover all 104 placement/case rows. “Parent” follows the actual experiment branch: fanout starts from 512 B, bypassing rejected 4 KiB. Counts are improved / regressed / unchanged body rows. JSON also records inner counts and every case median.

| Stage | Against baseline | Parent stage | Against parent |
|---|---:|---|---:|
| Old baseline | 0 / 0 / 104 | Old baseline | 0 / 0 / 104 |
| Rejected prefix | 56 / 48 / 0 | Old baseline | 56 / 48 / 0 |
| Corrected 512 B | 101 / 3 / 0 | Rejected prefix | 94 / 10 / 0 |
| Rejected 4 KiB | 101 / 3 / 0 | Corrected 512 B | 17 / 15 / 72 |
| Fanout only | 101 / 3 / 0 | Corrected 512 B | 83 / 21 / 0 |
| Final reserve | 104 / 0 / 0 | Fanout only | 49 / 29 / 26 |

The 4 KiB alternative is mixed: 17 rows improve, 15 regress and 72 are identical against 512 B. It was not selected as the next base; it is not universally slower. Final reserve also trades performance within the newer layouts: 49 rows improve, 29 regress and 26 stay identical against fanout-only, while all 104 still beat the old baseline. These are case counts, not an aggregate application speedup.

## Committed memory after 100,000-entry population

| Stage | Placement | Allocated bytes | Blocks | Wasm capacity | Stable capacity |
|---|---|---:|---:|---:|---:|
| Old baseline | retained | 6,890,496 | 9,176 | 24,248,320 | 65,536 |
| Old baseline | stable | 6,890,496 | 9,176 | 17,891,328 | 7,471,104 |
| Rejected prefix | retained | 6,739,968 | 9,176 | 24,707,072 | 65,536 |
| Rejected prefix | stable | 6,739,968 | 9,176 | 18,415,616 | 7,929,856 |
| Corrected 512 B | retained | 6,739,968 | 9,176 | 24,707,072 | 65,536 |
| Corrected 512 B | stable | 6,739,968 | 9,176 | 18,415,616 | 7,929,856 |
| Rejected 4 KiB | retained | 6,739,968 | 9,176 | 24,707,072 | 65,536 |
| Rejected 4 KiB | stable | 6,739,968 | 9,176 | 18,415,616 | 7,929,856 |
| Fanout only | retained | 6,742,016 | 9,025 | 24,707,072 | 65,536 |
| Fanout only | stable | 6,742,016 | 9,025 | 18,415,616 | 7,929,856 |
| Final reserve | retained | 7,108,864 | 9,025 | 24,707,072 | 65,536 |
| Final reserve | stable | 7,108,864 | 9,025 | 18,415,616 | 7,929,856 |

Final reserve adds **366,848 allocated bytes** versus fanout-only and 218,368 versus the old baseline. Its Wasm/stable capacities are unchanged from fanout-only. Store allocation, reserved bytes and IC capacities overlap and must not be summed; dirty pages, temporary peaks and cycle charges are not measured.

## Exact source lineage

All six source archives were verified against their complete manifests. The [JSON](ablation-final.json) lists every changed/added file with before/after SHA-256 values, every archived input manifest, all 104 case medians per stage, and raw artifact hashes. The [CSV](ablation-final.csv) includes every displayed metric plus inner tail/split costs and more committed counters.

| Transition | Changed/added files | Implementation difference |
|---|---:|---|
| Baseline → rejected prefix | 17 | Seven runtime source files: Map, navigation, slots; Store storage, directory, placement and pool. Also Map slot tests and nine benchmark runner/tool files. Compact Store authority, direct access paths and narrow fixed-slot Map writes were initially paired with a 16 KiB header and metadata before the first arena. |
| Rejected prefix → 512 B | 1 | `storage.rs`: header 16 KiB → 512 B; move first data arena beside compact authority and move buddy tables after that arena; update inverse address mapping and layout assertions/tests. |
| 512 B → rejected 4 KiB | 1 | `storage.rs`: only `const HEADER: u64 = 512` changes to 4096. |
| 512 B → fanout-only | 2 | `map.rs` plus new `map/tests.rs`: fixed-key branch fanout limit increases 32 → 128 within the compiled byte budget; variable-key branches remain capped 32, leaves remain capped 32; Map schema marker increments. Ordinary checked allocations are retained. |
| Fanout-only → final reserve | 2 | `map.rs` plus `tests/map_slots.rs`: small fixed payloads reserve full leaf capacity (compact roots reserve their compact capacity); larger payloads still grow on demand. Reuse index capacity during writes; add a cross-placement split-leaf reserve test. |

The rejected prefix’s full API run [224417](../../../bench-2026-10-16-224417.md) regressed 1,537 of 2,004 rows. It remains rejected diagnostic evidence and must not be presented as the final result. The final full matrix is recorded separately under [230515](../../../bench/results/2026-10-16-230515/).

Raw point evidence: [baseline](../2026-10-16-compact-access/points-baseline-final/), [prefix](../2026-10-16-compact-access/points-candidate/), [512B](../2026-10-16-compact-access-geometry/points-candidate/), [4KiB](../2026-10-16-compact-access-geometry-4k/points-candidate/), [fanout](../2026-10-16-compact-access-fanout/points-candidate/), [reserve](points-candidate/). No earlier result or source archive was overwritten.
