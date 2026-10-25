# Prototype storage format

This document describes the implemented prototype in `storage.rs` and its
`storage/` modules, not every feature proposed in the parent whitepaper. It
manages one resource namespace over byte-addressed backing supplied through
`Memory`. The IC profile uses `HybridMemory<RetainedMemory, StableMemory>`;
native hybrid tests pair two `VecMemory` backings. Single-arena collection tests
use `VecMemory` directly. It contains no IC async runtime. This isolated ranked-graph-pool branch implements fresh Store format 12. It
has native qualification only; selected main and the linked actual IC controls
remain format 11. The collection representations below are unchanged.
The shared free-list heads retain their known-singleton flag. The preceding format 11 omitted
reverse cycle-check links for ranked targets while preserving exact incoming
counts and outgoing counted edges. Its dedicated lifecycle evidence is in the
[ranked-edge qualification](../../rrt/research/qualification/perf-round1-ranked-edge/).
The preceding qualified [round-8 collection changes](../../research/2026-10-17-round8.md)
preserve their format-9 bytes. [Verification](verification.md) separates those
source, native/static and actual IC cohorts.

## Persistent layout

Shared metadata uses explicit little-endian integers. Native payloads have their
separately checked `Retained` ABI; arbitrary Rust heap pointers, `TypeId` and
destructors do not define persistent objects.

| Region | Representation |
| --- | --- |
| Retained bootstrap | 512 bytes; `ICRMEM12`, format 12, both allocator states/counters, 128-bit kernel namespace, backing capabilities, owner-index anchor, free-descriptor head and private-pool counters |
| Stable anchor | 512 bytes; `ICRSTB01`, format 12 and the same kernel namespace; present when stable storage is supplied |
| Descriptor locator | Opaque resource slot directly encodes a retained descriptor-page allocation and a position within it; no descriptor lookup index |
| Descriptor page | 64 records × 240 bytes in a normal system allocation |
| Resource descriptor | Identity, owner, placement, lifecycle, type/schema, root, length, revision, allocation/retention/retirement links, immutable reference depth and private size-class registry head |
| Arena band | 32 × 1 MiB allocation arenas and 272 KiB of metadata: live bits, first buddy tree, first data arena, remaining buddy trees and data arenas |
| Live allocation starts | First 16 KiB of each band: 512 bytes per arena, one authoritative bit per 256-byte allocation granule |
| Buddy trees | 8 KiB per arena, including one padding byte; the first precedes its data, the remaining 248 KiB follows the first data arena |
| Buddy block | Power-of-two extent from 256 bytes through 1 MiB; 64-byte header, remaining bytes available to its resource |
| Shared buddy free-list head | Zero for empty; otherwise a backing-tagged aligned offset whose low bit may prove the list contains only that extent. Mask this bit before using the address. |
| Retention ledger | Per-source Patricia trie by target serial; ordinary counted leaves maintain incoming links only for unranked targets. A ranked source promotes at the ninth distinct target to tagged leaf/branch payloads in its private 64-byte class. |
| Owner metadata | Sparse owner index; persistent retirement head and resource-kind index for direct catalog lookup |
| Allocation-group control | 144-byte payload in one 256-byte block: role, live/reserved accounting and 13 private free-list heads |
| Private-pool control | 64-byte payload in one 256-byte block: stride, next class, available slabs, warm empty slab and unlisted active allocation slab |
| Private-pool slab | 4-KiB buddy backing: 64-byte block header, 64-byte slab metadata/free bitmap, then eight-byte-aligned slots |

Descriptor offset 192 stores flags: bit 0 disposal, bit 1 private graph mode;
other bits and private mode on an unranked source are invalid. The outgoing root
at offset 120 remains sixteen encoded bytes. Its low address bit distinguishes a
private payload address with zero incarnation from an ordinary generational
block. Public BlockIds and incoming-list links retain their existing encoding.
Private node tags distinguish leaf `(target slot, serial, count)` from branch
`(bit, left address, right address)`. A current admitted source tree grants node
access; matching a pool class does not. Pool statistics include these graph
slots and backings. Graph cleanup precedes backing cleanup, including for retired
sources. One-way promotion preserves target counts; empty promoted sources keep
the bounded warm class (4,352 bytes when it has no other user slots).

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

