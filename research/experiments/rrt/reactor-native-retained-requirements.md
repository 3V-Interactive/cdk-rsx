# Reactor direct native retained conversion

This audit follows the user decision to use direct native retained collections
throughout the port. Moving encoded maps to `Storage::Retained` is not the target;
that capability is scheduled for removal, without compatibility aliases. The
already archived encoded stable/retained comparison remains historical evidence.
All source repositories remain read-only.

## Encoded baseline and required operations

The entire durable transport graph is owned by `memory/v1.rs::State`. Runtime
indexes, callback closures, physical permits and scheduler/timer registrations
are transient and rebuilt from it at startup.

This table records the starting representation and the alternatives considered;
the implemented native representation is described below.

| Saved owner | Baseline representation | Required operations | Native candidate |
|---|---|---|---|
| Peer insertion order | `Map<u64, Principal>` | append, ordered values, length; never delete/reuse peers | `Vec<Principal>` |
| Peer registry | `Map<PeerKey, Peer>` | authenticated lookup, insert, narrow cursor/deadline updates, ordered scan for inbox pagination/recovery | ordered `Map<Principal, Peer>` with tracked native child handles |
| Each peer's three outgoing lanes | `Map<u64, SavedFrame>` | append monotonic sequence, read first bounded prefix, retry same prefix, remove acknowledged prefix | segmented native queue with bounded prefix reads/drain; keep sequence identity in frame/lane |
| Each incoming lane | `Map<u64, Incoming>` | append accepted sequence, arbitrary ID lookup/update/removal, ordered diagnostic range, startup scan | native ordered Map, not an ordinary FIFO |
| Completion addresses | `Map<u64, Completion>` | create, arbitrary read/update, fence, take/remove after consumption | native HashMap or Map; ordered lookup is not required by current code |
| Topic subscriptions | `Map<BoundedBytes<512>, Map<Address, ()>>` | exact topic lookup, insert/remove address, atomically take whole bucket at publication | native HashMap with bounded byte key and owning native Set/Map value |
| Pending publications | `Map<u64, Publication>` | append ID, first publication, update/remove, startup scan | native ordered Map initially; queue possible with stable publication IDs |
| Publication recipients | `Map<Address, ()>` | first, remove, length; move whole subscription set without copying elements | native Set or Map<Address, ()> |
| Envelope and completion bytes | inline <=256 bytes or Blob | immutable exact byte creation, bounded read/copy, owning handle moves, final reclamation | compact native small-byte value plus native immutable byte resource |
| Root/peer metadata | encoded module/record fields | counters, timestamps, flags, child attachments, lifetime epoch | Store's tracked native record/cell fields; avoid decoding an entire Peer or State for every queue mutation |

Incoming frames are not interchangeable with a simple FIFO: a blocked/new-reader
frame remains durably stored while other eligible frames can progress. Acceptance
ACKs describe the stored prefix, not the processed prefix. Keep sequence-addressed
lookup/removal even if an internal chunked sparse queue is developed later.

`publish` currently takes a topic's whole recipient handle and attaches it to a
Publication in the same scope. This must stay an O(1) move, not a copy of every
subscriber. Native transient handles must not pin their former persistent owner.
Final detachment must retire nested bytes/collections through Store, and a move
must remain valid until the write scope ends.

## SDK requirements

At the start of this conversion, `Retained` admitted only fixed, reference-free
Copy values. Reactor's SavedFrame, Incoming, Peer, Completion and Publication
could not use it by changing imports. The shared SDK now supplies tracked native
owning handles, explicit generated option/enum slots, bool validation and compact
variable-byte ownership. Ordinary heap pointers and Rust heap containers remain
ineligible as persisted slots. The requirements below explain the boundary that
those mechanisms enforce.

1. **Native value/layout contract.** Support fixed native records with owning
   collection/byte/module handles and compile-time complete representation and
   reference graphs. Typed options and variants need an explicit stable native
   tag/layout. Collection internals must not read vacant/uninitialized value slots
   if these types have invalid bit patterns. Never claim arbitrary Rust enums,
   allocator pointers or heap Vecs are safe merely because Wasm memory survives.
