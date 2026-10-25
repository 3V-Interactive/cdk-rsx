# Prototype storage format

This document describes the implemented prototype in `storage.rs` and its
`storage/` modules, not every feature proposed in the parent whitepaper. It
manages one resource namespace over byte-addressed backing supplied through
`Memory`. The IC profile uses `HybridMemory<RetainedMemory, StableMemory>`;
native hybrid tests pair two `VecMemory` backings. Single-arena collection tests
use `VecMemory` directly. It contains no IC async runtime.

## Persistent layout

All integers are explicit little-endian bytes. Native Rust layout, pointers,
`TypeId` and destructors do not define the format.

| Region | Representation |
| --- | --- |
| Retained bootstrap | 16 KiB; `ICRMEM07`, format 7, both allocator states/counters, 128-bit kernel namespace, backing capabilities, owner-index anchor and free-descriptor head |
| Stable anchor | 16 KiB; `ICRSTB01`, format 7 and the same kernel namespace; present when stable storage is supplied |
| Descriptor locator | Opaque resource slot directly encodes a retained descriptor-page allocation and a position within it; no descriptor lookup index |
| Descriptor page | 64 records × 224 bytes in a normal system allocation |
| Resource descriptor | Identity, owner, placement, lifecycle, type/schema, root, length, revision, allocation/retention/retirement links and immutable reference depth |
| Arena | Each backing has independent 12 KiB allocation metadata + 1 MiB allocation-space units |
| Live allocation starts | 512-byte bitmap at arena metadata offset 8256; one authoritative bit per 256-byte allocation-space granule |
| Buddy block | Power-of-two extent from 256 bytes through 1 MiB; 96-byte header, remaining bytes available to its resource |
| Retention ledger | Per-resource compressed binary trie, keyed by target resource serial; counted 64-byte leaf records also linked into the target's incoming list |
| Owner metadata | Sparse owner index; persistent retirement head and resource-kind index for direct catalog lookup |
| Allocation-group control | 144-byte payload in one 256-byte block: role, live/reserved accounting and 13 private free-list heads |

The two backings share one namespace and descriptor space. Descriptor pages
and allocator free-list heads live retained. The stable anchor binds the second
image to the same namespace. Format requires both images empty; open validates
the exact backing configuration and rejects a missing or mismatched image.
Earlier prototype formats are rejected, with no compatibility
reader or migration layer.

Each resource descriptor persists its `Storage` value. All allocations belonging
to that resource—including retention-trie and group-control blocks—use the
selected backing. Root/catalog records are resources and obey this rule too.
`BlockId.offset` uses its high bit for the stable tag; the remaining 63 bits are
a byte offset inside the selected physical backing. This is an internal routing
encoding, not a raw host pointer. Each backing is bounded below the tag bit.
`ResourceId` remains storage-independent, so parent/child handles work across
arena boundaries without another namespace lookup.

Descriptor slots are opaque persisted locators. Their high bits encode the
immutable retained descriptor-page block location in 256-byte units; the low six
bits select one of its 64 records. Resolving a slot uses checked arithmetic and
validates the page as a kernel system allocation. It needs no directory traversal
or scan, regardless of resource count. This is not a native pointer or a caller-
chosen slot number. Nonreused serials distinguish later occupants of reused slots.

Capacity follows physical memory, checked arithmetic and nonwrapping counters,
rather than a 65,536-resource cap. Reclaimed slots are reused before another page
is allocated. Descriptor pages and separately indexed owner/kind records remain
allocated; their footprint follows the metadata high-water mark. Owner/kind
indexes use exact-u64 Patricia paths bounded to 64 branches plus a leaf. Large
representable capacity is not the same as a qualified practical deployment size.

Every allocated block belongs to one resource's intrusive allocation list.
Descriptor pages are kernel system allocations, outside application resource
lists. Free buddy blocks are held in doubly linked size-class lists, either the
global lists for its selected arena or private lists belonging to one allocation group. Splitting and
coalescing take at most twelve levels. Coalescence never crosses a group boundary
until a free fragment is returned to the global pool. Freed small allocations can
then coalesce into larger reusable extents; memory is not partitioned permanently
by collection or size class. Physical memory is grow-only.

The buddy tree controls free-space placement, splitting and coalescing. A
separate live-start bitmap authorizes allocated block headers. Initialization
sets a block's bit only after writing its header and requested payload; release
clears it before returning the extent to the allocator. These common paths also
cover system allocations, group controls and retention metadata. Interior bytes
left by a freed block do not acquire authority when a larger containing extent
is reused. The bitmap fits inside the existing arena metadata prefix; it does
not add a separate allocation or change the arena stride.