Allocation release publishes the descriptor's changed revision/allocation-head
words and separately clears the root only when releasing that root block. Other
fields remain unchanged, and cached fields receive the same updates before
block/object admission is invalidated. Adjacent allocation count/byte and private
slot count/byte pairs use a single 16-byte read/write each, with static adjacency
and checked arithmetic preserved. Neither change alters Store format or metadata placement.

Every allocated block belongs to one resource's intrusive allocation list.
Descriptor pages are kernel system allocations, outside application resource
lists. Free buddy blocks are held in doubly linked size-class lists, either the
global lists for its selected arena or private lists belonging to one allocation group. Splitting and
coalescing take at most twelve levels. Coalescence never crosses a group boundary
until a free fragment is returned to the global pool. Freed small allocations can
then coalesce into larger reusable extents; memory is not partitioned permanently
by collection or size class. Physical memory is grow-only.

Only global heads use the low-bit singleton proof. Pushing into an empty list
sets it; pushing into a nonempty list clears it. Removing a head may leave the
successor unmarked, even if it is now alone. Removing the tail of a two-element
list can prove the remaining head is alone from links already accessed. A set
bit must never be stale; a clear bit promises no list length. A checked sole-head
detach needs no payload-header links or group field. Other removals use the
ordinary list path. Group-private heads and all stored next/previous links remain
untagged offsets. The marker adds no bytes, successor probe, cache or deferred
coalescing obligation.

The buddy tree controls free-space placement, splitting and coalescing. A
separate live-start bitmap records allocation authority; exact current-root
reads can reuse the maintained descriptor-root proof described below. Initialization
sets a block's bit only after writing its header and requested payload; release
clears it before returning the extent to the allocator. These common paths also
cover system allocations, group controls and retention metadata. Interior bytes
left by a freed block do not acquire authority when a larger containing extent
is reused. The live bits for 32 arenas are adjacent in a band; ordinary access
does not read the buddy tree or a per-arena magic word. Arena counts are admitted
when the Store opens and updated when it grows.

For arena index `i`, the band starts at
`512 + floor(i / 32) × (32 MiB + 272 KiB)`. With `slot = i % 32`, its live
bitmap starts at `band + slot × 512`. Buddy tree zero starts at `band + 16 KiB`;
the others start at `band + 24 KiB + 1 MiB + (slot - 1) × 8 KiB`.
Data arena zero starts at `band + 24 KiB`; the others start at
`band + 272 KiB + slot × 1 MiB`. The first arena therefore sits beside
live authority and its own buddy tree. Creating it reserves
all of the band's metadata but does not grow unused data arenas.
Only the new arena's buddy-root byte needs initialization; backing growth must
zero new bytes. The initial reservation trades unused metadata capacity for
nearby live authority across growing collections. The bootstrap occupies only
its compiled 512-byte layout; initial descriptor and root allocations can remain
nearby instead of being displaced by unused bootstrap or buddy-table space.

The 64-byte block header stores an incarnation, owning resource slot and serial,
`u32` payload length, byte-sized order and flags, two allocation-list links and
one group `BlockId`. Its bounds follow compiled allocator geometry. Live-start
authority comes from the bitmap or the exact admitted current-root proof;
changing identity, extent, permissions and list relationships are still checked. There is no allocation magic field.

One allocation can hold at most `storage::MAX_ALLOCATION` bytes (1 MiB minus the
64-byte header). Large payload modules use chunks. Allocation initializes only
its requested payload.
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

Grouped allocation's free-head searches stop below 64 KiB. Refills create only smaller free
siblings, and coalesced free extents at or above that threshold return directly
to the shared allocator. Larger allocation requests therefore refill directly.

