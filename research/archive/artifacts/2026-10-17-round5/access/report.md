# Write fixed-object read fusion: standalone exploratory screen

This shortlisted candidate reduces several stable update costs while leaving ordinary lookup controls unchanged. Against the accepted `041451` control, **494 cases improve, 910 are unchanged and 88 regress in body instructions**; inner instructions have 501 improvements, 910 unchanged cases and 81 regressions. Stable 100,000-entry Radix replacement saves 81,451 instructions per call, about 17.2% body. The largest body regression is stable NodeStore batch removal, +0.9417%. Selection is provisional pending the measured final combination.

The source change reads the cold stable fixed-object header and requested field prefix together in a `Write` scope, after separate live-start admission. Descriptor and bitmap access remain separate; existing scope-local caches and the cached-read fallback remain in use. This is not the rejected service-bound cache from round 4. Coverage is the complete selected catalogs for Map, Set, NodeStore, HashMap, RadixMap, Deque, RTree, Cell and BloomFilter at sizes 100 and 100,000, in both placements: **36 cohorts / 1,492 cases**. One candidate trial is compared with the median of three control trials. Candidate instruction, memory and step repeatability remain unestablished/null.

| Interval | Improved | Unchanged | Regressed |
|---|---:|---:|---:|
| Body | 494 | 910 | 88 |
| Inner | 501 | 910 | 81 |

Representative absolute instruction counts follow. Batch insertion/removal/editing processes 32 entries in one update; `scan-pages-32` traverses all 100,000 entries within one update. `clear-zero` has a zero work budget and removes no entries. Negative changes are improvements.

| Collection | Placement | Size | Operation | Calls | Body control → candidate (change) | Inner control → candidate (change) |
|---|---|---:|---|---:|---:|---:|
| radix-map | retained | 100,000 | `put_existing_single` | 1 | 542,320 → 542,082 (-0.0439%) | 456,930 → 456,692 (-0.0521%) |
| radix-map | stable | 100,000 | `put_existing_single` | 1 | 472,730 → 391,279 (-17.2299%) | 386,990 → 305,539 (-21.0473%) |
| radix-map | stable | 100,000 | `insert_existing_single` | 1 | 473,443 → 391,992 (-17.2040%) | 387,703 → 306,252 (-21.0086%) |
| radix-map | stable | 100 | `take_miss_single` | 1 | 182,672 → 102,668 (-43.7965%) | 96,932 → 16,928 (-82.5362%) |
| radix-map | stable | 100,000 | `take_miss_single` | 1 | 188,115 → 106,664 (-43.2985%) | 102,375 → 20,924 (-79.5614%) |
| radix-map | stable | 100,000 | `remove_miss_single` | 1 | 223,829 → 142,378 (-36.3898%) | 138,089 → 56,638 (-58.9844%) |
| bloom-filter | stable | 100,000 | `clear` | 1 | 256,828 → 176,932 (-31.1088%) | 171,216 → 91,206 (-46.7304%) |
| set | stable | 100 | `clear-zero` | 1 | 172,826 → 92,666 (-46.3819%) | 87,214 → 7,054 (-91.9118%) |
| set | stable | 100,000 | `clear-zero` | 1 | 172,946 → 93,011 (-46.2196%) | 87,334 → 7,285 (-91.6585%) |
| node-store | retained | 100,000 | `insert-batch` | 1 | 2,536,344 → 2,535,885 (-0.0181%) | 2,450,263 → 2,449,804 (-0.0187%) |
| node-store | stable | 100,000 | `insert-batch` | 1 | 3,036,169 → 2,947,181 (-2.9309%) | 2,949,518 → 2,860,868 (-3.0056%) |
| node-store | stable | 100,000 | `remove-batch` | 1 | 23,611,363 → 23,833,707 (+0.9417%) | 23,525,051 → 23,747,385 (+0.9451%) |
| node-store | stable | 100,000 | `scan-pages-32` | 1 | 227,025,752 → 227,653,922 (+0.2767%) | 226,939,899 → 227,568,065 (+0.2768%) |
| node-store | stable | 100 | `edit-batch` | 1 | 2,057,983 → 2,068,591 (+0.5155%) | 1,971,797 → 1,982,405 (+0.5380%) |
| node-store | stable | 100,000 | `is-empty` | 1 | 96,705 → 96,917 (+0.2192%) | 11,339 → 11,450 (+0.9789%) |
| map | stable | 100,000 | `get_hit_single` | 1 | 205,018 → 205,018 (+0.0000%) | 119,405 → 119,405 (+0.0000%) |
| hash-map | stable | 100,000 | `get_hit_single` | 1 | 186,388 → 186,388 (+0.0000%) | 100,892 → 100,892 (+0.0000%) |