One allocation can hold at most `storage::MAX_ALLOCATION` bytes (1 MiB minus the
96-byte header). Large payload modules use chunks. A new arena initializes a
bounded metadata prefix; allocation initializes only its requested payload.
Physical growth requests one arena at a time, with the backing implementation
responsible for rounding to its physical growth unit. The helper
`storage::allocation_capacity(minimum)` returns usable capacity in the selected
buddy class after subtracting its header, so collection reservations need not
accidentally trigger the next class.

## Collection-controlled placement

`new_group(resource, role)` automatically creates an allocation group. Roles are
`General`, `Index` and `Payload`; independent groups remain independent even when
their roles match. `alloc_in(resource, group, len)` allocates from that group's
free fragments. Ordinary `alloc` uses the global pool. These are kernel allocation
groups, not any of the 255 optional stable-memory-manager virtual memories.

A group's first extent is 1 KiB unless its allocation needs a larger block.
Refills grow to 4 KiB once assigned capacity reaches 4 KiB, to 16 KiB at 32 KiB,
and to 64 KiB at 128 KiB. Requests larger than the policy target receive a suitable
larger buddy extent. There is no fixed page-sized reservation for every tiny map,
and many groups can fit within one arena. Groups share the existing allocator;
they have no independent 255-slot directory limit.

The kernel stores group membership in the spare allocation-header words. A
control flag distinguishes allocator metadata from user blocks: public writes to
controls and assigning controls as resource roots return `WrongKind`. Resource
ownership and allocation incarnations are checked before group operations. Free
fragments are exclusively assigned to one group until returned to the shared pool.

`trim_group(resource, group, budget)` returns at most `budget` free fragments
without moving live blocks. Normal deallocation immediately returns at most one
fully free fragment of at least 64 KiB; freeing the group's final live allocation
also returns one fragment. Other free fragments remain available for group reuse
until trimmed or reclaimed. Reclamation drains them with bounded work before
freeing their control. See [allocation groups](allocation-groups.md) for the
placement contract and measured layout examples.

Placement is separate from representation. Collections can keep key/index bytes
in one group and payload bytes in another and read checked subranges. Exclusive
extents improve locality opportunities, but metadata reads, alignment, small
shared pages and query access patterns still matter; there is no blanket guarantee
of fewer physical pages or IC instructions.

## Identity and authority

The opaque public `ResourceId` contains a 128-bit `StoreId`, a reusable 64-bit
slot and a never-reused 64-bit serial. Its codec is 32 bytes. Store-local stored
links remain 16-byte slot/serial pairs and are qualified with the current kernel's
namespace when decoded; public collection handles preserve the full namespace.
Descriptor access checks that namespace before descriptor resolution or read-cache use.

`Memory::fresh_store_id` supplies the namespace at format time. Native backends
use system entropy; the IC hybrid backings validate the same configured domain. The 16-byte
namespace is persisted at bootstrap offset 128. Formatting rejects nil identities
or a disagreement with `expected_store_id` before writing; reopening rejects a
nil namespace or an unexpected backend domain. Independently importing an image
requires an explicit namespace/rekey policy because bytewise copying preserves
its namespace.

`BlockId { offset, incarnation }` distinguishes reuse of a local physical
allocation and is always used with a qualified resource. Runtime `AllocationGroup`
tokens also contain that full resource identity. Their two-word local encoding is
only meaningful together with the resource that owns the collection metadata:
`AllocationGroup::from_words(resource, words)` restores this context, and use
checks ownership/incarnation again. Swapping complete runtime group tokens across
stores or resources fails even if their local offsets happen to match.

Both serial and incarnation counters fail before overflow. The IC restores
counters together with the rest of memory when an execution traps; native
recovery tests must likewise restore the complete host execution state.

Access checks the full resource identity, owner and active lifecycle. Collection
modules additionally check their kind and schema. Resolving a public physical block
checks its backing, arena, header format, allocation order and alignment,
live-start bit, incarnation, resource membership and payload bounds. Ordinary
checked block access does not walk buddy ancestors. Trusted collection-private
links use the separate proof boundary described below. The live-start bit rejects a stale
interior header even when those old bytes still resemble a valid allocation.
Checked facts may then be reused within the cache lifetimes described below.

`Store::read(owner, ...)` supplies immutable access. `Store::write(owner,
...)` supplies the write capability for that synchronous command. Numeric owner
selection is a trusted low-level interface; application modules should expose
private bindings instead of arbitrary owner selection. This is an architectural
boundary within a canister, not protection from malicious native code.

