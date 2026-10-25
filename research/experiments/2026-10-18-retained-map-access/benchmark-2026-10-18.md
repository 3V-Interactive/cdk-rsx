# Native retained collections: 18 October 2026

The native collections substantially reduce batch and scan costs relative to the encoded stable collections. Their admitted warm loops are within about 2.1% of the same native algorithm on runtime heap memory. Ordinary public single operations still carry persistence and IC memory-access costs: native Map and HashMap reads are slower than stable at 100,000 entries, and the native HashMap algorithm is 2.55× slower than the standard-library HashMap in the warm lookup control. This is evidence for the direct-storage architecture, not a claim that every operation has ordinary heap performance.

Run: `results/2026-10-18-093804/`. All 45 independently populated cohorts (15 implementations × 100, 10,000 and 100,000 entries) passed; 1,215 timed samples and the actual IC lifecycle gates passed. Three trials produced identical instruction counts in every case. The SDK and benchmark source manifests matched before build, after build and after measurement.

## Complete operation bodies at 100,000 entries

IC instructions, including scoped root/Store access and finalization, excluding Candid decoding and response encoding. Every sample restores the same populated snapshot first. “Cold” means no explicit warmup; decoding/runtime setup may have already touched regions shared with heap data. A lookup hits the middle key. A single insert adds a new key to the existing population; vector/deque insert means append. The 1,024-lookups batch uses varied keys.

| Collection | Single lookup | Single insert | 1,024 lookups | Full scan |
|---|---:|---:|---:|---:|
| native-map | 256,398 | 499,147 | 7,489,781 | 12,804,740 |
| stable-map | 111,077 | 523,119 | 22,031,379 | 100,172,045 |
| encoded-retained-map | 418,616 | 671,396 | 13,937,003 | 96,992,725 |
| heap-native-map | 162,254 | 323,245 | 5,005,754 | 10,390,654 |
| heap-btree-map | 81,988 | 162,117 | 1,346,136 | 7,551,305 |
| native-hash | 335,985 | 658,108 | 5,607,902 | 15,831,100 |
| stable-hash | 103,129 | 347,311 | 12,535,736 | 126,025,643 |
| encoded-retained-hash | 257,630 | 422,062 | 11,017,938 | 119,715,015 |
| heap-native-hash | 321,872 | 642,009 | 4,235,883 | 14,537,013 |
| heap-hash-map | 161,195 | 321,018 | 2,874,638 | 7,577,553 |
| native-vec | 175,664 | 337,701 | 1,714,846 | 7,115,273 |
| stable-deque | 175,732 | 336,603 | 4,295,533 | 20,773,328 |
| encoded-retained-deque | 255,006 | 336,772 | 4,549,037 | 21,323,492 |
| heap-native-vec | 161,583 | 321,719 | 1,062,860 | 6,741,222 |
| heap-vec | 81,101 | 160,848 | 1,033,734 | 2,710,810 |

## Admitted warm lookup cost

Instructions per lookup over 16,384 lookups after a 1,024-lookup first pass. Native batch hot intervals start after access admission and growth preparation; these costs and the first pass remain in the corresponding complete-body samples in the detailed report. Public single-point hot intervals instead include ordinary collection admission. Do not use the following hot table as a public single-call cost.

| Structure | Native retained | Same native core on heap | Rust std heap | Encoded stable | Native / std |
|---|---:|---:|---:|---:|---:|
| Map | 1,205.46 | 1,215.28 | 1,079.23 | 12,825.40 | 1.117× |
| HashMap | 383.15 | 385.15 | 150.02 | 7,612.52 | 2.554× |
| Vec / Deque | 97.03 | 99.03 | 71.03 | 2,932.15 | 1.366× |

Same-core controls use identical native lookup/slot code. Growth wrappers differ: heap Hash reinserts and recomputes hashes, retained Hash keeps precomputed hashes; heap Vec copies existing rows on growth while retained Vec appends segments. Rust std Hash uses a different hash function and layout. These controls do not establish equal allocator cost or equal algorithms across std and RSX.

## Population and memory at 100,000 entries

Population is the sum of 98 committed messages, at most 1,024 inserts each, with identical shuffled map keys. Memory columns are allocated IC capacities after population. Empty baseline for every mode is 18,153,472 main bytes and 1,376,256 stable bytes, with 29,184 Store-managed allocated block bytes. The canister includes all comparison fields, only one is populated per cohort. Ordinary heap allocations are outside Store counters and can fit in the already allocated runtime area without increasing main-memory capacity.

| Collection | Population body instructions | Main bytes | Stable bytes | Store allocated block bytes |
|---|---:|---:|---:|---:|
| native-map | 886,816,209 | 25,493,504 | 1,376,256 | 7,371,008 |
| stable-map | 3,747,163,334 | 18,153,472 | 7,667,712 | 7,087,616 |
| encoded-retained-map | 3,021,007,524 | 24,444,928 | 1,376,256 | 7,087,616 |
| heap-native-map | 591,170,170 | 18,153,472 | 1,376,256 | 29,184 |
| heap-btree-map | 176,521,777 | 18,153,472 | 1,376,256 | 29,184 |
| native-hash | 743,451,678 | 24,444,928 | 1,376,256 | 4,223,488 |
| stable-hash | 1,970,617,378 | 18,153,472 | 7,667,712 | 6,346,496 |
| encoded-retained-hash | 1,658,148,687 | 24,444,928 | 1,376,256 | 6,346,496 |
| heap-native-hash | 577,296,509 | 18,153,472 | 1,376,256 | 29,184 |
| heap-hash-map | 371,746,947 | 18,153,472 | 1,376,256 | 29,184 |
| native-vec | 50,515,887 | 20,250,624 | 1,376,256 | 2,126,592 |
| stable-deque | 432,400,709 | 18,153,472 | 1,376,256 | 975,616 |
| encoded-retained-deque | 438,255,583 | 18,153,472 | 1,376,256 | 975,616 |
| heap-native-vec | 44,970,878 | 18,153,472 | 1,376,256 | 29,184 |
| heap-vec | 24,079,120 | 18,153,472 | 1,376,256 | 29,184 |

