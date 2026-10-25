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

The stable arena uses offset/generation identities and class-local slabs.
Each power-of-two class reuses its free blocks or fills its own slab; small
headers and payloads share one segment. Stable module records attach to the
same Store tree, whose directory and attachments remain retained kernel anchors.
Store reuses a decoded module value within one frame and publishes dirty records
before the arena's final dirty-span flush. Collection `Edit` still publishes on
Drop into the coherent arena bytes.

The owner-page experiment gives each stable Map/Set a lazy 16-byte
`AllocationGroup` handle. Its 24-byte side record tracks a fixed slot span,
partial-page list and live count; nodes occupy exclusive aligned 4-KiB pages
with a 64-byte prefix. A 1,016-byte node rounds to 1,088 bytes including its
allocation header, packing three per page. Node reads do not consult side
metadata. Full/partial transitions use a bitmap and direct links, and an empty
page returns immediately to the arena for another owner. Empty groups retire
their metadata after their values and nodes. Large nodes above 4,016 bytes use
ordinary full-page allocations. This reserves no 64-KiB extent for tiny trees.
Source policies and the `RSXGRP01` format describe the changed carrier and header
interpretation; no compatibility reader accepts the former prototype.
The [experiment record](../../research/experiments/2026-10-21-db-layout/innodb.md)
separates the read-trace diagnostic from pending complete workload qualification.

The default cache holds at most 256 initialized 4-KiB segments (1 MiB of payload
plus metadata). A miss reads one whole segment; mixed offset hashing and FIFO
eviction reuse coherent header/payload bytes. Pinned immutable views survive
nested reads; an all-pinned miss uses scoped uncached scratch. `read_with` lends
a segment slice directly when the range fits, otherwise assembling scratch.
An active same-segment header/payload read uses one pin and cache lookup to
validate the allocation and lend the requested bytes. It removes duplicate
local work; the cache's physical fill and mapping policy are unchanged.
Dirty eviction/finalization flushes each segment's minimum/maximum dirty span,
which may include gaps. A bounded `Vec<u64>` stages each dirty resident key once,
without extra Rc pins. Eviction swap-removes and repairs the moved key's index;
finalization visits dirty keys only, leaving clean resident metadata untouched.
Only clean segments survive committed write frames.
Segment payloads now occupy slots in exact 64-KiB backing allocations, with
control metadata outside. Sixteen default 4-KiB slots share one IC-native page;
a slot's first lease initializes that slot, not the whole pool. A view pins its
slot lease. Eviction reuses both an unpinned segment's unique Rc control and its
initialized payload, clearing dirty tracking and refilling before publishing the
new key. It avoids control allocation/free and payload zeroing; failed refills
publish no entry. All-pinned misses use callback-local Vec scratch.
Queries discard on exit without flushing; raw unscoped mutation invalidates
clean aliases, and provider/root teardown discards all cache backing before KEEP.
Stable bytes remain authoritative without that cache. The cached bytes are
separate from frame-local decoded module values.

Cell borrow bookkeeping holds four distinct live allocation identities inline,
with growable overflow and shared reader counts. Empty overflow backing is
released immediately, even if inline guards remain. Allocation exclusion,
ContextLoan checks and frame epochs remain; four entries are not a guard limit.

SharedCell packs a shared mutable record's u64 owner count and encoded payload
in one stable allocation behind one Block. Takt uses it for live nodes, parallel
results and history, removing the outer Cell-descriptor allocation and cold
materialization. Payload guards still decode directly on access. They share
Cell's allocation-loan table; nonfinal count updates can coexist with payload
guards, while final retirement requires exclusive allocation access before
retiring nested owners. This does not establish fewer physical cache fills:
the previous two allocations could already share one 4-KiB segment.

RRts still uses compiled positional codecs. Immutable payloads/slices materialize
directly into typed transient values; Takt ownership snapshots copy handles and
scalars without another codec round trip. Structural Map/Set reads decode directly
from scoped provider bytes into owned entry/child vectors with capacities taken
from the validated header. Missing-key insertion reuses that decoded root;
iterator frames retain owned encoded bytes because they outlive a provider visit.
Map point access decodes only probed keys and the selected value, but still
requests the complete encoded node.
Replacement writes only the selected value span into the cache; provider flush
cost depends on the segment's combined dirty extent. Narrower key/value planes
would require a different collection layout. The
[next layout note](../../research/experiments/2026-10-20-stable-simplification/next-layout.md)
records the earlier prefix-read backend's cost opportunity; those exact read
paths are historical. The separate pointer-free native `Plain` proof supplies
no new stable Map implementation. Stable access changes are selected on complete
instructions with explicit latency and memory tradeoffs while protecting native
RRT. Actual-main stable instructions fall 11.29975047% versus the 621.396B
SharedCell control, with lower admission/receipt p50, p95 and maximum latency,
fewer calls and lower heap-page charges and stable capacity. Complete-entry
maxima still rise; whole-workload improvement is not a per-entry budget guarantee.
The [pinned IC probe](../../research/experiments/2026-10-20-stable-runtime/ic-costs.md)
records the first-read bypass and its execution-local behavior. The selected
main stable artifact passes the matched full workload and all five lifecycle
checks; actual-main native exactly retains the protected vectors and passes its
five lifecycle checks. See [combined qualification](../../research/experiments/2026-10-20-stable-working-set/integrated.md).
Earlier median regressions retain their historical artifact scope; component
gains are not added to the new combined measurement.
First-read bypass avoids a source-mapping path, while API/copy, heap destination,
buffer initialization and codec/loan work still cost. See
[direct pricing](../../research/experiments/2026-10-20-stable-working-set/page-pricing.md).
Historical first-baseline traces and capacity bounds retain
their exact artifact scope; they do not attribute this backend's stable source
fees, copies or computation. Historical stable/native benchmark reports remain
evidence, not current collection API descriptions.

The opt-in `stable-page-reuse` diagnostic observes physical provider traffic in
a controller-turn subset of an IC execution. Its bounded 64-KiB repeat counts
do not show whether the same bytes were copied; observed 4-KiB novelty/overlap
helps distinguish new chunks within an already touched region. Incomplete
history remains unknown. Neither proves IC mapping, whole-execution first
access or fees. Counters and observer overhead are absent from ordinary builds.
The historical dense-era artifact `80ed163a` observed 32 turns and 1,020 successful
4-KiB reads, all wholly novel within their observed turn, with no prior overlap
or unknown history. Its 825 repeated 64-KiB read-region occurrences therefore
accessed distinct observed 4-KiB chunks within those intervals. Summed final
read/write overlap covered 918 4-KiB granules, including later writes. These are scoped
traffic observations from that partial capture, not the combined artifact's
Heavy16 traffic, execution-level IC eligibility or fee attribution;
see [diagnostic evidence](../../research/experiments/2026-10-20-stable-page-reuse/README.md).
