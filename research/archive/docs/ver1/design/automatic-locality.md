# Identity and locality in the native Store

Store's Nyxus and Hylix engines share module identity and scoped access. Nyxus
separates module identity from native allocation. It does not
assign an identity to each collection entry or encode every field. A module slot
identifies an owner-private Data/Children cell; its collections own ordinary
retained nodes and buffers. Store does not depend on Collections.

Module references carry namespace, slot, generation, pointer and binding epoch.
The admitted Wasm Store caches the stable directory address, avoiding a bootstrap
read on each module access. Directory-buffer growth does not move its Box. Slot
reuse and conversion still require generation/epoch checks. There is no 255-module
namespace limit and no manually selected slot number.

Nyxus's explicit allocator and the SDK's transient allocator claim
64-KiB pages from shared platform authority. There is no fixed scratch-versus-
retained payload partition. Native Heap classes pack allocations; allocator and
page-provider metadata are shared infrastructure, not per-entry Store records.

Nyxus Map/Set use native retained B-tree nodes. Vec/Queue use contiguous retained
buffers. SharedSlice/SharedString pack the shared header and dynamic tail into one
allocation. Reactor stores frame carriers inline; Takt uses a small sorted node
vector. These remove allocations and improve actual charged-region locality.
They do not guarantee workload affinity or compact every large business index.

The pinned Linux runtime meters aligned 64-KiB heap regions. First read/access and
first write are charged independently for each execution; tracking restarts on
each callback. OS 4-KiB pages and Wasm allocation pages are distinct concepts.
Moving a static header can therefore change whole-call costs without changing an
algorithm. The [start-page audit](../../../../experiments/2026-10-20-compute-reset/minimal2-start-page-review.md)
records this effect; the [whitepaper](kernel.md) gives selected measurements.

The allocator is nonmoving. It has no periodic GC/compactor or workload learner.
[Working-set placement](../../../../experiments/memory-layout/whitepaper.md) remains research. A future
independent data-structure crate can choose compact key nodes, separate values,
pools or slabs within its ownership domain, but must expose complete native
layout/interpretation recipes and preserve allocator authority. The removed
encoded Store's allocation-group/resource-pool APIs are not current APIs.

Hylix uses offset/generation identities and class-local slabs.
Each power-of-two class reuses its free blocks or fills its own slab; small
headers and payloads share one segment. Hylix module records attach to the
same Store tree, whose directory and attachments remain retained kernel anchors.
Store reuses a decoded module value within one frame and publishes dirty records
before the arena's final dirty-span flush. Collection `Edit` still publishes on
Drop into the coherent arena bytes.
The allocator's disposable inline decoded anchor holds frontier, generation
and bins. A write frame publishes common fields and changed classes once after
retirement and record publication. Unscoped mutations publish synchronously;
discard invalidates this metadata along with the byte cache. Opening reads a
fixed 1,352-byte prefix, independent of live allocation count.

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
scalars without another codec round trip. Map/Set insertion uses encoded live
prefixes and shifts key/value/child planes without materializing unchanged
owners. One read-only search retains the leaf and only the ancestor suffix that
must absorb splits. Overflow is temporary; splitting upward publishes only
bounded nodes after provider loans end. Splits move exact encodings; newly
encoded spans start zeroed. Removal,
rotation and merging also move unchanged encoded planes and reuse root/sibling
workspaces. Only the returned row and comparison keys decode; retirement and
typed conversion still materialize consumed/constructed owners. Iterator frames
retain encoded bytes because they outlive a provider visit.
Nodes pack live keys, live values and branch-only children after the header.
Structural writes and iterator copies omit spare capacity. Node allocation
sizes, the 31-key limit and the FIFO segment policy remain; there is no owner
chunk allocator or CLOCK policy in the selected implementation.
Queue growth and Vec shifts use checked `Storage::copy_bytes`, with same-segment
memmove or bounded scratch across segments. It moves owning encodings without
sharing/retirement and marks only destination bytes dirty. This reduces local
copies and checks; it does not promise a different number of charged regions.
Map point access decodes only probed keys and the selected value, but still
requests the complete encoded node.
Replacement writes only the selected value span into the cache; provider flush
cost depends on the segment's combined dirty extent. Keys and values occupy
separate live planes within one fixed node, not separately allocated pages. The
[next layout note](../../../../experiments/2026-10-20-stable-simplification/next-layout.md)
records the earlier prefix-read backend's cost opportunity; those exact read
paths are historical. The separate pointer-free native `Plain` proof supplies
no new stable Map implementation. Stable access changes are selected on complete
instructions with explicit latency and memory tradeoffs while protecting native
RRT. Actual MAIN selects bottom-up single-search insertion. Hylix
4698ffea uses 382,011,879,541 complete Heavy16 instructions
/66 rounds, 2.40% below previous removal MAIN's
391.405B /66, with admission latency changes +0.6/+0.6/+1.2s and
+6,225,920 additional grown stable bytes. Nyxus 43e09f4f
retains 105,264,785,076 /49 and every protected replicated
workload vector. Both exact artifacts pass their five lifecycle gates.

The single search keeps the leaf and only the ancestor suffix needed to absorb splits, and ends provider loans before encoding or writes. Persisted
node sizes/capacities, allocator classes and Storage APIs are unchanged. Separate
ascending-map screens save 35.90% at 3M rows but cost 3.09% more at 300k; they do
not establish a general lookup improvement. Smaller leaves, dense controls and
both leaf/insertion combinations remain unselected. See
[final qualification](../../../../experiments/2026-10-21-hylix-bottomup/README.md)
and [map tradeoffs](../../../../experiments/2026-10-21-hylix-map-mutation/results.md).
The [previous layout experiments](../../../../experiments/2026-10-21-db-layout/README.md)
saved 6.73140% before naming, with a separate 1.9265% populated-map cost increase.
Component gains are not added and old map-screen results do not qualify an
unrun renamed artifact. The [pinned IC probe](../../../../experiments/2026-10-20-stable-runtime/ic-costs.md)
records the first-read bypass and its execution-local behavior.
First-read bypass avoids a source-mapping path, while API/copy, heap destination,
buffer initialization and codec/loan work still cost. See
[direct pricing](../../../../experiments/2026-10-20-stable-working-set/page-pricing.md).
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
see [diagnostic evidence](../../../../experiments/2026-10-20-stable-page-reuse/README.md).
