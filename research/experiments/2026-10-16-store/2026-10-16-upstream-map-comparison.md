# Upstream stable B-tree comparison

Fresh PocketIC 16 measurements of **unmodified `ic-cdk 0.20.3` and
`ic-stable-structures 0.7.2`**, pinned to match our existing upstream reference.
These are the locally pinned versions, not a claim about the latest releases.
The fixtures use direct stable memory and the default `MemoryManager` separately.
No RSX storage or runtime is linked into either canister.

## Matched measurements

Each canister starts from the same shuffled 100,000-entry `u64 -> u64` map.
Every probe restores the populated snapshot, then executes one ordinary update.
All 100,000 initial rows, inserted rows and neighbors, returned search rows,
checksums and lengths are verified. There are **52 cases × 3 trials × 2 upstream
variants = 312 verified samples**. Repeated trials produced identical instructions.
Two PocketIC servers ran concurrently; both servers and their temporary state
were removed afterward.

Numbers below are **endpoint-body instruction-counter deltas**, excluding Candid
decoding/reply encoding and host operations; they are not total IC message
instructions or cycles. An additional inner interval times the public collection
calls after borrowing the map. Upstream body-minus-inner is 430 instructions for
insert calls, 441 for lookups and 488 for searches.

The RSX columns use the **qualified current implementation with private access**.
Its 312 point/search samples passed; the separate
[correctness qualification](../../archive/artifacts/2026-10-16-compact-private-access/qualification/qualification.md)
and [full API matrix](../../archive/benchmarks/reports/bench-2026-10-16-234007.md) also passed their gates. The
[full comparison](../../archive/benchmarks/reports/bench-2026-10-16-234007-comparison.md) records improvements
and remaining regressions across other workloads. The
[complete 52-case CSV](../../archive/artifacts/2026-10-16-upstream-map-points/comparison.csv)
contains exact body and inner measurements for upstream, the original RSX
baseline, the held 23:05 checkpoint, the later locality/deletion checkpoint and
the current private-access implementation. The [earlier comparison](../../archive/artifacts/2026-10-16-upstream-map-points/comparison-2305-checkpoint.csv)
is retained as historical evidence; its columns are not current results.

| Operation in populated 100k map | Upstream direct stable | Upstream managed stable | Current RSX, retained | Current RSX, stable |
| --- | ---: | ---: | ---: | ---: |
| Insert one new key, median across 8 positions | 721,299.5 | 732,455.5 | 667,714 | 717,382 |
| Lookup hit, median across 8 positions | 467,497 | 474,822 | 395,563 | 288,970.5 |
| Lookup miss, median across 4 positions | 506,283 | 513,460 | 357,691 | 291,168 |
| Insert key 651, separately selected probe | 684,534 | 696,573 | 1,095,804 | 1,270,584 |
| Insert 32 appended keys, whole batch | 2,445,657 | 2,890,731 | 3,210,716 | 3,728,702 |
| Insert 32 neighboring keys, whole batch | 2,773,052 | 3,166,808 | 3,583,277 | 4,105,929 |
| Insert 32 scattered keys, whole batch | 8,332,715 | 8,759,923 | 11,044,213 | 10,604,180 |
| Seek to quarter, return 32 entries | 711,628 | 724,801 | 805,281 | 340,062 |
| Seek to quarter, return 128 entries | 1,906,325 | 1,945,724 | 1,364,518 | 421,387 |
| Seek to quarter, return 128 keys | 1,823,617 | 1,852,818 | 922,222 | 379,619 |
| Predicate find middle | 49,190,980 | 58,219,328 | 52,373,787 | 54,026,912 |
| Predicate find miss, all 100k keys examined | 93,405,108 | 111,441,679 | 95,820,281 | 99,030,358 |

Compared with direct upstream, current RSX's single-insert medians are 7.4%
lower for retained and 0.5% lower for stable. Direct upstream remains faster on all three
32-insert batches and on the shown middle/missing predicate scans. Stable RSX
is faster on the shown range searches; retained RSX wins the shown 128-entry/key
ranges but loses the 32-entry case. The complete CSV preserves other bounds and
probe positions; neither stack wins every operation.