Metadata replacement cannot change kind or schema. Published roots must identify
an allocation of the same resource. Allocation, payload writes, freeing,
retirement and retention changes advance the current resource revision. A caller
cannot restore an older revision through `set_meta`. Revisions conservatively
invalidate cursors and are not a substitute for application validation.

Schema shapes, codec bounds and fixed collection layouts belong in types,
derives and build checks. The actual installed format, changing identities,
liveness, bounds, ownership and revisions remain runtime facts. Cache reuse
removes repeated work only while the relevant facts remain valid.

## Shared collection access

`StoreRead::with_read_bytes` lends a checked byte window to a callback; omitting
the range selects the complete allocation. `read_block_with` and
`read_entire_block_with` decode an owned result through this interface. Direct
backings such as retained memory lend bytes without copying them. Stable memory
copies into reusable scratch owned by the current `Read` or `Write` scope.
The scope lends scratch without keeping its `RefCell` borrowed, so nested reads
are supported. After a callback, the largest available scratch buffer is retained
for reuse until the scope ends. Scratch is temporary workspace, not a payload
cache: subsequent reads obtain the current bytes again.

Collections with a bounded node format use `with_bounded_block_bytes` or
`read_bounded_block_with`. These check the actual allocation length against the
format's minimum and maximum before lending bytes or growing scratch. This keeps
a malformed length from causing a copy or temporary allocation larger than that
format permits. Borrowed byte slices cannot escape the callback. Mutable access
remains explicit; a borrowed read is not a persistent Rust reference.

`alloc_initialized(resource, len, prefix)` initializes the supplied prefix while
allocating and zeroes the remainder of the requested `len`. It does not first
zero that prefix and then overwrite it through a second public mutation. Buddy
class slack beyond `len` is not exposed as payload. The allocation still updates
ownership, allocation accounting and the resource revision normally. Grouped
allocation currently uses `alloc_in` followed by explicit payload writes.

`write_blocks(resource, writes, meta)` publishes explicit payload ranges and
optional collection metadata. It validates the active resource once, then each
allocation identity, permission and range before writing any payload. A changed
root must belong to the same resource and cannot be a group control; kind and
schema cannot change through metadata replacement. The ranges are written in
order, and one revision is published for the batch. The metadata write covers
only the suffix from its first changed word through the revision, preserving
unrelated ownership, allocation and retention fields. Internal descriptor updates
similarly write only the enclosing range of changed words when their previous
descriptor is cached.

`write_block` and `set_meta` use this same publication path. Collection adapters
forward `write_blocks` so they preserve the batch rather than expand it into
individual writes. A batch is not a local transaction or an entire collection
operation: allocation, freeing, reference maintenance and additional explicit
batches can each advance the revision. Collections finish publication explicitly;
no destructor commits buffered changes.

## Compiled objects and private collection links

`Codec::OBJECT_SIZE`, `OBJECT_ALIGN` and `OBJECT_CONTRACT` describe a separate,
explicit persistent object ABI. `encode_object` and `decode_object` operate on
that representation. Canonical `encode`/`decode` remain the value format for Map
keys/values and general variable payloads; keeping both is a representation choice,
not support for an old Store format. Neither representation stores Rust pointers
or relies on native struct layout.

The derive lays out fixed record fields in generated-name-ID order using explicit
little-endian encodings, alignments of 1, 2, 4 or 8, and compile-time offsets.
Padding is zeroed when writing a complete object and is not application state.
Small bounded strings/bytes with bounds at most 256 use a `u32` length followed by
their reserved byte capacity. Records are fixed only when every field is fixed;
any variable member selects canonical encoding for the entire record. There is
no fixed-prefix/variable-tail record implementation yet. Arrays, tuples, options
and enums compose their supported explicit object layouts; tagged unions reserve
an aligned payload slot and use a four-byte discriminator.

Cell and versioned module records use the compiled object representation when
available. The saved object schema incorporates its representation contract;
the actor root catalog stores `OBJECT_CONTRACT`, including recursively referenced
representation contracts. A public handle still carries full Store identity and
resource generation. Within a read/write scope, object admission checks resource
identity, ownership, lifecycle, kind, schema, logical length and root allocation.
Its cache stores validated offsets and identity, never a pointer or payload
snapshot. Mutations that change those facts invalidate admission. Backing growth
cannot leave a cached Rust slice pointing into an old native allocation.

Generated field getters use the compiled offset after admission. Retained memory
lends only that field range; stable memory copies only that range into scope
scratch. Fixed fields whose reference depth is zero have narrow setters: stage
the field encoding, write its slot and publish the resource revision. Setters for
reference-bearing fields, and all fields in variable records, use whole-record
replacement and retention accounting. Full `get`/`edit` operations remain explicit.

