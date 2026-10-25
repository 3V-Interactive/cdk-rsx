# Compact-access diagnostic ablation

These are four **historical diagnostic stages**, before the subsequent Map fanout and reserve experiments. The initial compact-prefix layout is rejected. The 512-byte corrected geometry was selected as the next experimental base; this document does not designate a final accepted Map or qualify later source changes.

Each stage has two ordinary wasm64 canisters, retained and stable, with 52 cases × 3 trials per placement: **1,248 measured calls** altogether. Each call restores the same fully verified 100,000-entry spaced-key snapshot. All measured counters, outputs and committed memory snapshots repeat exactly across the three trials. The runner, PocketIC 16 binary, key trace, requests and expected logical results match across all eight cohorts.

Body includes root scope; inner includes service/collection work. Both exclude Candid and host snapshot/verification work. The tables show instruction counts. Point medians aggregate 8 ordinary insertion positions, 8 hit positions, and 4 miss positions. The separate historical split candidate does not enter those distributions.

## Point medians

| Stage | Placement | Insert body / inner | Hit body / inner | Miss body / inner |
|---|---|---:|---:|---:|
| Old baseline | retained | 1,039,549.5 / 942,085.5 | 664,611.5 / 570,925.5 | 656,970.5 / 563,284.5 |
| Old baseline | stable | 1,034,049 / 936,218 | 706,449.5 / 612,434.5 | 624,026.5 / 530,011.5 |
| Initial compact prefix | retained | 928,954.5 / 673,818.5 | 690,334 / 438,214 | 609,014.5 / 356,894.5 |
| Initial compact prefix | stable | 1,093,883 / 838,273 | 856,986 / 604,430 | 775,718.5 / 523,162.5 |
| Corrected 512 B | retained | 735,965.5 / 640,788.5 | 455,490.5 / 363,349.5 | 446,992.5 / 354,851.5 |
| Corrected 512 B | stable | 854,566 / 758,914 | 579,843 / 487,265 | 533,697.5 / 441,119.5 |
| Corrected 4 KiB | retained | 769,015 / 673,838 | 493,190 / 401,049 | 449,058.5 / 356,917.5 |
| Corrected 4 KiB | stable | 853,944.5 / 758,292.5 | 617,023 / 524,445 | 535,763.5 / 443,185.5 |

## Allocation-sensitive probes and batches

| Stage | Placement | Tail 99999 body | Tail Δblocks / bytes | Historical split-candidate body | Candidate Δblocks / bytes |
|---|---|---:|---:|---:|---:|
| Old baseline | retained | 1,104,904 | 0 / 0 | 1,675,532 | 2 / 1,280 |
| Old baseline | stable | 1,029,239 | 0 / 0 | 1,756,674 | 2 / 1,280 |
| Initial compact prefix | retained | 1,658,056 | 0 / 256 | 1,395,971 | 2 / 1,280 |
| Initial compact prefix | stable | 1,899,235 | 0 / 256 | 1,797,224 | 2 / 1,280 |
| Corrected 512 B | retained | 1,498,212 | 0 / 256 | 1,556,127 | 2 / 1,280 |
| Corrected 512 B | stable | 1,819,392 | 0 / 256 | 1,717,381 | 2 / 1,280 |
| Corrected 4 KiB | retained | 1,498,212 | 0 / 256 | 1,556,127 | 2 / 1,280 |
| Corrected 4 KiB | stable | 1,659,392 | 0 / 256 | 1,717,381 | 2 / 1,280 |

Tail 99999 means inserting the missing key immediately after the final baseline key. Its committed block count stays unchanged, but allocated bytes grow by 256 in all three candidate stages; the old baseline grows neither counter. Net block counts do **not** establish whether blocks were allocated and freed during execution. Key 651/rank 325 is only a historical split candidate: it adds two committed blocks here, without instrumenting or claiming an exact current tree shape.