2. **Principal and bounded-byte values.** Provide a compact principal native ABI
   with the same raw-byte ordering as current PeerKey/Address. Incoming Candid
   Principal is converted once at the boundary, not serialized on each lookup.
   Topic keys compare/hash exact bytes and length; no hash-only identity. Their
   existing 512-byte protocol bound remains explicit.
3. **Tracked mutation and retirement.** Native Map/Queue/Vec mutation must maintain
   reference counts/edges when values are inserted, replaced, moved, removed or
   bulk-drained. Removal must distinguish move (`take`) from discard, and caller
   scope finalization still decides final detachment. Child graph checks belong
   at actual edge changes, not every scalar update or lookup.
4. **Variable bytes without codecs.** Native byte resource creation and append
   copy slices directly, not one element API call per byte. Reads should support
   scoped borrowed bytes or one bounded copy for owned async transport. Bytes
   survive KEEP under the exact saved native ABI. Immutable shared handles can
   preserve bytes across queue/completion/publication transitions; never re-encode
   a saved request to retry it.
5. **Collection surface.** Needed now: get/contains/put, narrow in-place update,
   remove/take, first, ordered range/iteration, length, bounded prefix read/drain,
   slice construction and extend. Batch sessions must permit preparing owned
   route/transport arguments before dropping the Store scope; no view crosses
   await and no nested root scope is introduced.
6. **Safe upgrades.** Root signature covers native object/slot/node layout,
   variants, principal representation, collection formats and all child ABIs.
   Saved compatible native objects are adopted directly after contract checks.
   Changed representations require the owning module's explicit conversion;
   do not scan all payloads on every method or silently interpret old bytes with
   a new enum/layout.

## Compact representation direction

A naive direct copy of `Inline(BoundedBytes<256>)` makes every native slot pay for
its maximum length. A frame may carry operation, route and body, so this can
place roughly three 256-byte buffers in each fixed node even for tiny messages.
That would undermine the purpose of native storage.

Prefer a compact fixed handle/small-byte representation, with a measured small
inline threshold (for example around 24–32 bytes) and immutable native byte storage
for larger values. Keep the variant typed and owned. The threshold is a benchmark
choice, not a protocol requirement. Avoid designing transport records around
flattened opaque integers just to bypass native type/ownership support.

Frame read/prepare can still produce the existing owned wire Frame and Candid
Batch at the IC call boundary. No wire change is needed. This necessarily copies
payload bytes into owned asynchronous arguments, but should avoid any extra
internal codec pass, unrelated root scan or allocation for each scalar field.
For fanout, immutable stored payload sharing is a separate opportunity: outgoing
frames may reference the same byte resource safely while owning distinct durable
sequence identities. It must not change the exact retry bytes or release a body
while any recipient still owns it.

## Required qualifications

Keep all existing native and actual IC transport tests: prefix ACK/retry,
reader gating and resume, exact Candid bytes, large batches, callback trap with a
live sibling, never-sent KEEP, failed-contact backoff KEEP, and completion fencing.
Add native ownership tests covering publication's whole-set move, one shared body
referenced by multiple outgoing frames, arbitrary incoming deletion behind a
blocked prefix, and bounded native prefix draining without premature retirement.
Benchmark ordinary and native revisions with the same route payloads, admission,
message topology, scheduler budgets, callbacks and complete workload checks.
Do not conflate native conversion with optional rich tracing or unrelated cleanup
policy changes; preserve source snapshots for attribution.

## Type graph and placement boundaries

Native keys can remain reference-free initially: Reactor uses integer IDs,
principals, Address and bounded topic bytes. Native **values** need owning edges.
Their complete typed child graphs must participate in the Map/Queue object's
root contract, not just a resource-ID visitor. In particular, changing a child's
byte/collection representation must change its parent's compatibility signature.
Reuse finite recursive contract graph construction rather than recursively
forcing ABI constants that cannot terminate on recursive type declarations.