The kernel stores group membership in the allocation header. A
control flag distinguishes allocator metadata from user blocks: public writes to
controls and assigning controls as resource roots return `WrongKind`. Resource
ownership and allocation incarnations are checked before public group operations.
Internal member release reuses its freshly admitted allocation's immutable group
identity: a live member pins its control, and neither header is publicly mutable.
Free fragments are exclusively assigned to one group until returned to the shared pool.

`trim_group(resource, group, budget)` returns at most `budget` free fragments
without moving live blocks. Normal deallocation coalesces into an unlinked free
extent. At 64 KiB or larger it returns directly to the shared allocator; otherwise
it enters the group. If the extent is smaller and the group's final live allocation was
freed, one fragment is trimmed. Other free fragments remain available for group reuse
until trimmed or reclaimed. Reclamation drains them with bounded work before
freeing their control. See [allocation groups](allocation-groups.md) for the
placement contract and measured layout examples.

Placement is separate from representation. Collections can keep key/index bytes
in one group and payload bytes in another and read checked subranges. Exclusive
extents improve locality opportunities, but metadata reads, alignment, small
shared pages and query access patterns still matter; there is no blanket guarantee
of fewer physical pages or IC instructions.

## Resource-private structural pools

`alloc_private(resource, len, prefix)` serves trusted collection structure. The
stride is `max(64, align_up(len, 8))`, at most 3,968 bytes. Each resource lazily
registers a control for each used stride, linked from descriptor offset 224.
The public `PRIVATE_SLOT_ALIGNMENT = 8` is proved from allocator geometry at
compile time. It guarantees actual slot payload alignment, separately from the
256-byte ordinary block-offset alignment, without granting private authority.
A slab holds `floor(3968 / stride)` slots; a `u64` bitmap identifies free slots.
The returned `u64` is the actual tagged payload address, not a synthetic
`BlockId` with a nonexistent preceding header. Slots have no independently
retained or generational identity. Collection invariants must exclude stale
links across free/reuse and prove their own node extent and ownership.

Controls and slabs are ordinary resource-member buddy allocations marked by
allocator flags 2 and 3. Public checked reads, byte loans, length queries, writes,
root assignment and ordinary free reject them. Slab creation initializes only
its metadata; every claimed slot zeros its full aligned stride before writing
the supplied prefix. Free/unclaimed slots may contain old bytes and cannot be
read through the checked block API. `BlockId::payload_address` converts an ordinary checked
backing to its payload address when trusted code needs the same private access
form. `PrivateWrite` is distinct from `BlockWrite`; private payload ranges cannot
silently be interpreted as public blocks.

Private release can reuse an exact resource/stride/control-BlockId entry in the
existing scope-local identity cache. A nonempty release operation admits the live
resource, and every slot checks its slab and free bit; mutable control contents
are not cached. A miss validates the
live-start bit and the header plus immutable class prefix before reuse. This
qualified round-4 change adds no cache fields or format bytes.

`StoreWrite::free_private_slots` takes a caller-bounded slice under exclusive
access. Slot liveness and slab/list transitions update immediately; aggregate
slot/byte counters and revision publish before return. Each distinct address
must satisfy the single-slot live-owner/link-removal contract, with owned
references released first and no outstanding payload borrow. No application
callback runs inside the batch. Invalid later members trap and roll back earlier
changes. Empty batches do no Store work; Birth still checks its restriction and
may trap even for empty input. Adapters retain their own authority restrictions.
Backing cleanup can still publish additional revisions. The
single-slot API delegates to this common path without a new persistent queue.

The class control stores its available-list head at offset 32, sole warm-empty
slab at 40 and active allocation slab at 48. The active slab is excluded from
the availability list. Allocations fill it; once full, the active pointer clears.
The next allocation unlinks a listed nonfull slab or creates a new one and makes
it active. Freeing a slot in a full nonactive slab lists it without touching the
partial active slab's links. Freeing a slot in the active slab keeps it active.
The sole empty slab may be active or listed. Additional empty slabs return
immediately to the buddy allocator after clearing active state or unlinking the
listed slab, as appropriate.
There is no pool reservation for an unused class. A used empty class retains
its 256-byte control and one 4-KiB slab until resource reclamation. Partially
occupied slabs are not compacted. Generic bounded retirement releases physical
member backings; slab accounting does not need its already reclaimed control.
All state follows the resource's retained/stable placement and the IC rollback
boundary.

