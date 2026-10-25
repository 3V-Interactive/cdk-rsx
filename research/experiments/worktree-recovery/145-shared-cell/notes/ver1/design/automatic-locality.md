# Identity and locality in the native Store

The selected Store separates module identity from native allocation. It does not
assign an identity to each collection entry or encode every field. A module slot
identifies an owner-private Data/Children cell; its collections own ordinary
retained nodes and buffers. Store does not depend on Collections.

Module references carry namespace, slot, generation, pointer and binding epoch.
The admitted Wasm Store caches the stable directory address, avoiding a bootstrap
read on each module access. Directory-buffer growth does not move its Box. Slot
reuse and conversion still require generation/epoch checks. There is no 255-module
namespace limit and no manually selected slot number.

Memory's explicit Retained allocator and the SDK's transient allocator claim
64-KiB pages from shared platform authority. There is no fixed scratch-versus-
retained payload partition. Native Heap classes pack allocations; allocator and
page-provider metadata are shared infrastructure, not per-entry Store records.

Current Map/Set use native retained B-tree nodes. Vec/Queue use contiguous retained
buffers. SharedSlice/SharedString pack the shared header and dynamic tail into one
allocation. Reactor stores frame carriers inline; Takt uses a small sorted node
vector. These remove allocations and improve actual charged-region locality.
They do not guarantee workload affinity or compact every large business index.

The pinned Linux runtime meters aligned 64-KiB heap regions. First read/access and
first write are charged independently for each execution; tracking restarts on
each callback. OS 4-KiB pages and Wasm allocation pages are distinct concepts.
Moving a static header can therefore change whole-call costs without changing an
algorithm. The [start-page audit](../../research/experiments/2026-10-20-compute-reset/minimal2-start-page-review.md)
records this effect; the [whitepaper](kernel.md) gives selected measurements.

The allocator is nonmoving. It has no periodic GC/compactor or workload learner.
[Working-set placement](../../memorywhitepaper.md) remains research. A future
independent data-structure crate can choose compact key nodes, separate values,
pools or slabs within its ownership domain, but must expose complete native
layout/interpretation recipes and preserve allocator authority. The removed
encoded Store's allocation-group/resource-pool APIs are not current APIs.

An experimental stable arena now supplies offset/generation block descriptors,
power-of-two allocation classes and reuse. Stable module records attach to the
same Store tree; its directory and attachment metadata remain native kernel
anchors. Store reuses one decoded module value within an actor frame and
publishes each remaining dirty record once at finalization. Stable copies have
a per-call/per-byte charge, independently of heap buffer and stable mapping
costs. Bounded combined header/payload reads avoid a
redundant overlapping read where possible; this is not an affinity guarantee.
Stable SharedCell combines the owning-edge count and encoded mutable record in
one allocation. RRts Takt uses it for nodes, parallel results and trace history,
removing a separate Cell descriptor allocation and its cold transient Box.
One logical payload read replaces the outer-handle read plus payload read; both
older allocations could already occupy one cached 4-KiB segment, so this does
not establish a reduction in physical stable reads or their first-read charges.
Collections choose their read lengths and buffer reuse. Scoped `read_with`
decoding avoids a second buffer/copy; it does not cache stable nodes between
operations. RRts materializes immutable payloads/slices directly into the typed
transient value, and its Takt ownership snapshots copy typed handles/scalars
without another codec round trip. Heap scratch writes remain part of the cost.
Map point access decodes only probed keys and the selected value, rather than every value in each
visited node, and replacement writes only the selected value span. Point search
still reads the complete encoded Map node, including unselected values. Narrower
key/value planes require a different collection layout and scoped exact-span
access; the current fused arena path can copy the preceding prefix too. The
[next layout note](../../research/experiments/2026-10-20-stable-simplification/next-layout.md)
records that cost opportunity and the first-read mapping hazard without claiming
a measured speedup. Stable-specific buffering/metadata are worthwhile when they
reduce total metered instructions; removing machinery is not a separate goal.
The [pinned IC probe](../../research/experiments/2026-10-20-stable-runtime/ic-costs.md)
records the first-read bypass and its execution-local behavior. Stable collections
and RRts pass focused and full-workload correctness checks. Their first Heavy16
baseline is substantially slower than retained RRT: the measured heap trace alone
does not attribute stable source fees or repeated copy/codec work. A conservative
capacity bound rules out page fees as the dominant cost of stable reactor turns;
optimizing stable record access and collection operations remains necessary.
Historical stable/native benchmark
reports retain their original source and are not current collection API docs.