The Radix `put_existing_single` and `insert_existing_single` cases **really replace a stored value**: the existing key is `size / 2`, its original value equals the key, and the new value is `key + 7`. The frozen host fixture verifies the new value and length outside the timed interval. Their stable gains are not only missing-key or zero-work savings. The [fixture](../../../../bench/runner/src/api_cases/radix_map.rs) is unchanged from the pinned control.

All 48 ordinary single-hit, single-miss and batch32-hit lookup cases across Map, HashMap, RadixMap and Deque are unchanged in both intervals. The larger stable savings above therefore do not establish a general lookup speedup. Stable Bloom clear saves 79,896 body / 80,010 inner instructions; stable 100,000-entry Set zero-budget clear saves 79,935 / 80,049. These are measured case deltas, not an isolated fixed IC charge or a universal per-operation saving.

NodeStore contains the material tradeoffs. Stable 100,000-entry remove32 adds **222,344 body / 222,334 inner** instructions; the full paged scan adds **628,170 / 628,166**, the largest absolute regression. Stable 100-entry edit32 adds 10,608 to both intervals. The largest inner percentage regression is stable 100,000-entry `is-empty`, +111 instructions / +0.9789%; its body increase is +212 / +0.2192%. [All 88 body-or-inner residuals](comparison/regressions.csv), including seven body-only residuals, and [all 1,492 instruction rows](comparison/instructions.csv) retain every absolute value, operation, size, placement and call count.

All **90,384 available operation-memory rows** and **736 available population-memory rows** are unchanged. Another 216 operation rows and four population rows have unavailable BloomFilter cardinality, preserved as unavailable rather than zero. No metric was added or removed. [Operation memory](comparison/operation-memory.csv) and [population memory](comparison/population-memory.csv) include IC capacities and Store counters. These overlapping allocation views must not be summed; before/after and maximum-observed message-boundary snapshots do not measure allocation traffic, transient peaks or dirty pages.

Body includes scoped access entry/finalization; inner excludes them. Both exclude Candid and host verification, and neither is a complete billed IC call. Read workloads execute inside updates with immutable Store access, not actual queries. RTree paged loops run within one update with an in-memory cursor; this does not measure decoded client pagination across messages. Standalone gains are not additive with other candidates.

This report uses the already-published comparison; no benchmark or comparison was rerun to generate it. The matched receipt binds unchanged runner/protocol/fixture/catalog/runtime inputs to the archived sources, actual Wasms, compiler closure, shard union and cleanup evidence. The source guard closed before restoration. [Native validation](native.log) records **126 passing executions**; the focused object-preflight suite has eight tests. The independent screen audit passed; final-combination qualification remains separate.

Evidence: [source patch](source.patch), [test patch](tests.patch), [candidate identity](candidate.json), [completed receipt](completed.json), [raw candidate](../../../../bench/results/2026-10-17-043949/merged/api.json.gz), [raw control](../../../../bench/results/2026-10-17-041451/merged/api.json.gz), [matched receipt](comparison/summary.json), [repetition fields](comparison/repetition.csv), [independent review](../../../2026-10-17-round5-review.md).

Exact immutable input and output hashes:

| File | SHA-256 |
|---|---|
| [baseline.json](../baseline.json) | `8003f39865cafd2ae2f45aeee2846f538bee6fc6f199a70e5b74e3dcec5a260f` |
| [api.json.gz](../../../../bench/results/2026-10-17-041451/merged/api.json.gz) | `f8f708c6f8cffeb11e4f711f2158a68cc119b31a8c576c08aa2b670728e6abc1` |
| [api.json.gz](../../../../bench/results/2026-10-17-043949/merged/api.json.gz) | `f1df43643e116403b284999fc9be859dadd119be282b5cb8b06d9f8200a61027` |
| [candidate.json](candidate.json) | `9d8f2710a7022b8043764333330c0f75b32e55fa57d6b0a8e097a7acfb9ce9b2` |
| [summary.json](comparison/summary.json) | `618bf6462965904be007bdb8ecc9c94d902726df7fdfcefdd7584ef2ac192862` |
| [instructions.csv](comparison/instructions.csv) | `e4688e00e32a888428700f665918fb41c904647a791f24455a6e77369068b44d` |
| [regressions.csv](comparison/regressions.csv) | `9e046cc990c87bad530ecc67ff41074c935d8dcb9930a1fce8323bba6bab6c44` |
| [population-memory.csv](comparison/population-memory.csv) | `5821bf60ea64d47a1264fcd355526a872150917a960549ff9622658534982d3f` |
| [operation-memory.csv](comparison/operation-memory.csv) | `753926f8d5831664ce67fb8a97a826a7149751dd11049c075c94c7375269b0e8` |
| [native.log](native.log) | `7cb9bc3225292d27210ed75c0a0f3f649c9d53c03b1269f2e6864ac7ada10d9c` |