Superblock offsets 208, 216 and 224 hold live private-slot count, aligned live
slot bytes and whole slab reservations. Physical `allocated_blocks/bytes`
already include controls/slabs. `pool_reserved_bytes` includes unused slab
capacity and overlaps `allocated_bytes`; do not add them. Shared pools currently
serve sequence chunks/radix nodes and selected Hash, Radix and Bloom structures.
Header objects, external sequence values,
Map nodes use ordinary buddy allocations rather than private pool slots;
their trusted internal traversal uses the private-range interface below.

## Identity and authority

The opaque public `ResourceId` contains a 128-bit `StoreId`, a reusable 64-bit
slot and a 64-bit serial not reused after committed allocation. Its codec is 32 bytes. Store-local stored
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
checks its backing, arena, header fields, allocation order and alignment,
live-start authority, incarnation, resource membership and payload bounds.
An exact complete `BlockId` matching a freshly admitted descriptor's current root
already has live-start authority: publication checks replacement roots and free
clears the persisted/cached root before reuse. Only that redundant bitmap lookup
is skipped; the current header, owner, flags and extent are still checked without
intervening mutation. Nonroots, former roots, replacement-root validation,
free/reclaim and raw allocator paths keep their bitmap checks. Independently
corrupting raw bytes can violate the root invariant; Store does not provide
comprehensive image-integrity validation. Ordinary checked access does not walk
buddy ancestors. Trusted collection-private links use the separate proof boundary
below. The nonroot live bit rejects stale interior headers even when old bytes
resemble a valid allocation. Checked facts may be reused only within their
existing cache lifetimes.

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

Store owns these capabilities independently of any collection implementation.
`cdk-rsx-collections` and third-party crates both use the public
`binding::CollectionAccess` wrapper in their private typed views. It lends the
current reader/writer for one operation, projects other typed handles and exposes
immutable-scope authority only for a query. `MemoryField` connects a collection
handle to its scoped view; the generated module-field machinery has no list of
standard collection types. These are trusted implementation interfaces, not a
sandbox for arbitrary code loaded at runtime.

`StoreRead::with_read_bytes` lends a checked byte window to a callback; omitting
the range selects the complete allocation. `read_block_with` and
`read_entire_block_with` decode an owned result through this interface. Direct
backings such as retained memory lend bytes without copying them. Stable memory
copies into reusable scratch owned by the current `Read` or `Write` scope.
Copying backends keep initialized scratch at its high-water length, growing and
initializing only when required. Each read overwrites and lends exactly the
requested prefix; the unused suffix is never exposed. A failed backing read
skips the decoder, and a later successful read overwrites its full exposed range.
The scope lends scratch without keeping its `RefCell` borrowed, so nested reads
are supported. After a callback, the largest available scratch buffer is retained
for reuse until the scope ends. Scratch is temporary workspace, not a payload
cache: subsequent reads obtain the current bytes again.

Collections with a bounded node format use `with_bounded_block_bytes` or
`read_bounded_block_with`. Retained allocations check the actual length before
lending their exact payload. A cold stable allocation with a maximum payload of
at most 3,968 bytes can read the 64-byte header and requested maximum together
after establishing live-start authority through the bitmap or exact current-root
proof. The actual header, owner, incarnation, kind
and extent are validated before the callback receives only the actual payload.
A rejected stable header may therefore copy at most 4,032 bytes into private
scratch; neighboring bytes are never exposed. Larger or already admitted blocks
use ordinary checked payload access. Borrowed byte slices cannot escape the callback. Mutable access
remains explicit; a borrowed read is not a persistent Rust reference.

