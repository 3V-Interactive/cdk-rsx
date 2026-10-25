# Map insertion: ordered memory access and reserved space

**Qualification correction, 17 October 2026:** this trace collector has the
mutable-state reborrow defect identified in the [profile report](2026-10-16-map-insert-profiling.md).
The instrumented event counts, attribution and ordered traces require a corrected
reproduction. Uninstrumented controls and independent production benchmarks are
not implicated. The original artifacts and interpretation below are preserved
as historical evidence; see the [source review and affected artifacts](../2026-10-17-collection-notes/2026-10-17-optimization-review.md#historical-diagnostic-collector-qualification).

This note interprets the historical, isolated 100,000-entry insertion profile. Its
[raw evidence](../../archive/artifacts/2026-10-16-map-insert-profile-final),
[ordered events](../../archive/artifacts/2026-10-16-map-insert-profile-final/memory-analysis/ordered-memory-events.csv)
and [trace summaries](../../archive/artifacts/2026-10-16-map-insert-profile-final/memory-analysis/trace-summary.json)
contain **94 complete traces and 3,776 backend invocations**. Trace instrumentation
is deliberately more intrusive than the paired control; all event timings below
are **gross diagnostic intervals**, not baseline operation costs. The collector's
[method and limitations](../map-insert-profile/MEMORY-TRACE.md) describe
its fixed prewarmed buffer, physical addresses and counter boundaries.

## The insertion follows a tree path, not the entire map

For the new key immediately after sorted rank 49,999 (`insert-rank-49999`), the measured operation
executes **four Map loads: three branch nodes and one leaf**. It performs no
persistent allocation and no split. Its transient Rust allocator still runs:
15 allocations in retained placement, 16 in stable placement. Saving the leaf
also reads its existing value slab. These observations come from the final
operation-subtree phase records and ordered backend events, not a complexity
estimate.

The allocation starts are the same in both placements for this selected path:

| Role | Allocation header offset | Payload starts at | Relevant read |
| --- | ---: | ---: | ---: |
| Root branch | 1,291,264 | 1,291,360 | 896-byte index range |
| Middle branch | 2,048,000 | 2,048,096 | 896-byte index range |
| Lower branch | 2,328,576 | 2,328,672 | 896-byte index range |
| Selected leaf | 3,565,568 | 3,565,664 | 688-byte index range |
| Selected leaf's value slab | 4,555,264 | 4,555,360 | 128 live value bytes |

Offsets in this table are local to the selected backing. For retained memory,
the physical Wasm address is **16 MiB + 64 + offset**. Stable offsets are not
Wasm pointers. Node payload addresses are allocation start + the Store's
96-byte allocation header. The Map's own 48-byte node header is inside that
payload. See [Map loading/saving](../../../ver1/crates/cdk-rsx-collections/src/map.rs)
and [Store block admission](../../../ver1/crates/cdk-rsx-store/src/storage.rs).

## The extra reads are allocation authority and catalog accesses

The Store reserves a 16-KiB superblock. Every buddy arena has 12 KiB of metadata
followed by 1 MiB of allocation space: a stride of **1,060,864 bytes**. Consequently
the observed eight-byte reads at **1,077,248; 2,138,112; 3,198,976; and 4,259,840**
are exactly the magic/header checks for arenas 1 through 4. They are not more
tree nodes. `Store::arena` caches an admitted arena within the open Store.

`Store::raw_block` reads a 96-byte allocation header, checks ownership,
incarnation and bounds, and reads one authoritative live-start bitmap byte.
The bitmap address is `arena_base + 8256 + floor(granule / 8)`, with 256-byte
granules. For the five allocations above the bitmap offsets are **1,085,602;
1,085,972; 2,146,455; 3,207,405; and 4,268,234**. The first two live bytes share
one 4-KiB OS page. These formulas are the current
[Store geometry and admission implementation](../../../ver1/crates/cdk-rsx-store/src/storage.rs),
independently checked against the captured addresses.

The node path therefore needs additional authority locations. With retained
placement, some small arena/header reads are the first access to another tracked
64-KiB region. With stable placement, first reads and repeated reads of an OS
page can use different IC paths. The copied byte count alone does not describe
the instruction cost.

## Direct evidence of the first/repeated-access effect

These are final diagnostic trace intervals for the selected insertion:

| Backend invocation | Retained | Stable |
| --- | ---: | ---: |
| Read root branch allocation header, 96 bytes | 81,173 | 1,094 |
| Lend/copy root branch index range, 896 bytes | 9,271 | 81,894 |
| First live bitmap byte in arena 1 | 1,078 | 999 |
| Second live bitmap byte in that same OS page | 1,078 | 80,999 |
| Rewrite value slab's 136 live bytes | 81,213 | 81,134 |
| Rewrite leaf index's 388 live bytes | 81,465 | 81,386 |
| First descriptor publication write, 8 bytes | 81,085 | 81,085 |
| Following descriptor publication write, 48 bytes | 1,125 | 1,125 |

The retained index lending interval includes its decoding callback; it is not
comparable to a raw stable copy as pure memory-copy CPU work. The key matched
comparison is within the stable trace: copying the **same 896-byte root index
range** costs **81,894** without the preparatory lookup and **1,894** after it,
a measured difference of exactly **80,000**. This confirms a substantial access
history effect for this operation and pinned IC runtime. It does not justify
multiplying every distinct stable region by a universal fee.

A lookup warms tree reads and Store proofs; it does not dirty all regions the
subsequent insertion must modify. The warmed insertion still pays the expensive
value-slab, index and descriptor writes above, and still has to fetch the value
slab that a missing-key lookup did not need. The low-intrusion control measures
the selected stable insertion at **936,618 operation instructions** without a
lookup and **433,671** after one. The lookup itself costs instructions: the whole
body rises from **1,194,549** to **1,243,910**. Warming is an attribution control,
not a proposed optimization that makes total work disappear.

The units are distinct: a Wasm memory growth page is **64 KiB**; the inspected
Linux IC/PageMap OS page is **4 KiB**; the qualified deterministic tracker maps
and charges around **64-KiB regions**. Requested copy bytes, OS-page overlap,
mapped regions and committed dirty bytes are different measurements. The
[IC execution research](../../archive/background/ic-execution.md) and
[same-binary region probe](../../archive/artifacts/2026-10-16-store-implementation/region-probe/README.md)
provide primary-source references and qualification limits. The current trace
does not expose the replica's actual dirty-page counter.

## Extra space is already reserved; mutation does not yet exploit it well

For `Map<u64, u64>`, const layout reserves **32 entries per leaf** (688 index
bytes) and **32 separators per branch** (896 bytes). Value slabs use buddy-class
capacity, and `save_with_slab` retains the old slab whenever the new payload
fits. A 128-byte payload's minimum buddy capacity is 160 bytes after its 96-byte
Store header; an existing slab can be larger because splits may reuse a
previously fuller slab. This trace does not decode the saved capacity field, so
it does not assert that the selected slab has exactly 160 bytes of capacity.

In the selected no-split insertion, 16 old values occupy 128 bytes. The new
17-value payload occupies 136 bytes and reuses the existing slab. Nevertheless,
the current save algorithm gathers all old live payload bytes, repacks them in
key order, rebuilds the live index prefix and writes **136 payload bytes,
388 index bytes and 56 descriptor bytes**. It does not rewrite all reserved
capacity, and it does not rewrite every ancestor on this no-split path. It still
performs more copying, encoding and temporary allocation than a narrow slot
update would require. See `Profile::LAYOUT`, `insert_entry` and `save_with_slab`
in [the Map implementation](../../../ver1/crates/cdk-rsx-collections/src/map.rs).

That is why allocating still more slack alone is insufficient. Useful measured
experiments are fixed-width slot updates, appending payloads into local spare
capacity, controlled local gaps, and compacting only when needed. They must
preserve dense searchable keys, reference accounting, ownership, bounds and
cursor revision publication. Wider gaps can make more first-access regions
necessary even when raw storage capacity is cheap. Compare CPU work, exact
read/write ranges, per-message tracker effects, split frequency and total
allocated bytes together. These are proposals, not implemented optimizations.

## Remaining boundaries of this evidence

The raw trace covers both configured backings, even for a retained Map. The
retained case includes a 144-byte stable-anchor read during
[`SDK reopen → Store::open`](../../../ver1/crates/cdk-rsx/src/wasm.rs), before the Map
operation. `RetainedMemory::reopen` also accesses its 64-byte anchor directly;
that pointer access is outside the backend read hooks. Direct Rust heap/stack
access and IC-injected bookkeeping are not individually addressed by this
trace. Runtime allocator phase spans and the complete body counters account
for their execution in aggregate.

The ordered events therefore locate concrete costs without claiming to capture
every Wasm access or physical disk read. The phase ledger accounts for nesting;
event durations, especially lending callbacks, are not simply added together.
Recommendations target locality, selective coalescing, proof reuse and narrower
mutation. They do not remove required dynamic authority checks to improve a
benchmark number.