The sequence engine admits its public resource, then traverses private links under
its own structural invariants. A private link is an eight-byte tagged backing
offset; it has no exported incarnation and never becomes an application handle
or retaining edge. `read_private_block`, `with_private_bytes` and
`write_private_blocks` are unsafe trusted implementation boundaries. The collection
must prove allocation liveness, ownership, range and the absence of stale links
across release/reuse. Backing address/tag arithmetic and physical bounds remain
checked. Reads do not repeatedly decode allocator headers. Public identity,
kind/schema checks and cursor revision checks remain in force. Freeing a private
block resolves its current incarnation and uses the existing checked allocator
release path. No borrowed slice survives allocation or mutation.

Deque, Queue, HistoryRing and AppendLog share this engine. Its header is 64 bytes,
its radix-32 node is 256 bytes and each chunk has 16 bytes of next/previous links.
A fixed object no larger than 64 bytes occupies exactly `OBJECT_SIZE` bytes per
slot, without an encoded-length word. A `u64` chunk therefore has a 272-byte
payload (16 + 32 × 8). Other small variable encodings retain length framing;
large values use external bounded canonical encodings. Indexed reads, linked
cursors, reference-bearing values, growth and prefix reclamation remain supported.
The blocks still use the shared buddy allocator and its 96-byte allocation headers;
compact links are not a new slab allocator or a promise of zero metadata cost.

## Write scopes and failure handling

`Store::write` owns access, coherent caches and deferred disposal. It has no undo
journal, command marker, poison state or savepoints. Persistent mutation errors
trap immediately; the IC restores both arenas and all earlier successful writes
in the execution. Native recovery tests supply a whole-image host snapshot.
Ordinary domain errors do not undo earlier writes. Pure Cell/record edits may
reject before writing their detached snapshots. Validate business conditions
before persistent mutation. No persistent writes happen from Rust `Drop`.

`Memory::write` must be all-or-nothing for an individual failed write. Native
process-crash durability is outside this implementation's contract.

## Retention and bounded reclamation

Creating a module establishes its protected owner-root anchor before running
the initializer. Subsequent resources under that owner participate in automatic
graph lifetime accounting. Persisting a handle pins its target. Removing its
last persisted reference, or leaving a new resource unattached at scope
finalization, makes it eligible for retirement. Moving a handle between containers in one command
preserves it; a Rust copy of a handle alone is not a durable pin. Shared children
survive until the last pin disappears. Finalization examines only touched
candidates.
`Module::update` performs up to eight reclamation work units before the user
operation; installation drains its root's retirement queue before returning.
Physical cleanup follows counted edges in bounded steps, without decoding
application values or tracing the Rust heap. Idle canisters may retain queued
physical garbage until another update or optional reclaim operation; it is not
an additional application root. Raw unrooted owners retain explicit lifetime
APIs. Actor mode rejects other owners and independent named roots.


Persisting a typed handle establishes counted retention edges through the codec
visitor. Multiple keys or values referring to the same target count separately.
Removing one occurrence releases one count. Edges may cross retained/stable
storage in either direction, but cross-owner edges are rejected. Source-owned
trie nodes use the source resource's storage; inbound counters live in shared
retained descriptors. Cycle checks therefore traverse both arenas when necessary.

Generated contracts can supply `Codec::REFERENCE_DEPTH`: scalars are zero,
record depth is the maximum member depth, and a typed resource adds one level to
its contents. `create_ranked` saves this immutable `Option<u32>` in descriptor
word 216 (`u64::MAX` encodes unknown). A ranked source may retain only a known,
strictly lower-depth target. The actual descriptor comparison rejects forged or
mismatched handles with `InvalidInput("retention depth")`. It needs no cycle
traversal and cannot silently fall back when the rank relation is invalid.

Unranked resources retain an exact fallback. Their compressed outgoing trie gives
at most 64 branch decisions for lookup/adjustment; every distinct edge also links
into its target's incoming list. Before adding `source -> target`, the kernel
walks the source's reverse ancestry, looking for the target. Detached sources and
leaf targets have direct safe paths; an existing edge only changes its count.
An unranked source can also link directly to a ranked target: its strictly ranked
descendants cannot lead back to the unranked source. For remaining unranked-to-
unranked links, the fallback admits at most 1,024 distinct ancestors and 4,096 incoming edges,
then traps with `BudgetExceeded`; the enclosing IC execution rolls back. Direct self-retention is rejected.
Incoming indexes exist for ranked and unranked resources alike, supporting mixed
ancestry and bounded disposal. Logical links inside NodeStore are nonretaining
node addresses, not edges in this acyclic resource graph.