Main-memory capacity increases for the three native collections are 7,340,032 bytes (Map), 6,291,456 (HashMap), and 2,097,152 (Vec). This includes allocator/growth capacity rather than just live entries. The platform limits used here are 6 GiB main and 500 GiB stable memory; remaining platform capacity is those limits minus the corresponding columns, not allocator free space. Exact before/after counters and remaining capacities are in each raw sample.

## Scaling across population sizes

| Native / stable pair | Entries | Native population | Stable population | Native single lookup | Stable single lookup | Native scan | Stable scan |
|---|---:|---:|---:|---:|---:|---:|---:|
| Map | 100 | 481,611 | 2,467,985 | 176,022 | 185,736 | 181,737 | 279,982 |
| Map | 10,000 | 29,575,517 | 281,898,970 | 256,352 | 110,945 | 1,389,611 | 10,286,880 |
| Map | 100,000 | 886,816,209 | 3,747,163,334 | 256,398 | 111,077 | 12,804,740 | 100,172,045 |
| HashMap | 100 | 426,219 | 1,252,129 | 95,937 | 99,810 | 105,815 | 327,730 |
| HashMap | 10,000 | 19,101,775 | 153,559,655 | 335,934 | 102,485 | 1,967,324 | 24,202,015 |
| HashMap | 100,000 | 743,451,678 | 1,970,617,378 | 335,985 | 103,129 | 15,831,100 | 126,025,643 |
| Vec / Deque | 100 | 218,462 | 715,002 | 95,667 | 175,415 | 100,776 | 194,634 |
| Vec / Deque | 10,000 | 6,757,498 | 40,960,307 | 175,664 | 95,458 | 805,273 | 2,202,752 |
| Vec / Deque | 100,000 | 50,515,887 | 432,400,709 | 175,664 | 175,732 | 7,115,273 | 20,773,328 |

## Lifecycle qualification

- Every populated key/value pair was checked individually through actual queries before snapshotting.
- Intentional traps restored contents and allocation counters, including growth-triggering native writes.
- A deliberately privileged query hook actually mutated and grew native data in query execution; later queries and a successful update saw the original committed state.
- A module owning all three native collections worked before attachment, survived removal of one root edge through its stable alias, and released its allocation after the last edge was removed and bounded maintenance messages drained the queue. Its stale transient handle failed after retirement; forced allocator reuse was not claimed.
- KEEP upgraded root V1 to V2 while adopting unchanged child handles; native/stable data survived, ordinary heap controls reset, and new writes worked.
- Reordering native Entity fields without conversion rejected KEEP with `SchemaMismatch`; the old Wasm hash and data stayed usable.
- Root V3 explicitly upgraded child V1 to V2 and converted all 256 native Entity values to a changed physical representation, preserving the separate stable history map. New writes also worked after conversion.

## Reproducibility

PocketIC 16.0.0, wasm64, canonical `cdk-rsx-wasm` transformation; typed Rust PocketIC client; 12 parallel instances. Four artifacts were built from the same final source, with matching native Candid descriptors. All feature builds and lifecycle checks used freshly built final Wasms; this final run did not reuse earlier diagnostic artifacts.

| Artifact | Wasm bytes | SHA-256 |
|---|---:|---|
| v1 | 1,369,057 | `ffd5edea646052e7d48677661df1ff20aa8716da4174ab803a516a2111bc8753` |
| v2 | 1,504,281 | `ac0d6db2bb533e9c6808f1de87c7cf30fb06d2f698d12fde3f53a8cddf86d20a` |
| bad-layout | 1,369,175 | `10960eaf8c6feb475b8c64f82da7e71f3839417f0ef14376159d8ef39ba89585` |
| layout-v2 | 1,583,121 | `818890cac836395380117b5836a44d60c6db5f07a6bb9ae50147901defd3973e` |

Source manifest SHA-256: `b2eeebc1f278c91ff2ac6d212b8203e98bb4e346f8b1e6b7be96c3ed8b863a2d`.
Runner SHA-256: `0d5b4e22dea73cee0c9ca83c7acb948c0b6ebc697e2727478193ff58d6e92312`.
PocketIC SHA-256: `69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`.

Local raw evidence: [all rows](../../archive/benchmarks/retained-results/2026-10-18-093804/report.md), [results and artifact receipts](../../archive/benchmarks/retained-results/2026-10-18-093804/results.json), [lifecycle checks](../../archive/benchmarks/retained-results/2026-10-18-093804/qualification.json), and the three source manifests beside them. Generated Wasm binaries are gitignored; the summary, reproducible harness and final JSON evidence are retained. See [README](../../archive/docs/bench/retained-native/README.md) for execution and measurement details.