| Stage | Placement | Neighbor 32 body / inner | Scatter 32 body / inner | Append 32 body / inner |
|---|---|---:|---:|---:|
| Old baseline | retained | 6,595,507 / 6,497,348 | 15,304,900 / 15,199,792 | 5,886,256 / 5,788,803 |
| Old baseline | stable | 6,914,622 / 6,816,096 | 15,616,428 / 15,511,199 | 5,967,056 / 5,869,225 |
| Initial compact prefix | retained | 4,282,606 / 4,026,658 | 11,959,968 / 11,698,146 | 3,716,543 / 3,461,418 |
| Initial compact prefix | stable | 4,673,159 / 4,416,888 | 12,547,004 / 12,284,799 | 4,075,479 / 3,819,880 |
| Corrected 512 B | retained | 4,282,873 / 4,186,884 | 13,080,528 / 12,978,665 | 3,716,927 / 3,621,761 |
| Corrected 512 B | stable | 4,433,427 / 4,337,114 | 13,347,565 / 13,245,318 | 4,155,864 / 4,060,223 |
| Corrected 4 KiB | retained | 4,122,873 / 4,026,884 | 12,840,528 / 12,738,665 | 3,716,927 / 3,621,761 |
| Corrected 4 KiB | stable | 4,433,427 / 4,337,114 | 13,027,565 / 12,925,318 | 3,995,864 / 3,900,223 |

Batch figures are totals for 32 inserts in one shared call, restored from the baseline before each batch. They must not be quoted as single-insert costs.

## Memory after population

All values are bytes, except block count. These are committed capacities/counters, not peak use or dirty-page counts.

| Stage | Placement | Allocated bytes | Blocks | Store exposed | Wasm capacity | Stable capacity |
|---|---|---:|---:|---:|---:|---:|
| Old baseline | retained | 6,890,496 | 9,176 | 7,507,968 | 24,248,320 | 65,536 |
| Old baseline | stable | 6,890,496 | 9,176 | 8,548,352 | 17,891,328 | 7,471,104 |
| Initial compact prefix | retained | 6,739,968 | 9,176 | 7,979,008 | 24,707,072 | 65,536 |
| Initial compact prefix | stable | 6,739,968 | 9,176 | 9,551,872 | 18,415,616 | 7,929,856 |
| Corrected 512 B | retained | 6,739,968 | 9,176 | 7,963,136 | 24,707,072 | 65,536 |
| Corrected 512 B | stable | 6,739,968 | 9,176 | 9,536,000 | 18,415,616 | 7,929,856 |
| Corrected 4 KiB | retained | 6,739,968 | 9,176 | 7,966,720 | 24,707,072 | 65,536 |
| Corrected 4 KiB | stable | 6,739,968 | 9,176 | 9,539,584 | 18,415,616 | 7,929,856 |

## Interpretation and provenance

The initial compact-prefix build retained a 16 KiB header and placed buddy metadata before the first data arena. Its full API run, [224417](../../../bench-2026-10-16-224417.md), regressed **1,537 of 2,004 rows** and improved 467, from 6,012 samples. Keep it as rejected experimental evidence. It is not the result of the corrected 512-byte geometry or the final optimization outcome.

The corrected 512-byte layout moves the first data arena before the buddy tables, beside the compact authority metadata. This restores the point-operation body-minus-inner gap to roughly 92–96k, versus 252–256k in the initial compact-prefix build. The remaining tail regression is real: retained 1,498,212 and stable 1,819,392 body instructions, above the respective old 1,104,904 and 1,029,239. Better medians alone do not resolve it.

The 4 KiB experiment changes only `const HEADER: u64 = 512` to 4096. Both 329-entry source manifests and their source archives were checked; only `storage.rs` differs, and that single constant is the entire source diff. The larger header is **mixed**, not universally slower: across 104 placement/case rows, 17 improve, 15 regress and 72 are identical. It improves stable tail, scatter and append, and retained neighbor/scatter batches; 512 bytes gives better retained insert/hit medians and stable hit median. The team retained 512 as the next base for its point-lookup results and smaller metadata spacing while investigating the remaining tail and allocation costs. No universal geometry conclusion follows from these probes.

The missing 512-build Map `.d` files were recovered from the archived 4 KiB files **only after exact SHA-256 equality with the original 512 compiler audit**. [Recovery receipt](../2026-10-16-compact-access-geometry/dep-info/recovery.json) records both origins and hashes; no audit records were rewritten. Dependency-file equality describes dependency identities; the archived source hashes still distinguish the two builds.

Raw evidence: [baseline](points-baseline-final/), [initial compact prefix](points-candidate/), [corrected 512 B](../2026-10-16-compact-access-geometry/points-candidate/), [corrected 4 KiB](../2026-10-16-compact-access-geometry-4k/points-candidate/). The [JSON table](ablation.json) records source/artifact hashes and verification; the [CSV table](ablation.csv) includes all displayed metrics plus inner probe costs, allocation deltas and further committed memory counters.