Direct native payload storage consumes the canister's retained Wasm allocation
budget; it does not inherit stable memory's hundreds-of-GiB capacity. This is a
placement property, not permission to drop backlog. If an application needs
larger stable queues/logs, that is a separately typed stable representation with
its own contract. Do not preserve encoded-on-retained as a hidden fallback, and
do not silently move pending frames between representations during an upgrade.

## Implemented native queue primitives

`retained::Deque<T>` and `retained::HistoryRing<T>` use native `T: Retained`
slots. Their root is a compact circular cursor plus a directory of private
segments, targeting approximately 16 KiB each. Growth doubles slot capacity:
a small initial segment may be copied, and a wrapped segmented deque rotates
segment pointers and copies only the split prefix of one segment. Front removal
advances the cursor; it never shifts the remaining queue. A history ring stores
its retention limit separately from physical capacity, so a large declared
history does not allocate all of its slots at construction.

Scoped reader/writer sessions admit the arena once and traverse native slots
without per-element codecs. Scalar prefix disposal advances the cursor in
constant time; owning slots visit only the removed prefix. Both handles support
the same generated `MemoryField` projections as other collections. A native
queue can hold owning native `Cell` or collection handles, whose complete typed
descendant graphs participate in the root contract. Logical insertions/removals
collect edge deltas, applied after the arena borrow; physical moves add no edges.
Reference-free specializations neither allocate an edge buffer nor scan removed
slots. Detached values must be reattached within the enclosing Store scope.

History indices are absolute monotonic sequence numbers. `get(sequence)` returns
`None` for evicted/future entries; pages clamp an old cursor to the oldest retained
entry. Clear preserves the next sequence and removes at most its supplied budget.
Memory capacity remains available for subsequent queue/history reuse.

Initial native tests qualify wraparound, small/segmented growth, reopen, mixed
front/back operations, bounded clear, lazy capacity, zero-sized slots, and
capacity-one history. Owning alias/move/eviction graphs and an ordinary private mailbox module with
generated scoped views, native queues, history and Cells also pass. The append-only
log facade shares this engine without automatic eviction; three additional tests
cover absolute positions, bounded pruning, segment reuse and owning references.
Reactor now uses these primitives and native payload slots as described below;
the collection tests alone do not qualify its actual IC transport lifecycle.


## Implemented and qualified Reactor conversion

The initial Reactor memory contract now declares native collections directly:
peer order is a native Vec, peer heads and incoming indexes are native Maps,
outgoing lanes are native Deques, and completion/publication/recipient indexes
are native Maps. Hot root counters live in a native fixed-layout Cell. Incoming
metadata remains separately addressable, so an earlier blocked message never
requires dropping later messages or evicting pending work.

Frames occupy native slots directly, without a Cell resource per envelope. The
frame header holds sequence, byte bound and required-reader version beside its
immutable payload slot. Generated `Native` enums represent payload variants;
compact `ByteSlot` fields keep up to 32 bytes inline and own immutable native byte
resources for larger values. Parent signatures include slot ABI and all typed
owning descendants. Payload slots lift to handles, and large body bytes are copied
only when the consumer needs owned wire/application bytes. Principal keys use the
shared fixed native Principal carrier. Topic keys keep the existing 512-byte bound
and compare only their logical bytes; no hash-only identity or hidden stable
fallback was introduced.

Positive prefix acknowledgements now discard the corresponding outgoing deque
prefix in one admitted writer session. Slot moves and storage growth do not change
logical owning edges; releases are applied after the native arena borrow. Reader
recovery pages through incoming native indexes only at startup. Normal turns keep
using the existing transient readiness indexes and shared scheduler. Wire format,
reader-version gating, authorization, physical permits, retry identity and exact
payload bytes remain the transport contract. The 21 native tests and fresh
PocketIC 16 lifecycle suite now pass on this representation. The latter covers
callback trap isolation, reader/blocked inbox KEEP, failed and never-sent outgoing
KEEP, 1.899 MB transport payloads and 1,024-frame batches. Both wasm64 fixtures
share one unchanged source receipt; see `qualification/reactor-native-build.json`
and `qualification/reactor-native-ic.json`. Matched throughput/instruction results
remain a separate qualification; no speedup follows from these correctness tests.