Fixed-object reads in Read and Write scopes share a cold stable path: copy the
allocation header and the prefix ending at the requested field when the prefix
fits the bounded window, then validate the full object capacity and lend only
that field. Retained, warm and distant-field reads remain narrow. Payload writes
keep their existing path. Write's admission hit shortcut, current payload rereads
and mutation invalidation remain unchanged; no field-value cache is introduced.
Object and block caches receive admitted facts, never prefetched payloads; no
cache borrow spans the decoder. This access change leaves persisted bytes intact.

`read_window_into` instead copies a checked, byte-budgeted range directly into
a collection-owned `Vec`. Both backends copy once into that buffer; stable reads
need no intermediate scratch copy. It checks the budget before changing the
buffer or touching storage, and clears the buffer on backing/admission failure.
No Store-wide payload cache is added. Reuse across released accesses requires
current revision checks or an opaque proof tied to the same immutable access
scope. Only generated query capabilities can supply that proof; update views
can be separated by intervening mutations and cannot supply it.

Map entry cursors keep at most a 4-KiB window from the current leaf, possibly
including neighboring value or reference-ledger bytes without decoding those
neighbors. Key-only steps request no payload. Exact `get` and bounded `range`
retain selected-value reads. Raw/update cursors revalidate before using cached
bytes; immutable scoped cursors can reuse admission for the whole scope.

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

`Codec::OBJECT_SIZE`, `OBJECT_PREFIX_SIZE`, `OBJECT_MAX_SIZE`, `OBJECT_ALIGN`
and `OBJECT_CONTRACT` describe a separate explicit persistent object ABI, now
version 2. `encode_object` and `decode_object` operate on that representation;
`encode_object_variable` handles variable-sized object records. Canonical
`encode`/`decode` remain the value format for Map keys/values and variable-field
tails; keeping both is a representation choice,
not support for an old Store format. Neither representation stores Rust pointers
or relies on native struct layout.

The derive lays out fixed record fields in generated-name-ID order using explicit
little-endian encodings, alignments of 1, 2, 4 or 8, and compile-time offsets.
Padding is zeroed when writing a complete object and is not application state.
Small bounded strings/bytes with bounds at most 256 use a `u32` length followed by
their reserved byte capacity. Records are fixed only when every field is fixed.
A mixed record keeps fixed fields inline in a compiled prefix and gives each
variable field an eight-byte little-endian `u32` offset/length descriptor.
Variable canonical encodings follow the prefix in generated field order within
the same allocation. The decoder verifies contiguous ordered tails, bounds and
complete consumption. `OBJECT_SIZE` is `None`; prefix and maximum bounds remain
explicit and truthful. Arrays, tuples, options
and enums compose their supported explicit object layouts; tagged unions reserve
an aligned payload slot and use a four-byte discriminator.

The core `object::Object<T>` engine serves versioned module records and the
Collections crate's transparent `Cell<T>` wrapper. They use the compiled object representation when
available. The saved object schema incorporates its representation contract;
the actor root catalog stores `OBJECT_CONTRACT`, including recursively referenced
representation contracts. A public handle still carries full Store identity and
resource generation. Within a read/write scope, object admission checks resource
identity, ownership, lifecycle, kind, schema, logical length and root allocation.
Its cache stores validated offsets and identity, never a pointer or payload
snapshot. Mutations that change those facts invalidate admission. Backing growth
cannot leave a cached Rust slice pointing into an old native allocation.

Generated fixed-field getters expose only the compiled field range. Retained
reads lend that range; cold fixed-object reads on stable memory in either scope may
copy the bounded header/field prefix described above into private scratch. Warm
reads and mixed-record field projections remain narrow. Mixed records use
checked metadata/schema/prefix bounds and the selected block range; they do not
enter the fixed-size object admission cache.
Fixed setters stage the field encoding, write its slot and publish the resource
revision. A fixed reference-bearing setter decodes only that field's old value,
counts old/new reference occurrences, retains additions before the write and
releases removals afterward. This preserves aliases in other fields without
decoding them. Variable-field getters/setters and full `get`/`edit` operations
still decode or repack the complete object. A changed tail can relocate its one
allocation without changing the resource identity.