`retire(resource)` rejects incoming references with `Busy`; the resource remains
live. After successful retirement, normal reads/writes reject it. `inbound_refs`
allows a maintenance driver to check eligibility before attempting a mutator;
a mutator failure traps immediately and cannot be caught as an ordinary result.

`reclaim_step(budget)` processes the current owner's persistent queue. One unit
releases a counted outgoing edge and its at-most-two trie blocks, frees one normal
allocation, returns one group free fragment, frees an empty group control, or
releases the completed descriptor slot. Group controls precede their members in
allocation time, so reverse allocation-list reclamation reaches members first.
A control is freed only after its live count and reserved capacity reach zero.
Edge release precedes
payload/allocation cleanup. No application value decoder is called. A zero result
with a nonzero budget means that owner's queue is empty. Other owners' queues do
not need to be scanned. Reopening follows the saved owner metadata directly; it
does not reconstruct queues by walking retirement records.

`dispose(resource)` explicitly requests recursive disposal. Its persisted flag is
sticky. An unreferenced disposal request or a disposal-marked resource's final
unpin adds a scope-local candidate. At finalization the kernel queues retirement
only if that candidate is still active and unreferenced. Removing then reattaching
the same child in one command therefore preserves it. Finalization checks only
that scope's deduplicated candidates;
it does not walk descendants. Explicit `retire` remains immediate.

Reclaiming a disposed parent propagates disposal to each released target.
Shared descendants remain usable while referenced; the same finalization rule
handles their final release. The bounded persistent queue resumes this work across calls
and reopen. A resource already
partially reclaimed through plain retirement cannot later be changed to recursive
disposal: earlier child edges may already be gone. Ordinary `retire`
retains its one-resource semantics, and dropping/removing an unmarked handle
still does not infer that its target should die. No tracing GC or payload decoder
is needed.

## Caches and measurement

`Store::open` validates fixed bootstrap/secondary anchors and scalar geometry.
It scans no descriptor pages, resources, catalogs or retirement backlog.
Descriptor pages and owner/kind index paths are resolved and checked lazily.
Store-lifetime caches hold up to 64 validated descriptor-page locations, 64 owner
metadata locations and 64 arena bases. These locations never move or free.
An arena cache miss checks the persisted arena count and magic; its live-start
bits are read separately and are never cached at Store lifetime. Persistent
owner/kind indexes locate catalogs without scanning unrelated resource slots.
Reopening constructs fresh caches. Host rollback restores the whole execution,
including its transient state; the Store has no independent cache rollback
protocol. This is local checked access, not a comprehensive corrupted-image
validator.

Each immutable `Read` view may cache 64 resource descriptors and 128 allocation
headers, with a separate bounded cache for admitted fixed objects. Keys include full resource/block identities. A mutable Store borrow
cannot coexist with this view, so no writes or allocation reuse can invalidate
its facts. A `Write` view also caches 64 coherent descriptors and 128 checked
allocation access facts. It caches allocation lengths and control permissions,
not mutable allocator-list links. Descriptor updates refresh the cache, and
access still validates current resource identity, owner and lifecycle. Freeing
a block removes its exact resource/block identity from the access cache;
promotion to group control invalidates that block's cached permission. Disjoint
allocations keep their validated facts across splits, coalescing and reuse.

All these bounded caches keep their first entry inline and use an ordered
`BTreeMap` for additional entries. A one-entry cache needs no heap allocation;
larger working sets retain logarithmic lookup rather than a full fixed-array
scan. The first entry stays until invalidated or the cache is cleared. Read and
write access caches end with their scope and store no payload snapshots. Benchmark
a whole batch and independent read closures separately; cached validation is
not free cross-message query warming.

`Stats` aggregates both arenas and reports physical capacity, logical arena extent, active/retired resources,
allocated blocks and size-class bytes, descriptor pages, arena count, allocation
group count and group-assigned bytes. Allocated bytes include headers and slack,
as well as kernel descriptor pages and group controls. `group_reserved_bytes`
includes both live and free fragments assigned to groups and overlaps allocated
bytes; do not add those two figures. Retired allocations remain charged until
physical reclamation. Free capacity and live payload bytes are different quantities.
`Store::storage_stats(Storage)` returns physical bytes, logical bytes and arena
count for the requested backing independently.

The native tests cover write-failure injection, caught errors/panics, aborted
handle escape, stale identities and interior headers, owner/extent isolation,
mixed-size reuse, batch prevalidation, cache coherence, retention cycles/counting,
resumable cleanup and reopen. Native timings and byte counters are not IC
instruction or cycle measurements.