The immediate progression below separates the original baseline from the
allocation-locality/packed-deletion checkpoint and the new private-access path.
Each cell is **body / inner instructions**, taking the median across the same
probe positions. These are combined deployed implementations, not an attribution of
every difference to one source edit.

| Backing / operation | Original RSX | Locality + deletion checkpoint | Current private access |
| --- | ---: | ---: | ---: |
| retained / insert | 1,039,549.5 / 942,085.5 | 677,967.5 / 582,790.5 | 667,714 / 572,537 |
| retained / hit | 664,611.5 / 570,925.5 | 406,360 / 314,219 | 395,563 / 303,422 |
| retained / miss | 656,970.5 / 563,284.5 | 364,599 / 272,458 | 357,691 / 265,550 |
| stable / insert | 1,034,049 / 936,218 | 770,302.5 / 674,915.5 | 717,382 / 621,995 |
| stable / hit | 706,449.5 / 612,434.5 | 499,475 / 406,876 | 288,970.5 / 196,371.5 |
| stable / miss | 624,026.5 / 530,011.5 | 457,766 / 365,167 | 291,168 / 198,569 |

The key-651 probe caused a split in the historical RSX tree; it does **not**
assert an upstream split or an equivalent physical tree shape. The eight ordinary
insert positions range from 361,606 to 766,898 instructions in direct upstream,
and 372,841 to 779,799 through `MemoryManager`.

Predicate find implements the same ascending key predicate and result, but has a
material implementation difference: upstream's `LazyEntry` reads a value only
for the matching row; current RSX's pair cursor decodes each
visited value. The miss therefore reads no upstream value payloads. This is an API optimization
opportunity, not evidence of identical physical work. Range entries consume all
returned keys and values; key ranges consume keys only in both fixtures.

The upstream canisters are **wasm32**, while RSX is wasm64. Released upstream
`DefaultMemoryImpl` selects its real IC stable backend only on wasm32; on other
targets it selects `VectorMemory`. Both builds use our pinned Rust compiler,
thin LTO, one codegen unit and SIMD. This compares deployed stacks, not an
isolated pointer-width change.

## Memory

Committed capacities after population, in bytes. These include reserved space;
they do not measure live payload bytes, dirty pages, peak allocation traffic or
memory touched by a call.

| Implementation | Wasm capacity | Stable capacity | Map region capacity |
| --- | ---: | ---: | ---: |
| Upstream direct | 1,179,648 | 3,997,696 | 3,997,696 |
| Upstream managed | 1,245,184 | 8,454,144 | 3,997,696 |
| Current RSX, retained | 24,444,928 | 65,536 | See raw Store counters |
| Current RSX, stable | 18,153,472 | 7,667,712 | See raw Store counters |

The upstream manager reserves one 64-KiB metadata page and one 8-MiB bucket even
for this empty map. The logical map grows within that bucket. Direct upstream
starts with 65,536 stable bytes. Its reported allocator/graph counters are absent,
not filled with misleading zeros. Upstream's regions and RSX's Store reservations
are different accounting units.

## How upstream achieves its access path

The exact registry sources are preserved in the
[source archive](../../archive/artifacts/2026-10-16-upstream-map-points/inputs/upstream-sources.tar.gz)
and [file hash manifest](../../archive/artifacts/2026-10-16-upstream-map-points/inputs/upstream-sources.json).
The paths below refer to `ic-stable-structures-0.7.2/src/` in that archive.