The sequence engine admits its public resource, then traverses private links under
its own structural invariants. A private link is an eight-byte tagged payload
address; it has no exported incarnation and never becomes an application handle
or retaining edge. `read_private_block`, `with_private_bytes` and
`write_private_blocks` are unsafe trusted implementation boundaries. The collection
must prove allocation liveness, ownership, range and the absence of stale links
across release/reuse. Backing address/tag arithmetic and physical bounds remain
checked. Reads do not repeatedly decode allocator headers. Public identity,
kind/schema checks and cursor revision checks remain in force. Freeing a private
slot checks its containing pool backing, slot position and free bitmap before
returning it to the class. No borrowed slice survives allocation or mutation.
`read_private_block_with` exposes the same borrowed/scratch path for an owned
decode result; it adds no persisted capability table. Independently implemented
collections can use this helper and the public `ALLOCATION_ALIGNMENT = 256`
guarantee for block offsets. That alignment does not apply to payload addresses
or pooled private slots.

Map uses the same interface after checking its public resource and untagged root
allocation. Its internal links retain the 16-byte `BlockId` representation; two
low offset bits identify the compiled compact-leaf, full-leaf or branch extent.
Store allocation/free and root metadata receive the untagged identity. Persisted
private links cannot use the untagged form. The 48-byte Map header stores the
slab's initialized capacity in bytes 28..32, which were previously padding.
Leaf-owned value and ledger ranges use private reads/writes without repeated
allocation-header admission. Revision checks precede saved cursor links or byte
windows; immutable scoped cursors may retain their existing admission proof.
This changes access to ordinary allocations, not their allocator or ownership.
Fixed-width keys use binary leaf search at the compiled `12 + key_width` stride.
For fixed-width, reference-free key/value profiles, fitting mutation updates an
owned encoded index and its selected/free payload slot without an owned entry
vector. Saved offsets remain valid even when they differ from key order;
zero-width values need only index bytes. Full-leaf new insertion, slab growth,
variable encodings and reference-bearing mutation retain the general path,
chosen before packed-leaf writes; compact promotion or group setup can precede
that choice. There is no additional stored representation.
For that fixed profile, `edit`, `replace` and existing-entry `upsert` keep the
selected slot/key offset instead of an owned index buffer. They decode only the
old value and publish exact changed ranges after the callback succeeds. `edit`
keeps the stored key; replace/upsert write the supplied equivalent key. Map
format 4 and canonical wire key/value contracts remain unchanged.

Deque, Queue, HistoryRing and AppendLog share this engine. Its header is 56 bytes,
its radix-32 node is 256 bytes and each chunk has 16 bytes of next/previous links.
The tail position is derived from the persisted first slot and resource length.
Nonstructural tail push/pop need no header write; front movement, chunk/index
changes and full-ring overwrite still publish affected header fields. The shared
sequence schema identity is revision 4, with no old-format reader.
A fixed object no larger than 64 bytes occupies exactly `OBJECT_SIZE` bytes per
slot, without an encoded-length word. A `u64` chunk therefore has a 272-byte
payload (16 + 32 × 8). Other small variable encodings retain length framing;
large values use external bounded canonical encodings. Indexed reads, linked
cursors, reference-bearing values, growth and prefix reclamation remain supported.
Chunks and radix nodes use private pool slots; the sequence header and external
values remain checked buddy allocations. Radix nodes always have 256 logical
bytes. Their compiled allocation request equals `chunk_bytes::<T>()` when it is
in the inclusive range 256 through 512; otherwise it is 256. Eligible index and
data nodes therefore share a resource's pool class, while wide/tiny profiles
retain compact index slots. The unused slot suffix is not logical index data.
The common Deque, HistoryRing and AppendLog engine uses this one policy.
Ordinary `next` lazily fills an owned byte window from the current live chunk
suffix and decodes only the requested element. The window holds at most 32 slots
and 2,304 initialized bytes; its high-water length is reused across chunks.
These are logical bounds, not allocator capacity or temporary heap peaks.
External descriptors may be prefetched without reading their payloads. Raw and
update cursors check revision before reusing bytes; immutable scoped cursors use
their existing proof. Paged reads retain exact requested contiguous slot runs
and invalidate the window before advancing; empty pages leave it unchanged.
External values keep separate checked payload reads. Prefix truncation and Log pruning use
one admitted header state and final publication, skip decoding discarded
reference-free inline values, and preserve per-entry reference/external cleanup.

