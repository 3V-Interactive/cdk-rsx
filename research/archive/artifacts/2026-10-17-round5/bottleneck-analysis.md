# Round 5 bottleneck analysis — accepted 041451 control

Baseline: clean commit `a86104512464a5c1f25e7bf1491f4347144469ce`, pinned by [baseline.json](baseline.json). This is a read-only analysis of the existing three-trial full suite; no measurements, source changes or candidate selection were performed. All table cells below are exact **body / inner instructions**, with both placements kept separate.

Priority by currently visible evidence: **(1) Hash structural clear**, which repeats traversal for each removal; **(2) Map fitting insertion**, an expensive point path even without net backing growth; **(3) grouped allocation return/coalescing**, the selected allocator investigation; **(4) shared metadata/scope work**, a broad cost floor for short calls whose precise attribution still needs proof. This ranks evidence, not predicted savings. Root subsequently selected grouped direct coalesced return as the allocator lane; the original private-pool hypothesis is not an active recommendation. The lanes can proceed independently; standalone results must retain complete catalogs and small-size controls.

| Lane | Source-backed opportunity | Limitation / control |
|---|---|---|
| Hash structural clear | [Hash clear](../../../ver1/crates/cdk-rsx-collections/src/hash_map.rs#L1093) starts a fresh cursor, reads a key, then performs a keyed removal for every entry. Reusing traversal/structural work is a concrete candidate. | Preserve bounded work, ownership release, pruning and cursor invalidation. Hash point reads already use encoded routing and fused small payload reads; do not reintroduce decoding there. |
| Ordered Map/Set | [Insertion](../../../ver1/crates/cdk-rsx-collections/src/map.rs#L546), [leaf insertion](../../../ver1/crates/cdk-rsx-collections/src/map.rs#L1057) and [slot publication](../../../ver1/crates/cdk-rsx-collections/src/map/slots.rs#L7) still decode/materialize and publish a fitting leaf. | The sampled new insertion has no net allocation growth; split/repack cases differ. Immutable bound cursors already reuse admission. Include NodeStore’s index/grouped-allocation control. |
| Grouped allocator return | [Grouped release](../../../ver1/crates/cdk-rsx-store/src/storage/placement.rs#L221) currently coalesces and publishes into the group, scans free orders, then removes an eligible fragment and returns it globally. [Shared coalescing](../../../ver1/crates/cdk-rsx-store/src/storage.rs#L2464) is the potential direct-return boundary. | Map/Set/NodeStore are primary controls. Changes to shared free/coalescing also need ordinary and private-pool backing-release controls. Preserve group ownership, coalescing, reserved counters and bounded return/trim semantics; the separate private-control cache optimization is already baseline. |
| Shared metadata | [Mutable descriptor admission](../../../ver1/crates/cdk-rsx-store/src/storage.rs#L2086), [metadata access](../../../ver1/crates/cdk-rsx-store/src/storage.rs#L1956) and [publication](../../../ver1/crates/cdk-rsx-store/src/storage.rs#L2739) are shared across families. | Inline caches, paired counters and revision-only publication already exist. Body minus inner includes scope work; it is not an isolated validation or allocator bill. The rejected service cache is not a justified shortcut around cold-query controls. |

At 100,000 entries, point operations and batches are one update each. Batch32 totals 32 lookups, not one lookup. These are per-workload absolute costs, not ratios between differently shaped collection traces.

| Collection | Operation | Retained body / inner | Stable body / inner |
|---|---|---:|---:|
| map | `get_hit_single` | 431,719 / 346,445 | 205,018 / 119,405 |
| map | `get_hit_batch32` | 4,538,999 / 4,453,870 | 1,624,236 / 1,538,746 |
| map | `put_new_single` | 691,996 / 606,222 | 624,706 / 538,593 |
| hash-map | `get_hit_single` | 421,353 / 336,079 | 186,388 / 100,892 |
| hash-map | `get_hit_batch32` | 6,648,415 / 6,563,286 | 907,697 / 822,222 |
| hash-map | `put_new_single` | 683,363 / 597,589 | 767,309 / 681,199 |
| radix-map | `get_hit_single` | 338,791 / 253,901 | 107,895 / 22,655 |
| radix-map | `get_hit_batch32` | 4,065,204 / 3,980,314 | 614,714 / 529,592 |
| radix-map | `put_new_single` | 749,441 / 664,051 | 840,168 / 754,428 |
| node-store | `get-single` | 422,620 / 337,133 | 196,293 / 110,440 |
| node-store | `insert-single` | 854,920 / 768,487 | 952,807 / 866,014 |
| deque | `get_hit_single` | 257,966 / 173,076 | 258,663 / 173,437 |
| deque | `get_hit_batch32` | 1,397,783 / 1,312,893 | 912,042 / 826,816 |
| deque | `push_back_single` | 338,401 / 252,930 | 419,163 / 333,470 |
| map | `len` | 95,449 / 10,559 | 96,429 / 11,216 |

For the selected 100,000-entry insertion, Map changes no committed allocated-block bytes/count, private-slot counters or IC capacity. HashMap and Radix each add one 64-byte private slot, with no net allocated-block or capacity growth. NodeStore adds two blocks / 1,536 allocated bytes, still without capacity growth. These are **net committed changes, not allocation traffic or peak usage**. Expensive fitting writes therefore require investigation of routing, leaf/index construction, publication and admissions as well as allocation.

Cheap metadata highlights a separate floor: Map `len` costs 95,449 / 10,559 retained and 96,429 / 11,216 stable; the scope-inclusive interval adds 84,890 / 85,213. Deque, HashMap, Radix and NodeStore `len` are similarly around 95–97 thousand body / 10–11 thousand inner. Eliminating every inner instruction would still leave that observed boundary cost, but the existing data does not establish that all boundary cost is removable. For large inserts and scans, most work remains inside the inner interval.

Full bounded clearing of 100,000 entries totals **98 separate updates**: 97 remove 1,024 entries and the last removes 672. This is not update-method deterministic time slicing. The next table also gives median costs across those 98 observed calls (trial 1; all three repeat exactly).

| Collection | Retained total body / inner | Stable total body / inner | Median call body / inner retained | Median call body / inner stable |
|---|---:|---:|---:|---:|
| map | 5,551,155,149 / 5,542,749,297 | 6,132,845,335 / 6,124,406,261 | 56,444,570.0 / 56,358,796.0 | 62,669,004.0 / 62,582,891.0 |
| hash-map | 10,907,924,178 / 10,899,482,278 | 11,599,232,340 / 11,590,767,479 | 110,371,324.0 / 110,285,209.0 | 117,367,724.5 / 117,281,391.5 |
| hash-set | 10,874,818,078 / 10,866,376,178 | 11,566,127,318 / 11,557,662,457 | 110,032,283.0 / 109,946,168.0 | 117,028,863.5 / 116,942,530.5 |
| radix-map | 15,807,063,438 / 15,798,657,586 | 17,721,469,340 / 17,713,029,188 | 160,256,589.5 / 160,170,815.5 | 179,299,983.5 / 179,213,859.5 |

The largest elapsed instruction totals above are inner collection/Store work, not the roughly 85-thousand scope contribution per message. Private-release admission reuse has already improved these paths; the remaining totals do not prove that all their cost belongs to the allocator. Hash’s repeated traversal is directly visible in source, while pool/publication attribution remains an investigation target.

Full 100,000-entry scans are one update each. Key-only versus pair/value paths remain useful controls, but the collected outputs and algorithms differ.

| Collection | Operation | Retained body / inner | Stable body / inner |
|---|---|---:|---:|
| map | `iter_full` | 98,211,642 / 98,126,368 | 101,421,437 / 101,335,824 |
| map | `keys_full` | 67,417,564 / 67,332,290 | 71,021,511 / 70,935,898 |
| map | `find_miss_full` | 96,111,809 / 96,026,535 | 99,321,604 / 99,235,991 |
| hash-map | `iter_full` | 395,422,624 / 395,337,350 | 489,216,567 / 489,130,957 |
| hash-map | `keys_full` | 355,922,944 / 355,837,670 | 439,316,887 / 439,231,277 |
| radix-map | `iter_full` | 283,606,670 / 283,521,780 | 301,333,042 / 301,247,802 |
| radix-map | `values_full` | 182,107,401 / 182,022,511 | 199,833,773 / 199,748,533 |
| node-store | `iter-full` | 97,287,208 / 97,201,721 | 101,729,420 / 101,643,567 |
| deque | `iter_full` | 51,702,427 / 51,617,537 | 61,828,284 / 61,743,058 |

Small 100-entry controls catch setup, admission and allocation overhead that a large scan can hide. They also show why one placement or one selected lookup is insufficient evidence.

| Collection | Operation at size 100 | Retained body / inner | Stable body / inner |
|---|---|---:|---:|
| map | `get_hit_single` | 101,051 / 15,777 | 190,866 / 105,253 |
| map | `put_new_single` | 210,684 / 124,910 | 380,131 / 294,018 |
| hash-map | `get_hit_single` | 100,066 / 14,792 | 183,862 / 98,252 |
| hash-map | `put_new_single` | 197,706 / 111,932 | 360,188 / 274,078 |
| radix-map | `put_new_single` | 383,100 / 297,710 | 387,823 / 302,083 |
| node-store | `insert-single` | 222,387 / 136,312 | 391,408 / 305,103 |
| deque | `get_hit_single` | 97,242 / 12,352 | 177,890 / 92,778 |

Population at 100,000 entries: the allocation columns below are identical in both placements. IC capacities are placement-specific. All are bytes; private/pool/allocated/capacity measures overlap and must not be added.

| Family | Allocated block bytes | Private slot bytes | Pool reserved bytes | Retained Wasm / stable capacity | Stable Wasm / stable capacity |
|---|---:|---:|---:|---:|---:|
| map | 7,108,864 | 0 | 0 | 24,444,928 / 65,536 | 18,153,472 / 7,667,712 |
| set | 4,746,240 | 0 | 0 | 22,347,776 / 65,536 | 18,153,472 / 5,570,560 |
| node-store | 10,016,512 | 0 | 0 | 27,590,656 / 65,536 | 18,153,472 / 10,813,440 |
| hash-map | 28,651,264 | 27,476,272 | 28,631,040 | 46,465,024 / 65,536 | 18,153,472 / 29,687,808 |
| hash-set | 28,651,264 | 27,476,272 | 28,631,040 | 46,465,024 / 65,536 | 18,153,472 / 29,687,808 |
| radix-map | 8,253,952 | 7,230,120 | 8,232,960 | 25,493,504 / 65,536 | 18,153,472 / 8,716,288 |
| deque | 966,400 | 878,560 | 946,176 | 18,153,472 / 65,536 | 18,153,472 / 1,376,256 |

The approved active **complete-catalog** screens use sizes 100 and 100,000, both placements, one trial for exploration and three for confirmation. Counts are derived from the accepted catalog, not from hand-picked winning methods.

| Assigned lane | Families | Cohorts | Cases per trial |
|---|---|---:|---:|
| Grouped direct coalesced return (`round3_allocator`) | Map, Set, NodeStore primary; remaining ten families as shared allocator/free controls | 52 | 1,960 |
| Write cold fixed-object fusion (`shared_access`) | Map, Set, NodeStore, HashMap, RadixMap, Deque, RTree, Cell, BloomFilter | 36 | 1,492 |
| Ordered Map/Set (`hash_collections`) | Map and Set initially; NodeStore conditional on confirmed effects | 8 | 608 |
| Hash structural clear (`radix_collection`) | HashMap, HashSet | 8 | 348 |

The grouped allocator primary set alone is twelve cohorts / 732 cases. The author confirms the source-ready candidate extracts shared coalescing behind the ordinary `release_chunk` wrapper. Its intended ordinary/private-free semantics remain unchanged, but code-generation effects justify all thirteen families as active controls. Private-slot paths do not use the grouped proof; no Hash/Radix clear gain is assumed. The metadata source change is limited to Write cold fixed-object fusion; root and owner approved the nine-family representative screen above, including Set. The full thirteen-family final matrix covers the remaining wrappers. The Map/Set initial screen remains eight cohorts / 608 cases; add NodeStore only if the source owner confirms shared Map/grouped effects, expanding to twelve cohorts / 732 cases. Preserve populate, misses, replacement, bounded clears and all iterator cases. Final selected composition still needs the full thirteen-family three-trial matrix; standalone gains are not additive.

All read cases here execute inside updates with immutable Store scopes. [The measurement endpoint](../../../bench/common/api_endpoints.rs#L1) places the body counter around root access and the inner counter around the module operation. Both omit Candid/host verification; neither is complete billed IC cost. RTree paging remains within one update with an in-memory cursor. Committed boundary snapshots are not transient allocation traffic, intra-call peaks or dirty-page measurements.

Exact inputs: [instruction summary](../../../bench/results/2026-10-17-041451/merged/summary.csv), [per-message steps](../../../bench/results/2026-10-17-041451/merged/steps.csv), [memory summary](../../../bench/results/2026-10-17-041451/merged/memory-summary.csv), [raw measured suite](../../../bench/results/2026-10-17-041451/merged/api.json.gz), [accepted comparison](../../../bench-2026-10-17-041451-comparison.md). No input was rewritten.

| Input | SHA-256 |
|---|---|
| [baseline.json](baseline.json) | `8003f39865cafd2ae2f45aeee2846f538bee6fc6f199a70e5b74e3dcec5a260f` |
| [summary.csv](../../../bench/results/2026-10-17-041451/merged/summary.csv) | `76b3cfd1333676218e537d6e5a077e47662d7678f7e81efec8846e8a53ee88b3` |
| [steps.csv](../../../bench/results/2026-10-17-041451/merged/steps.csv) | `dbb51fff87ff165c0e7306563a73a86c4e722bfa4eef2920ce8a664b2cc6c6cf` |
| [memory-summary.csv](../../../bench/results/2026-10-17-041451/merged/memory-summary.csv) | `245c2483c79e0b5bb8836f9946a36a511f625ee310918ef9a45fc41daa4f639c` |
