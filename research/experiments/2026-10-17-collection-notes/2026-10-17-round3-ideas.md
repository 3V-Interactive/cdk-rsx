# Round 3: compact nodes, pooled values and direct reads

Research against commit `1f0076f` and the frozen
[022339 baseline](../../archive/benchmarks/reports/bench-2026-10-17-022339-summary.md), 2026-10-17. These are
candidate designs, not accepted improvements. The earlier
[collection paper review](2026-10-17-new-collections-papers.md) covers algorithm
selection; this note narrows three mechanisms to the measured weaknesses.

## 1. Match Hash node storage to occupancy

The baseline's 153,766 private slots decompose into 100,000 scalar entries and
53,766 nodes of 392 bytes. This is a representation opportunity before changing
the hash algorithm. CHAMP separates packed data and child references with two
occupancy bitmaps; its paper also explains that mutable nodes can require
reallocation when their arity changes. Its immutable path copying and JVM
speedups do not transfer to our IC mutation model.
[CHAMP, sections 2.2 and 3](https://michael.steindorfer.name/publications/oopsla15.pdf)

The first candidate is simpler: leaf capacities 2/4/8/16, initialized extents
56/104/200/392 bytes, and a 136-byte branch. Store rounds the smallest extent to
a 64-byte private slot. A tagged child link carries its extent; the checked root
can retain a fixed representation. Grow only at capacity boundaries, publish the
replacement through the immediate parent, then release the old slot. Keep spare
capacity after ordinary deletion to avoid resize churn. This borrows ART's local
capacity adaptation, without claiming to implement CHAMP's bitmap layout.
[ART, section III](https://db.in.tum.de/~leis/papers/ART.pdf)

A later bitmap variant could reduce sparse branch storage further, but adds
population-count indexing, packed-array movement and more representation cases.
Measure occupancy first. Do not trade every insertion for an exact-size
reallocation merely to minimize bytes. Full stored hashes still allow negative
lookups to reject a bucket without decoding unrelated keys.

Acceptance needs cold hit/miss/new-key insertion, capacity transitions, deletion
churn, long collision chains and traversal. Record reserved slabs as well as live
slot bytes: geometric capacities change packing and leave partially filled pools.
Fewer bytes do not necessarily mean fewer IC access charges.

## 2. Put small Radix payloads in the existing private pool

The baseline reserves 25,600,000 bytes for 100,000 minimum-256-byte ordinary
value allocations. Routing already uses private slots. Bonwick's slab allocator
shows the utility of fixed-size reuse for both objects and stateless buffers;
this does not require adopting its object-state caching, concurrency or cache
coloring mechanisms. RSX already has the needed resource-owned pool.
[Bonwick, USENIX 1994](https://www.usenix.org/conference/usenix-summer-1994-technical-conference/slab-allocator-object-caching-kernel)

The candidate keeps the current 16-byte value-link field: distinguish a private
payload address plus initialized encoded length from an ordinary `BlockId`.
Use power-of-two classes 64 through 2048 bytes and the existing ordinary fallback
above that cutoff. The initialized extent includes the payload header and
reference ledger; the logical codec value alone does not determine its class.
Read that extent once through the admitted resource. Preserve reference
attachment/release and private-link lifetime proofs; the slot is not a new
public persistent identity.

This separates a small-payload representation change from node redesign or
in-place replacement. Existing 64-byte nodes and scalar payloads can share a
pool, potentially placing a terminal node near its value. That is a hypothesis,
not a locality guarantee. A special 3968-byte class could use the pool's largest
slot, but creates another class and still fits only one slot per slab; defer it
until large-value measurements justify the added policy. Test exact class
boundaries, reference-bearing values, growth/shrink and reuse in both backings.

## 3. Consume initialized bytes directly and keep fixed bounds visible

Baseline Hash point lookup constructs a temporary vector for leaf groups and
copies all sixteen branch addresses. A borrowed node visitor can inspect the
selected branch or matching hash directly, materializing a mutable node only
when needed. For fixed-width key/value records, a specialized hit path can
decode header, key and value inside one proven initialized extent. Keep
`contains` and misses from eagerly decoding values. Variable-width records need
an extent carried by a trusted link or a separate bounded header step; never
read uninitialized spare capacity to force one read.

This is also a shared-author-API/code-generation question. Prefer the existing
bounded borrowing APIs and tiny constant-offset decoders over a second global
cache. Inspect final Wasm before adding targeted inlining: prior Store decoder
work already removed its own generic calls, while new collection helpers are
separate code. IC instrumentation charges submitted Wasm and bulk-copy length;
the host compiler cannot erase those previously assigned charges.
[Pinned IC instrumentation](https://github.com/dfinity/ic/blob/ef2369f7abab66b2254995e73355002a8130987f/rs/embedders/src/wasm_utils/instrumentation.rs)

Wasmtime's documentation describes sharing some native bounds checks for
constant-offset memory64 accesses using guard regions. This is distinct from
Rust slice checks and from IC metering. It supports inspecting code shape, not
removing source safety checks or assuming every fixed access is free.
[Wasmtime 48 configuration](https://github.com/bytecodealliance/wasmtime/blob/v48.0.1/crates/wasmtime/src/config.rs)

## IC interpretation and decision rule

The local IC checkout is March `60344996`; pinned October `ef2369f7` adds the
mapped-access instruction subtraction that explains the observed 80k/160k
steps. PocketIC 16.0.0's exact replica revision remains unknown; independent
probes establish those deltas for the measured binary. Keep 64-KiB growth pages,
4-KiB source pages and 64-KiB metered regions distinct. A denser layout can make
two reads overlap a stable source page and trigger mapping earlier. This is why
smallest storage and cheapest cold lookup need not be the same candidate.
[Target cost model](2026-10-17-ic-memory-cost-model.md)

The stable Hash hit's 80,472-instruction `get`/`contains` difference is consistent
with an extra mapping charge, but needs the ordered physical trace to attribute
it. Likewise, Radix's key/value scan delta includes decoding and output work,
not only allocation admission. Compare isolated candidates on the unchanged
fixtures, then remeasure the selected combination. Require both body and inner
intervals, population/operation memory, cold calls and shared-scope loops;
preserve lifecycle, ownership and rollback qualification. The previous rejected
inline-cache and eager-window experiments are reasons to measure scope overhead,
not reasons to reject all borrowing or locality changes.

The IC-target researcher reviewed the version, page-geometry and attribution
claims above; this source review does not substitute for candidate measurements.