## Hash entry storage

Hash format 3 uses sixteen-way branches and 32-group leaves in uniform 776-byte
nodes. Each leaf group contains an eight-byte hash and sixteen bytes for an
inline pair or external entry identity. The eight-byte header contains a
four-byte representation bitmap, so zero-width and all-zero pairs are unambiguous.

Fixed object key/value widths totaling at most sixteen bytes with known zero
reference depths use `encode_object`/`decode_object`. Eligibility includes derived
records; canonical encoding bounds do not substitute for object bounds. An
exact-hash collision promotes the old object bytes into an external chain without
decoding its value. That chain can remain external after shrinking. Other
profiles use canonical external entries with their reference ledgers. Inline
pairs have no separate allocation; small external entries use private pools and
large ones use checked ordinary blocks. Resource identity includes geometry,
inline widths and, for eligible profiles, object schemas and recursive object
contracts. There is no prior-format reader. The [round-7 qualification](../../research/2026-10-17-round7.md)
passed current-format conversion, collision/split, rollback and KEEP; earlier
records cover their own formats.

Fitting inline mutations write the pair area, or append one hash/pair group and
update the header, through the existing metadata-and-range publication. They do
not materialize a group vector. Full leaves, collisions and external entries
keep the established structural and reference paths. This adds no format field.

## Radix value storage

The current Radix representation uses the existing sixteen-byte node value
area for fixed object encodings through 16 bytes with compiled reference
depth `Some(0)`. Header byte 4 records terminal presence, so absence is separate
from unit, all-zero bytes and values resembling an external address. Node sizes
and fanouts do not change. A compiled profile selects the interpretation; there
is no per-value dynamic union. Derived records use their compiled object layout;
its width need not fit the independent canonical wire bound. Radix format 4 and
its identity include the inline profile, width, object schema and complete
recursive object contract, with no old-format reader.

Other profiles retain canonical encoding and the tagged external reference:
pooled address plus exact
encoding length, or ordinary block identity plus complete incarnation. Complete
external encodings through 1,024 bytes, including the eight-byte value header
and reference ledger, use power-of-two pool classes; larger encodings use
ordinary allocations. Reads expose only initialized encodings. Replacement
retains new reference occurrences before releasing old ones, with IC execution
providing atomic publication. Reclaimed slots need not release reserved pool
capacity.

Radix mutations borrow routing bytes and materialize structural edits from that
same read callback. Terminal replacement, or removal from a node with at least
two children, writes bytes 4..24: presence, reserved zeros and the sixteen-byte
value area. Prefix and routing bytes remain unchanged. Leaf deletion, splits,
child insertion and unary compression retain full structural repair.

Descent retains the admitted parent's exact child-slot offset during
exclusive traversal. Equal complete tagged links require no parent publication;
changed links update the existing eight-byte field. Occupancy changes and
compression still rebuild the affected parent, and changed roots publish through
resource metadata. This adds no stored fields or alternate representation.

Value-only cursor specialization omits the returned key clone; the working key
still establishes order and bounds. It changes no saved cursor representation or
public API. The [round-7 qualification](../../research/2026-10-17-round7.md)
passed typed object-value conversion, boundaries, rollback and KEEP. The preceding [round-4 qualification](../../research/2026-10-17-round4.md)
covers its canonical-codec profile and exact historical source. Store format 9
remains unchanged.