| Layer | Observed implementation | Implication for RSX |
| --- | --- | --- |
| Map object (`btreemap.rs`) | Root address, length, layout/page size and allocator state remain in the thread-local Rust object between ordinary calls. Init/load reads saved metadata once; normal operations do not reopen the map. | Keep lifetime-valid facts at the admitted collection boundary; avoid descriptor/header rediscovery within one operation. |
| Node links (`btreemap/node.rs`) | Private 64-bit byte offsets; load checks the adjacent 7-byte node header, then reads the node. It does not read the allocator header or chunk liveness on every traversal. | A collection-private capability can justify cheaper internal links than externally movable handles, provided its lifetime and ownership are established. |
| Allocation (`btreemap/allocator.rs`) | Fixed-size free-list chunks. Each has a 16-byte header; allocator head/count stay cached. Chunk allocation checks occur during allocate/free, not every read. | Separate allocation authority from the data path. Compact size classes/private pools can avoid generic per-node bookkeeping. |
| Node layout (`btreemap/node/v2.rs`) | Degree 6: at most 11 keys/12 children. Initial header, child offsets, grouped keys, then lazy values. For `u64/u64`, allocation payload size is 275 bytes; a full leaf uses 235 bytes. Larger internal nodes use overflow chunks. | Adjacent compact node data can reduce unrelated metadata accesses. Small fanout is not itself the lesson; measure fanout and locality together. |
| Decoding (`node/v2.rs`, `iter.rs`) | Keys up to 16 bytes are eager; larger keys and values are lazy. Iterators retain nodes in `Rc` while traversing. There is no persistent whole-map node-content cache. | Key-only work and deferred values are useful independent of the tree algorithm. |
| Virtual memory (`memory_manager.rs`) | Logical sizes and bucket tables stay in transient memory. Each virtual memory has a last-bucket translation cache; the fast path forwards to stable memory. The cache stores translation, not contents. | Cache validated placement translation rather than rechecking static identity/layout at each byte access. |
| Stable backend (`ic0_memory.rs`) | Thin `stable64_read/write` calls; `read_unsafe` can fill an uninitialized destination without a preliminary zero-fill. | Preserve direct backend access under a proved capability; avoid an extra temporary copy/initialization pass. |

These shortcuts rely on a narrower contract. The map exclusively owns its entire
memory region; callers must not reuse the region for another structure. Its
private offsets are not general persistent handles with incarnation checks.
There is no root-owned child graph, cross-module reference tracing, automatic
submodule retirement or compiled actor-root upgrade contract. Generic types are
`Storable` encodings, not root graph schemas.

For example, `clear_new` resets root/length and the region allocator in constant
work. It need not visit values or retire nested modules. RSX can borrow that idea
for an exclusive reference-free allocation group, but cannot equate it to clearing
a map whose values own child memories. No clear benchmark is claimed here.

The current implementation borrows the central idea: **checked public
collection/root admission, then private descendant access within that admitted
scope**. Map uses private tagged links and exact slab capacity instead of
repeating public allocation admission on every node/value read. Store's shared
`read_private_block_with` helper lends bytes or uses its scratch backend; Sequence
uses that helper too. These unsafe author APIs require a live owning resource,
a live initialized payload and a valid range; their private links cannot survive
free/reuse or relocation. Public handle and ownership checks remain at the
boundary. This adopts the narrower internal trust path while retaining RSX's
root graph contract; it does not copy the upstream tree or its manual memory IDs.

Lazy values remain a separate opportunity. The present predicate benchmark
still uses RSX's pair cursor, so its large scan improvement does not mean that
RSX has adopted upstream's lazy-entry API. Numerical results are measured; the
source explanations above do not assign a fixed instruction tariff to each
removed check or memory access.

## Reproduction and evidence

[Fixture and host sources](../upstream-map-points) are isolated research
code. The upstream libraries themselves are not modified. Neighboring repositories
were read-only. Build with `bash research/experiments/upstream-map-points/build.sh`.
Then run `run-points.py` with the recorded jobs file, the built host runner and a
new output directory; the launcher refuses to overwrite evidence.

- [Direct raw samples](../../archive/artifacts/2026-10-16-upstream-map-points/measurements/upstream-direct/results.json)
- [Managed raw samples](../../archive/artifacts/2026-10-16-upstream-map-points/measurements/upstream-managed/results.json)
- [Independent reference audit](../../archive/artifacts/2026-10-16-upstream-map-points/independent-review.md)
- [Execution, hashes and cleanup](../../archive/artifacts/2026-10-16-upstream-map-points/measurements/execution.json)
- [Fixture source archive](../../archive/artifacts/2026-10-16-upstream-map-points/inputs/source.tar.gz), [direct build](../../archive/artifacts/2026-10-16-upstream-map-points/inputs/upstream-direct-build.json), [managed build](../../archive/artifacts/2026-10-16-upstream-map-points/inputs/upstream-managed-build.json)
- [Matched comparison JSON](../../archive/artifacts/2026-10-16-upstream-map-points/comparison.json)