## Collection conversion frames

Collection-conversion continuation frames use their adapter's compiled cursor
codec: `56 + 2 * Cursor::MAX_SIZE` bytes. Const evaluation rejects overflow and
frames exceeding the ordinary allocation limit. Allocation, reading, saving and
replay use the same two cursor windows; actual encoded lengths remain checked.
There is no persisted capacity field or legacy fixed-capacity reader. This
advances the upgrade-engine schema without changing Store format 9.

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
Ordinary `Actor::update` and `Module::update` perform up to eight reclamation work units before the user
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
at most 64 branch decisions for lookup/adjustment; an edge to an unranked target
also links into that target's incoming list. Before adding `source -> target`, the kernel
walks the source's reverse ancestry, looking for the target. Detached sources and
leaf targets have direct safe paths; an existing edge only changes its count.
An unranked source can also link directly to a ranked target: its strictly ranked
descendants cannot lead back to the unranked source. For remaining unranked-to-
unranked links, the fallback admits at most 1,024 distinct ancestors and 4,096 incoming edges,
then traps with `BudgetExceeded`; the enclosing IC execution rolls back. Direct self-retention is rejected.
Ranked targets need no incoming index: strict descent prevents a ranked resource
from reaching an unranked ancestor. Incoming reference counts and the source's
outgoing counted trie still govern aliases and bounded disposal in both cases.
Logical links inside NodeStore are nonretaining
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
with a nonzero budget means that owner's queue is empty at that instant;
scope finalization may subsequently queue descendants. Other owners' queues do
not need to be scanned. Reopening follows the saved owner metadata directly; it
does not reconstruct queues by walking retirement records.

Dedicated `Store::reclaim(owner, budget)`, `Actor::reclaim` and generated
`root::reclaim` run a fresh scope without the ordinary automatic prepass. They
return `ReclaimProgress { work_units, pending }` after finalization. The existing
owner retirement head supplies `pending` in fixed metadata work; no extra
persistent counter or graph scan is needed. Budget zero reports status only.
Neither the turn count nor `pending == false` promises shrinking backing capacity
or retiring shared resources that still have attachments.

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
retains its one-resource semantics. For raw unrooted owners, removing an unmarked
handle does not request disposal; rooted resources receive that policy on
creation. Dropping a transient Rust handle never changes either policy. No tracing
GC or payload decoder is needed.

## Caches and measurement

`Store::open` validates fixed bootstrap/secondary anchors and scalar geometry.
It scans no descriptor pages, resources, catalogs or retirement backlog.
Descriptor pages and owner/kind index paths are resolved and checked lazily.
Store-lifetime caches hold up to 64 validated descriptor-page locations and 64
owner metadata locations. These locations never move or free. Two admitted
arena counts replace the arena-location cache; compiled band arithmetic locates
metadata directly. Live-start bits remain changing authority and are never
cached at Store lifetime. Persistent
owner/kind indexes locate catalogs without scanning unrelated resource slots.
A fresh Store open constructs empty caches. The SDK keeps that Store between
calls and checks it out under an exclusive lease for each scope. These bounded
location caches last until binary startup resets transient state. Scope-local access caches and scratch
still end with their Read/Write scope. Host rollback restores the whole execution,
including its transient state; the Store has no independent cache rollback
protocol. This is local checked access, not a comprehensive corrupted-image
validator.

Each immutable `Read` view may cache 64 resource admissions and 128 allocation
access facts, with a separate bounded cache for admitted fixed objects. Resource
entries retain `ResourceMeta`, placement, inbound count and reference depth,
projected only after the complete descriptor decode and validation. A hit uses
the complete resource identity under the immutable Store/owner lifetime; a miss
retains full identity, incarnation, owner, active-state and placement checks.
Mutable scopes keep complete descriptors. Persisted reads and cache policy are
unchanged. An
allocation entry retains checked payload length and control flags, not the
complete allocator header. A miss validates the complete header before retaining
those facts. Keys include full resource/block identities. A mutable Store borrow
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
