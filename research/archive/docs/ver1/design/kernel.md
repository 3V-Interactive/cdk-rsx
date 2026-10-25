# A Native Persistence Store for Modular Rust Canisters

**Design whitepaper · Draft 83 · 21 October 2026**

## Abstract

Store keeps one actor-owned tree of opaque module memories with two engines.
Nyxus uses persistent heap: ordinary typed native values and collections allocated
through an explicit retained allocator. Hylix uses stable memory: positional
records and offset-backed collections. Transient services bind to module
identities and share scoped execution capabilities. Nyxus accesses values
directly, without per-entry serialization or a Store ownership graph.

A compiled representation certificate admits the retained image before any saved
native pointer is interpreted. Explicit owner-local conversions transform accepted
source versions into the target root. The IC supplies installation atomicity,
rollback and deterministic time slicing within its finite upgrade budget. SDK
hooks hide startup, teardown and restoration from public endpoints.

This is the selected implementation in `ver1/crates/` and `rrt/`. It replaces the
previous encoded-object Store and its per-resource bookkeeping. Historical
experiments preserve the evidence; they are not an alternative application SDK.
The Hylix engine's buffered arena, fixed-record adapter and offset-backed
collections reuse this module tree. Frozen artifacts pass focused native and
actual IC lifecycle gates; the separate stable-domain-state RRT workload
completes the matched Heavy16
correctness checks but is substantially slower than retained RRT. Upgrades with unresolved asynchronous work
remain unsupported. These limits are explicit rather than hidden behind
compatibility adapters.

## 1. Objectives and boundaries

We use what we learned from Motoko to build a better Rust persistence system:
composable owner-private state, concise business code, checked upgrades and low
instruction cost. Persistent composition and transient service dependencies are
separate graphs. A parent owns its child's attachment but calls the child's
public operations to change its state. Services need no path back through their
ancestors to find their memory.

Only the attached root tree is durable application state. Default Rust allocations,
service instances, futures, timers, compiler metadata and code pointers are
transient. Ordinary retained values are recursively admitted by `NyxusData`;
Global containers, borrowed pointers, trait objects and arbitrary interior
mutability do not become durable merely because Wasm memory is preserved.

The current implementation uses a tree of owning module attachments. Sharing
services does not introduce multiple persistent owners. Module lifetimes use
move-only attachment tickets. Within a module, native owning values use Rust
ownership and concrete retained Rc sharing. Cyclic Rc graphs and forgotten values
can leak as in ordinary Rust; this is not a tracing garbage collector.

## 2. Implementation layers

| Package | Responsibility |
| --- | --- |
| `cdk-rsx-platform` | wasm64 geometry, shared page authority, Heap algorithm, byte-memory providers |
| `cdk-rsx-engine-nyxus` / `-derive` | Nyxus persistent heap engine: allocator, lifecycle and recursive data admission |
| `cdk-rsx-engine-hylix` / `-derive` | Hylix stable engine: stable64 arena, explicit ownership and positional record codecs |
| `cdk-rsx-collections` | `nyxus` native containers and `hylix` offset-backed collections |
| `cdk-rsx-store` | module identities, opaque attachments, scopes, owner capabilities and conversion |
| `cdk-rsx-memory-abi` / `-derive` | compiled native layout and source-interpretation certificates |
| `cdk-rsx` / `-macros` | typed Wire endpoints, root lifecycle, calls, executor and timers |
| `cdk-rsx-wasm` | final artifact validation and controlled startup transformation |
| `rrt/crates/` | Reactor, Rechain, Takt and JSON workflow generation |
| `rrts/crates/` | Hylix port of the same orchestration libraries |

Store does not depend on Collections. Native collection algorithms use Nyxus's
allocator and data contract. An independent crate can supply a new retained data
structure with the same allocator, recursively valid ownership, and a complete
physical/interpretation certificate. It need not invent another root or allocator.
A future R-tree or hash table needs an actual ABI recipe for its private nodes;
being an ordinary Rust container alone does not establish upgrade safety.

### Engines and composition

An engine supplies representation, allocation and access/persistence rules.
The two implemented engines are **Nyxus**, with native retained values in
persistent heap, and **Hylix**, with positional records and offset-backed
collections in IC stable memory. RRT's execution state primarily targets Nyxus.
RRts puts the same workload through Hylix to optimize it under demanding
conditions; large business tables and archives are intended Hylix uses.

The authoring API selects an engine per `Memory` declaration and its complete
Data record. Nyxus is the default; `memory(..., hylix)` selects Hylix explicitly.
This is finer than a Rust service module: one owner may declare several private
memories and compose Nyxus and Hylix children beneath any parent, at any depth
under one root. They share an actor Scope without changing each other's engine.
This is the intended boundary: a service combines independently owned memory
parts, each with its own representation and upgrade contract. Per-collection
engine mixing within one Data record is not a required feature.

Specialized index or append-only engines remain proposals. They can share
interfaces without forcing collections with different layouts through one
representation or adding runtime engine discovery.

## 3. Physical memory and allocation

Wasm main memory has a shared six-GiB address ceiling. Stack and compiler statics
occupy a fixed protected prefix; a bootstrap anchor and page-provider control
metadata occupy reserved locations. Transient scratch and retained allocation
claim available 64-KiB pages on demand. Neither has a fixed one-GiB payload quota.
The initial memory floor is 257 pages, not a preallocation of the address ceiling.

The platform page provider and Heap supply allocation classes, free lists and
page runs. The retained allocator owns its own Heap under that page authority;
the SDK's default Global allocator remains transient. Growth, clone, resize and
drop preserve the chosen allocator. Safe APIs cannot reset a live retained Heap.
No global switch temporarily makes arbitrary Rust allocations persistent.

Nyxus `Map<K,V>` wraps `BTreeMap<K,V,Nyxus>`; it is currently a B-tree, not the
removed custom B+tree. Set follows the corresponding native B-tree. Vec and Queue
use retained buffers. These carriers expose ordinary Rust container operations
and mutable iteration while their module guard is held. Reads do not serialize
values; inserts do not build Store object records or retain/release each entry.

Immutable `SharedSlice<T>` stores its reference count, length and element tail
in one source-owned allocation. `SharedString` adds text semantics over that
carrier. Rechain's uniquely owned block bytes use retained Vec instead of an Rc
wrapper. Reactor stores frame carriers inline and shares their inner immutable
payload owners. Takt's small live-node set uses a sorted retained Vec with
geometric growth, rather than allocating a mostly empty B-tree node per execution.

This allocator currently packs by allocation class. It does not infer workload
affinity, relocate live objects, or guarantee that arbitrary related values fit
inside one aligned charged region. Compact metadata, shared small allocations and
dense carriers reduce measured access costs. More elaborate affinity and moving
maintenance remain proposals in [the placement whitepaper](../../../../experiments/memory-layout/whitepaper.md).

### Hylix allocation and records

Hylix's arena owns the exclusive stable64 byte provider. Its
`RSXBUF01` anchor stores the compiled contract, slab frontier, generation
counter, optional root, segment size and per-class free head/cursor/limit.
Allocations use power-of-two classes starting at 32 bytes including the 16-byte
header. A class reuses freed blocks or draws from its own slab; a new slab spans
at least one segment. Small allocations keep header and payload in one segment.
Blocks retain their full offset/generation identities. Opening checks fixed
metadata and the optional root rather than scanning allocations. Segment size
is persisted and checked on reopen; the cache entry limit is transient policy.
There is no coalescing or physical shrink. Stable capacity grows in 64-KiB units,
independently of the smaller allocation and cache units.

The arena keeps a disposable inline decoded copy of the slab frontier,
generation and class bins. Allocation and free change those typed fields;
frame completion publishes the changed common fields once and each dirty class
once, after owner retirement and module publication, before segment flush.
Format/open initialize the cache from the fixed 1,352-byte anchor prefix.
Unscoped mutations publish synchronously. Discard invalidates both decoded
metadata and byte buffers; later access reloads committed stable bytes. Root
publication uses disjoint anchor fields. Stable bytes remain authoritative,
without a journal, per-allocation anchor lookup or scan of all classes at finish.

The default working set holds at most 256 initialized 4-KiB segments: 1 MiB of
cached payload, plus table/FIFO/owner metadata. A cache miss reads a complete
segment; subsequent header and payload access uses the same coherent bytes.
A mixed offset hash indexes the table, and FIFO eviction skips pinned immutable
views. If every entry is pinned, a nested read uses scoped uncached scratch;
the cache bound is not a limit on nesting or total operation scratch. Writes
require exclusive arena access, update buffered bytes and merge each segment's
minimum/maximum dirty span. Dirty eviction and frame finalization flush those
spans; sparse edits can therefore copy intervening unchanged bytes.

Cached payloads now lease slots from exact 64-KiB backing allocations, with
Rc/control metadata outside that payload. Under the IC Global allocator each
backing uses one native 64-KiB page; ordinary native hosts promise only u64
alignment. Default 4-KiB segments occupy sixteen slots per pool. A slot's first
lease initializes only its 4 KiB before passing an initialized slice to the
provider; unused slots are not eagerly initialized or exposed as references.
The lease pins its backing until the last segment view ends. An unpinned
eviction reuses both its unique Rc control allocation and initialized payload
slot. After dirty flush/removal, refill clears dirty tracking and reads the new
bytes before publishing the cache key, without allocating another control or
zeroing another payload. A failed refill releases the victim without inserting
a partial entry; segment metadata remains separate from pooled payloads.
If every cached segment is pinned, callback-local Vec scratch handles the miss
without extending the pool budget. Dirty flush and cache-discard rules are unchanged.

A bounded `Vec<u64>` stages each dirty resident key once without adding an Rc
pin. Repeated edits merge the span. Eviction flushes and swap-removes its key,
repairing the moved key's independent index even if its bytes are pinned.
Finalization visits only these dirty keys, without scanning or writing clean
resident segments; the list cannot exceed the cache's resident count.

`Storage::frame_begin`, `frame_finish` and `frame_discard` are required hooks,
including in provider wrappers. Store checks loans, retires pending owners and
publishes dirty module records before the final segment flush. Ordinary returned
errors still finalize. Successful write frames leave only bounded clean cache
entries, reusable across messages; committed state is recoverable after losing
every cache entry. Query frames may reuse clean entries but discard all cache
backing on exit and never flush. Unwind discards buffers, with trap rollback
supplied by the IC. Raw writes/growth outside a frame invalidate clean aliases;
provider extraction and root/provider teardown discard the Global buffers before
KEEP. Native hosts must restore their failed image before resuming after a trap.

Hylix records use compiled positional codecs, independent of Rust padding.
Field order and enum variant order belong to the owner's frozen version.
`Codec` derives encoding; `HylixValue` delegates explicit ownership hooks to
fields. These hooks do not run on decoding or ordinary snapshot Drop. A removal
transfers ownership to its caller; a displaced value must move to another owner
or be explicitly retired. Shared carriers require an explicit additional owning
edge. There is no automatic per-entry Store ownership graph or local journal.

The pinned IC charges the stable API and copied bytes on every nonempty read or
write. Heap-buffer and stable mapping charges are additional. Its first-read
path can copy an untouched stable source directly from the PageMap; overlapping
reads can instead map a charged 64-KiB stable region. The segment cache can avoid
repeated provider reads, while a miss reads more than a narrow field and also
touches heap buffers. Earlier accesses in the same region still matter. Exact
source pins and the 132-call probe are in
[the stable cost report](../../../../experiments/2026-10-20-stable-runtime/ic-costs.md).

The arena owns allocation, reuse and coherent byte buffering. Each collection
owns its node/record geometry, selected spans and decoded working rows.
`Storage::read_with` lends a pinned initialized segment slice synchronously
when the range fits one segment; crossing ranges assemble a transient buffer.
For an active arena whose header and requested range fit the same segment, one
pinned visit validates the live generation, class/capacity and logical bounds
before lending the payload.
This removes a duplicate cache lookup, pin and copied header. Crossing/inactive
accesses keep their checked path; copied reads, writes and Plain are unchanged.
The slice cannot escape the callback. Collection codecs can decode directly
without retaining another byte copy. Cache hits still pay heap access costs;
copying and dirtying buffers remain part of complete metered instructions.

`Storage::copy_bytes` transfers initialized encoded ranges with memmove overlap
semantics. Both full logical ranges and live generations are checked before
mutation. The default preserves wrapper read/write observation; Arena validates
the ranges once, moves a contained range within its resident segment, or uses
at most 4,080 initialized scratch bytes across segments. Source pins end before
destination lookup. Only destination bytes become dirty. Potentially partial
write failures trap, including the first write; an error before any mutation
may return. Byte movement creates no owning edge and performs no retain/retire.
Queue growth and Vec shifts use this common primitive.

`plain.rs` is a separate native physical-record proof. Its unsafe `Plain`
certificate requires all bit patterns valid, initialized bytes, no padding,
native pointers or owning Rust containers, and a frozen size/field-offset/
endianness contract. Nonzero records must fit one allocation within a segment
with alignment at most eight. Callback capabilities lend native references only
while the checked buffer is pinned; exclusive arena access prevents overlapping
mutation or flush. This does not provide a new native stable Map, derived Plain
certification, module-owned Plain records or qualified Plain conversion/KEEP.
RRts continues to use Codec-backed module and collection records. Its measured
buffering results do not qualify direct native application storage.

Hylix Map and Set use a separate bounded-node B-tree; their representation is
not the native std B-tree image. Queue and Vec use stable ring buffers. Blob and
String keep variable bytes out of fixed records; Cell and Shared provide explicit
mutable and shared carriers. Map ranges seek to their lower bound instead of
scanning the prefix. Searches decode only probed keys and the selected value;
existing-key replacement writes only that value's span. Encoded iterator frames
decode rows as they are yielded. Insertion keeps initialized encoded live node
prefixes, shifts their child/value/key planes in overlap-safe order and moves
split entries without decoding or re-encoding unchanged owners. Only comparison
keys and returned values decode; only new key/value spans encode, after exact
zero-initialization for codec padding. A single read-only insertion search
retains the leaf and only the ancestor suffix needed to absorb splits;
replacement copies no node. Splits propagate from an overflowing transient
workspace after all provider loans end. Persisted nodes never exceed their
compiled capacity. This replaces preemptive splitting and the second search;
there is no alternate insertion path. Removal, sibling rotation/merge and predecessor/successor
replacement also move unchanged encoded planes. Only comparison keys and the
returned row decode; separator transfer creates no additional owner. Updated
root and already-read sibling workspaces are reused through strengthening and
collapse. Retirement and typed conversion still materialize the owners they
consume or construct. Provider loans end before writes or retirement.
Each node's initialized prefix contains its header, contiguous live keys,
contiguous live values and branch-only child identities. Structural writes and
iterator snapshots copy only that prefix; spare capacity is neither decoded
nor rewritten. Lookup still requests the whole fixed node through one scoped
visit, because a miss already fills the shared segment. Its selected value
offset remains protected by the mutable Map loan until an Edit publishes.
The compiled Collections interpretation policy covers this layout change.
A collection row `Edit` publishes into coherent
arena bytes on Drop, independently of module finalization. Dirty segment spans
reach the provider on eviction or final flush.
Collection algorithms and retirement live in Collections,
which uses the arena's Storage interface; Store has no concrete collection
dependency. The node budget is 4,080 bytes plus the 16-byte allocation header,
with at most 31 keys. Extremely wide codecs retain a three-key minimum and can
exceed one default 4-KiB segment. Packing live bytes does not change the node's
allocation class or introduce an alternative allocator.

The Hylix authoring API remains experimental. Persisted carriers and decoded
snapshots have inert Drop; explicit raw owning edges must be moved or retired.
The optional scoped `Owned` facade brands actual temporary owners acquired by
construction, removal, sharing or mutable field take. Unused temporaries retire;
insertion and replacement transfer them without retain/release scans. The facade
has no generic snapshot adoption, ordinary Clone, mutable dereference or encoded
representation. Forgotten owners fail frame finalization. It introduces no
durable ownership metadata and does not infer root reachability. Shared owning
handles have no ordinary Clone; cloneable read snapshots cannot be persisted.
The RRts port still explicitly audits its raw owning edges. Its trusted Takt
engine takes typed temporary handle snapshots and compares owning-field
allocation identities when replacing rows, without encoding or decoding a second
row for ownership comparison. These snapshots add no owners; displaced fields
retire after the row guards end. Immutable payloads and slices decode directly
from the checked provider workspace into their transient typed value, without
an intermediate owned byte buffer. Saved Reactor request bodies acquire an
explicit shared edge to the original bytes; native async calls materialize an
owned DTO before leaving the scope.

`OwnedRecord` generates transient typed field owners for named records. Splitting
and rebuilding move existing child descriptors without stable I/O or sharing
increments; unused fields retire. Source and pending-target loans enclose the
whole transfer. Field visibility and generic bounds are preserved. A zero-method
unsafe `FieldwiseValue` certificate, generated by struct `HylixValue` derivation,
proves the required structural ownership model at build time. Custom nonfieldwise
contracts cannot use the safe structural helpers without explicitly certifying
that model. Neither the field view nor a temporary owner can be persisted.

## 4. Module identity, privacy and lifetime

A module's version declares two parts: owner-private `Data` and opaque `Children`.
`#[cdk_rsx_store::memory(owner = crate::owner)]` generates the opaque marker,
owner-private key, source contract and actual-cell ABI; constructors and explicit
version conversions remain owner code. Marker identity defaults to module path
plus marker name. Generic markers require explicit semantic type/configuration
dependencies and have owner-private associated keys; their physical certificate
is specific to the concrete monomorphization. `ModuleMemory` connects Data and Children
to semantic and physical contracts. The allocated
`PhysicalModule<M>` holds a guarded Data record and the accounted child containers.
`MemoryKey<M>` stays private to the owner; possessing a child attachment or service
identity does not grant permission to read its record.

`ChildSlot<M>` owns one optional child. `ChildMap<K,M>` owns dynamically keyed
children. A `ModuleRef<M>` is a nonowning binding containing namespace, slot,
generation, admitted pointer and binding epoch. No developer chooses a stable
memory slot number. Directory slots grow with actual module count; there is no
255-module limit. Native collection entries do not consume directory slots.

Creation returns a move-only `Detached` ticket within the write frame. Attaching
consumes it. Taking an attachment returns a ticket that can be moved and attached
elsewhere before the frame ends. Unattached modules retire at finalization;
ordinary collection/value drop releases their native allocations. Parent teardown
traverses only its owned subtree. There is no actor-wide startup rescan or
per-message sweep of every collection record.

Bindings never pin retired memory. Slot generation rejects reused identities;
conversion changes the binding epoch so an old typed binding cannot interpret a
new representation. These are changing runtime facts and require checks. Layout
computation, recursive type admission and source-determined contracts happen at
build time instead.

## 5. Scoped services and direct access

Root setup creates attachments and binds transient services once. A service
stores `binding::Memory<OwnerMemory>` privately and exposes domain methods through
borrowed views. `Actor::read` lends `ReadScope`; `Actor::with` lends `Scope`.
The `service` attribute generates that private binding, view and constructor.
Marked dependency fields generate borrowed projections over the same scope;
actor services generate scoped read/with entry points. Domain code keeps its
ordinary read/write guards. These are static adapters, not another access layer.
Existing generic library services can add a `service_view` attribute to their
authored inherent impl; it supplies only the Service GAT and direct projection.
It preserves constructors, concrete fields, lifetimes and where bounds. Native
RRT uses this bridge for its actual Reactor/Rechain/Takt composition.
Projecting another already-bound service reuses that frame without a new root
scope, persistent lookup or Rc clone.

An owner's `MemoryView::read()` or `write()` resolves its live module and lends a
RefCell guard over native Data. `children()` exposes only accounted attachments.
The owner can use many ordinary collection operations inside a short guard.
Release mutable guards before user callbacks or calling another service that
may access the same state. A frame loan also prevents conversion or finalization
from invalidating a live immutable child projection.

The Hylix adapter uses the same ModuleRef, private MemoryKey and opaque
Children. Its native Data is `hylix::Record<HylixData>`, a small block
descriptor. `hylix::binding::Memory` lends the existing module read/write loan
over one frame-local decoded record. The first access decodes the record;
subsequent guards share its current value. After all native and collection
loans end, successful finalization retires pending owners, publishes each
remaining dirty record once into the coherent arena buffers and discards the
decoded table. The arena then flushes dirty segment spans, retaining only clean
bounded byte buffers. Read-only frames never publish and discard their buffers.
Record retirement and conversion consume and invalidate the current buffered
value before freeing its allocation. The table belongs to one Store Context,
keys exact Block generations and compiled types, and retains no state across
frames. Even a zero-size record codec owns a distinct nonnull allocation with
one initialized zero byte; its codec still reads and writes zero bytes. This
keeps independent empty owners distinct in the frame borrow table, as stable
Cells already do. Every access still resolves its module binding and native borrow; a
frame epoch alone does not pin stable allocations. Returned errors retain scope
finalization, while traps rely on IC whole-message rollback without a journal.
One
Store-owned stable provider is activated for the actor frame. There is no second
actor root, ancestor forwarding or per-operation backend branch on native data.
One-operation encoding initializes only the used prefix of a bounded stack
workspace for codecs up to 4 KiB, using an exact-size transient buffer above
that bound. The workspace
removes the allocation from ordinary fixed-record publication; it does not cache
values, skip publication or change the positional codec contract.
Named-struct codecs emit typed `FIELDS` spans using their exact positional
field order and codecs, plus current native offset_of! proofs, with the original
visibility. A bound stable `memory.field(Data::FIELDS.metrics)` borrows that
complete native field of the frame value under the same whole-module borrow;
nested fields compose statically. No descriptor changes are inferred and no
encoded records are compared. Owning replacement still explicitly retires or
transfers the displaced field. Enum fields have no unconditional projection.
Stable Vec field reads use the same compile-selected encoded spans to read one
field without decoding unrelated row payloads. Collection layout remains a
collection decision; Takt can keep its small sparse live-node set in a sorted
vector without adding per-node Store modules.
RRts immutable `Payload<T>` and `Rc<T>` carriers keep their cold decoded cache
behind a transient Box pointer. The stable encoding contains no pointer or
cache; first materialization fills that cache only for the current transient
carrier. Typed nonowning snapshots move allocation identities without encoding
and without acquiring a second owner. Persisting an additional shared edge still
requires explicit sharing, and retiring a changed edge still releases its owner.
Shared mutable `hylix::SharedCell<T>` instead stores a little-endian u64 owner
count followed by T's positional encoding in one stable allocation, with one
16-byte Block carrier. Each payload guard decodes T directly, avoiding a separate
outer Cell descriptor and its cold Box materialization. Takt's private Cell
facade uses it for live nodes, parallel results and history while retaining the
Store Loan wrapper; immutable Rc carriers and native retained RRT are unchanged.
The same carrier width does not imply the same interpretation: its allocation
recipe enters `COLLECTIONS_POLICY`, which the workflow memory contract pins.
This replaces the prototype layout without a compatibility reader.
RRts receives a bounded transport batch under one peer-row edit, preserving
per-fresh-frame instruction checks, sequence gaps and stored-prefix acknowledgements.
The budget meter reads the IC system counter directly; it is not a user callback
invoked while memory loans are held. Peer and module loans end before scheduler
notifications, routing or wake callbacks. Typed immutable frame snapshots avoid
another encode/decode round trip without creating new durable owners.
Slice codec operations keep the same positional bytes. Byte slices specialize
encoding to lend their original input and decoding to one bulk copy; generic
nonzero-size elements retain their typed field-by-field codec.
Directory and attachment metadata remain retained kernel anchors in this first
integration; stable-domain-state does not mean the root can discard its heap.
A stable root independent of preserved heap is not a requirement. Nyxus kernel
anchors are an accepted part of this design; optimization targets their actual
cost rather than removing the dependency for its own sake.

Stable edit guards carry an execution-frame loan. Finalization rejects a live or
forgotten writer before a frame can return; an old epoch cannot publish into a
new provider/frame. Cell and SharedCell aliases share four inline entries for
distinct live Block identities, with growable overflow for further identities. Multiple
readers share an entry; lookup checks both tiers before granting access. Empty
overflow releases its Global backing immediately, even while inline guards
remain. Each guard retains its ContextLoan and allocation exclusion; this adds
no maximum live-guard count or durable entry metadata.
SharedCell's nonfinal count updates may coexist with payload guards because
they leave the payload intact. Final retirement obtains the exclusive Block
loan before retiring nested owners or freeing the allocation; a ContextLoan
alone does not pin it. Borrowed snapshots add no owner, and ordinary Drop is inert.
These are live-guard checks, not per-entry persistent ownership metadata. Native
test hosts may reset quarantine only after restoring their complete failed
image; production rollback belongs to the IC.

Neither a guard nor a view may escape the actor closure or cross `await`. Carry
owned DTOs through asynchronous calls and reacquire a scope afterward. Queries
have no write capability. The SDK additionally enforces execution-mode boundaries.

Scopes manage access and lifetime, not transactions. The IC rolls back traps.
There is no undo journal, local begin/commit protocol or per-entry rollback buffer.
Native returned errors do not undo already completed mutations; tests that need
IC rollback use an explicit host snapshot boundary or actual PocketIC execution.
Validate expected business rejection before persistent writes.

## 6. Representation certificates

Native Rust pointers can survive KEEP physically while becoming invalid for the
new executable. A root signature must therefore describe more than Rust type
names or the outer record's size.

The compiled catalog combines:

1. Actual target layouts of all admitted module cells, directory records,
   allocator roots and private collection nodes, including offsets, alignment,
   array geometry and pointee relationships.
2. Frozen owner-local semantic contracts for selected memory versions and any
   comparator, hash, drop or interpretation dependencies they rely on.
3. Nyxus's `ALLOCATOR_POLICY`, Collections' `COLLECTIONS_POLICY`, Store's
   `MODULE_POLICY`, and qualified compiler/standard-library recipes.

`physical::<Concrete>()` builds a bounded graph during compilation. Its cold,
allocation-free digest uses fresh compiler metadata after new statics are replayed.
The saved image contains digests, never TypeIds, vtables or compiler pointers.
Private arithmetic-reached allocator headers must be explicitly included; pointer
reflection of the outer root cannot discover module types behind opaque IDs.
`catalog::<Root>()` compiles the complete owning type closure through certified
Children groups, ChildSlot and ChildMap. Repeated and recursive types contribute
one catalog entry; a reachable uncertified marker or unsupported representation
fails compilation. Module instances are not scanned. Allocator and Store policy
inputs are included automatically. The SDK root derives its target from the
actual actor service and adds the built-in Collections and Wire policies. Custom
interpretation dependencies remain explicit in owner declarations or root policy
inputs. A separate handwritten module-type catalog is unnecessary.

Persisted Wire bytes need a codec contract as well as their DTO's schema.
`WIRE_POLICY` pins the local bridge/controlled codec source tree, manifests,
qualified exact serializer dependencies and compiled Cargo configuration. RRts
carriers depend on it; native Rechain blocks, Reactor frames and Takt task bodies
declare it in their owning memory contracts. SDK-generated roots also include
it automatically. A codec interpretation change therefore reaches rooted
admission even when fixed carrier size and native layout are unchanged. This
adds build/cold-boundary work, not per-call source validation or a legacy reader.
The core policy covers its qualified codec implementation, not arbitrary
consumer DTOs or custom serializer semantics. Owners must include those inputs
in their own contracts; peer protocol compatibility remains a separate obligation.

Unsupported layouts fail compilation rather than receiving a guessed codec.
Pinned standard-library B-tree/Rc/Vec internals have narrow source-qualified
recipes. Source-controlled tagged enums have explicit representations and tag
values. Arbitrary Rust enums, unsized Rc allocations and erased hash-table layouts
are not currently admitted. Deriving `NyxusData` does not replace a physical
certificate, and matching layouts do not prove equivalent application semantics.

The builder uses the pinned compiler, source-built standard library, locked offline
dependencies and checksum freshness. It captures exact sources, a fresh native
Wire descriptor, raw Wasm and the prepared artifact. A receipt does not excuse
linking stale mtime-only artifacts from another worktree.

## 7. Root upgrades and IC installation

Memory versions live in each owner's `memory/v1.rs`, `v2.rs`, etc.; `mod.rs`
selects current. A successor imports its frozen predecessor and owns its explicit
conversion. Parent conversion changes its own fields and delegates changed child
handles to the child's conversion. It does not read sibling, ancestor or unrelated
module state. The same convention applies recursively to the actor root.

An owner-local converter consumes old Data and receives an opaque child-conversion
capability. It moves unchanged native collections into the successor without
copying their records. Changed values are explicitly transformed; a changed key
ordering requires rebuilding its index. Removed native values drop normally.
This is not an automatic scan/rewrite of every record, a stable-memory rebuild,
or a claim that arbitrary large conversions fit the IC's upgrade budget.

Stable key/count-preserving Map conversion has a consuming in-order drain and
counted balanced builder. Each source node is read once and freed after its last
child; each target node is written once. Source/target tree spines bound transient
scratch. Unchanged nested owners move without added sharing edges. A general
filter/key-changing transform retains the ordinary pop/insert cost. The builder
does not promise a universal peak-space bound when value sizes, size classes or
ordering change.

The frozen named-record one-million-row conversion used 3,210,318,319 bracketed
instructions; the complete post-upgrade used 3,231,228,513 across two default
application installation rounds (2B per slice, 300B total). The allocation frontier remained
331,643,072 bytes, and subsequent exact KEEP preserved the whole stable image
without repeating conversion. This demonstrates sliced conversion with reuse
for that layout, not unbounded migration. Smaller actual gates also verify late
trap rollback and automatic temporary-owner disposal. The earlier raw-owner
probe used 2,443,920,042 bracketed instructions; the final named-field path costs
31.36% more at the same encoded row width/frontier. Complete sources differ,
so this does not isolate field-token overhead. See
[combined qualification](../../../../experiments/2026-10-20-store-next/integrated.md)
and [ownership details](../../../../experiments/2026-10-20-store-next/ownership.md).

The root's `#[cdk_rsx::root(state=App, init=..., restore=..., previous=[...],
policies=[...])] pub mod memory;` owns the generated lifecycle. The actor service
provides a static certificate of its actual Actor memory type, without exposing
the raw actor. Optional domain check/shutdown callbacks and extra transient roots
remain explicit. On KEEP:

1. Old code checks the declared business/transport boundary, clears registered transient
   services, executor and timers, then records clean shutdown.
2. The raw startup wrapper validates bootstrap/provider geometry, verifies and
   consumes the clean marker **before** any Rust call or static reset.
3. It resets/replays new transient statics, then calls the allocation-free
   compiled catalog admission hook. Only the current or exact supported source
   catalog is accepted, before any retained pointer is opened.
4. Root restoration opens the admitted allocator and source root, performs the
   explicit conversion, rebuilds services and publishes the target catalog only
   after success.

The generated wrapper requires admission before invoking root callbacks and
checks that the target App was saved before publishing its digest. An explicit
predecessor is compiled using the declared policy set; a changed kernel or
collection policy is not automatically compatible. Actual IC tests cover early
unknown-source/policy rejection, a late trap after conversion and App binding,
successful V1-to-V2 publication, downgrade rejection and exact-target KEEP. See
[root admission](../../../../experiments/2026-10-20-store-next/root-admission.md).

The final artifact hides the admission export. There is one production startup
path, with no identical-artifact or unguarded fallback. Skipping pre-upgrade fails
the consumed-marker guard. A rejected admission or late conversion trap restores
the old executable, memory and allocator through IC rollback.

The IC may suspend installation across rounds using deterministic time slicing.
Ordinary queued updates cannot observe a partially converted root. Time slicing
does not remove total instruction, memory or item limits. Normal timer updates
still have update-message limits; a 500M Reactor budget is cooperative scheduling,
not unlimited automatic slicing of arbitrary application methods.

Full logical and transport drain remains the default. An explicit native RRT
local-work path can suspend unchanged Ready/Waiting/Joining work after a cold
boundary scan. It requires zero physical/logical calls, permits and addressed
transport, exact saved graph plus declared complete source identity, and a
complete registered-engine pending count. Uncertain requests and external waits
remain blocked even with no physical handler. Rebinding validates before timer
arming and reconstructs transient scheduler IDs from saved queues and absolute
deadlines. This candidate has focused native tests and a dedicated actual-IC
fixture; its current qualification is recorded in the
[upgrade review](../../../../experiments/2026-10-20-store-next/ic-upgrades.md).
An opt-in source contract without a graph signature fails const evaluation;
source/helper/configuration dependency completeness remains an explicit authoring
obligation. The namespace is bound independently in a transient service digest.
Registered transient teardown remains explicit; arbitrary static pointers are
not discovered. Active workflow migration, unresolved asynchronous handlers and
cross-compiler retained-memory upgrades remain unsupported.

## 8. IC costs and measured evidence

The measurements below retain their frozen source and artifact scope from
before the engine naming change; a rebuilt artifact needs its own qualification.

The pinned Linux PocketIC runtime meters first access and first write of aligned
64-KiB Wasm regions at 80,000 instructions each, resetting tracking for each
execution/callback. These charges are included in complete traced instructions.
OS 4-KiB pages and Wasm 64-KiB growth units are separate concepts. Stable reads
also involve their destination heap buffers; only exact source/runtime evidence
establishes their charges.

First-read bypass can avoid stable-source mapping, while the pinned API still
debits `20 + requested_bytes` and copies into heap. Destination access/dirty
charges, buffer initialization and codec/loan work remain. Fusion removes local
bookkeeping; its gain is not attributed to avoided mapping fees. See
[direct pricing](../../../../experiments/2026-10-20-stable-working-set/page-pricing.md).

The opt-in `stable-page-reuse` diagnostic counts logical Storage operations and
successful physical provider calls/bytes below the cache, plus bounded absolute
64-KiB region touches. Repeated region touches can access different 4-KiB chunks.
The 4-KiB extension classifies observed novelty/overlap against prior successful
reads or writes in the capture, reporting incomplete history rather than
assuming novelty after overflow. This is a controller-turn interval, including
Store finalization, within one IC execution; it excludes surrounding work and
cannot prove whole-execution first access, actual mapping or page fees.
Diagnostic counters and their heap/instruction overhead are compiled out of
ordinary artifacts; diagnostic timing is not ordinary workload timing.

Historical dense-era diagnostic artifact `80ed163a` captured 32 controller turns in an
eight-round planned partial four-canister workload. All 1,020 physical reads
(4,177,920 bytes) were wholly novel at observed 4-KiB granularity in their turn;
prior-overlap and unknown read counts were zero. It observed 1,539 writes
(4,048,196 bytes) and 825/1,331 repeated 64-KiB read/write region occurrences.
Summed whole-turn read/write overlap covered 918 4-KiB granules, including
later writes after reads.
All 618 source/output guards pass. This is not a capture of the selected
combined artifact or whole Heavy16 traffic. These interval observations provide no
whole-execution eligibility or fee proof; see the
[measured diagnostic scope](../../../../experiments/2026-10-20-stable-page-reuse/README.md).

The newer `2e1dae35` profiler supplied a separate optimized-DWARF diagnostic for
artifact `fac30ed5`: one 507,448,704-instruction executor turn spent 94.70% in
static prepaid Wasm and bulk-operation lengths. Its ledger reconciles with zero
adjustment or unexplained charge. Of 600 selected boundary/bulk source points,
566 resolve to archived lines; this is point coverage, not charge coverage or a
pure-compute measurement. Omitted dictionary/stack detail remains explicit.
These findings motivated allocation/copy work, not a whole-workload attribution.
See [source profiling](../../../../experiments/instruction-attribution/design.md) and
[IC semantics](../../../../experiments/2026-10-21-explain/ic-semantics.md).

Optimize whole executions: compact directory access, dense native carriers,
batched owner guards, payload sharing and callback-free commit windows reduce
both computation and page fees. The SDK retains timer self-call isolation because
a trap in the initial global-timer poll has different recovery behavior. Removing
that boundary solely for fewer calls changes semantics.

Actual MAIN runtime `691ea2f9` selects bottom-up single-search insertion from
`5a9cee40`. The integrated production change is confined to Hylix Map insertion;
Set shares that implementation. Arena, WorkingSet, Storage interfaces, full-node
extents and compiled capacities stay unchanged. The source review verifies all
four integrated runtime/test files against the selected candidate. Smaller leaves,
prefix/extent APIs, dense controls and SIMD changes are unselected.

Actual MAIN Hylix **4698ffea** completes Heavy16 in
**382,011,879,541 instructions /66 rounds**, saving
**9,393,370,959 (2.40%)** against previous encoded-removal
MAIN **98597273** at 391,405,250,500 /66. Admission latency changes by
**+0.6/+0.6/+1.2s** and root-receipt latency by **0/+0.6/+1.8s**;
grown stable capacity changes by **+6,225,920 bytes**. Complete
instruction priority selects this measured result with those tradeoffs retained.
Final MAIN matches the selected `5a9cee40` comparison vectors and configuration;
its complete cycle charge is **670 higher**, so cycle equality is not claimed.

Actual MAIN Nyxus **43e09f4f** retains **105,264,785,076
/49**, all 14 audit and
67 workload vectors, every field except sequence IDs in
25,091 replicated rows, across 48 raw comparison groups. Individual query
equality is outside that claim. Both exact MAIN artifacts pass all five lifecycle
gates. Fresh native/doc suites pass **345 checks**: SDK 176 native +30 doctests
and RRts 134 native +five doctests, with 958 source guards unchanged. These
cohorts overlap dependency suites and are not a new aggregate of historical IC
fixtures. The renamed SDK Hylix probe retains its own frozen qualification.
See [final qualification](../../../../experiments/2026-10-21-hylix-bottomup/README.md).

| Complete Heavy16 metric | Hylix, 4698ffea | Nyxus, 43e09f4f |
| --- | ---: | ---: |
| Instructions, including maintenance | 382,011,879,541 | 105,264,785,076 |
| Rounds | 66 | 49 |
| Admission p50 / p95 / max | 21.0 / 29.4 / 33.0 s | 4.8 / 11.4 / 18.6 s |
| Root receipt p50 / p95 / max | 22.2 / 30.0 / 34.8 s | 4.8 / 12.6 / 19.2 s |
| Physical calls | 1,995 | 2,434 |
| Exported heap-page instructions | 61,634,880,000 | 61,367,040,000 |
| Fleet-grown heap capacity | 269,484,032 B | 269,484,032 B |
| Fleet-grown stable capacity | 285,736,960 B | 0 B |

Both complete the exact 19,200 workflows, 594,000 visits, 202,800 attempts,
180,000 endpoint messages, 360,000 frames and 27,600 blocks with zero traps,
rejects or reoffers. Final audit verifies 43,428 Hylix and
44,272 Nyxus raw rows. Same-binary comparisons use the old pinned
server and frozen v1 host, separately from the newer profiler and map screen.
Finished replicated instructions include normal maintenance; queries, aborted
DTS and scheduler-only accounting are excluded. Exported fees cover heap pages
only; the residual is not pure CPU. Capacities are grown logical memory, not
live allocation or RSS. The cooperative 500M body threshold does not cap finalization.

Previous MAIN **98597273**, runtime `3e3215de`, remains frozen history at
391,405,250,500 /66, admission 20.4/28.8/31.8s and receipt 22.2/29.4/33.0s.
It used 2,069 calls, 62,318,560,000 exported heap-page instructions and
279,511,040 stable bytes. Its complete cycle total differed by −11 from the
isolated removal candidate; exact cycle equality was not claimed. Its
[qualification](../../../../experiments/2026-10-21-hylix-encoded-removal/README.md)
does not replace the final selected artifact's receipts.

Naming changed compiled identity/static layout. Its Hylix control used 0.02849% fewer
instructions than pre-naming **82c14c8e**, but admission p50/max rise 0.6/1.2s
and root-receipt p95/max rise 0.6/1.2s. It is not a universal performance win.
Current Hylix uses **3.63 times** Nyxus instructions; parity is not achieved.
The previous removal result preserved node geometry and ownership rules; its 13,369,344-byte lower
grown stable capacity versus encoded insertion is a whole-workload result, not
a new per-record layout guarantee. Earlier independent cache/SIMD screens saved
1.95%/1.19% but worsened latency and remain unselected. See
[encoded-move qualification](../../../../experiments/2026-10-21-hylix-encoded-moves/README.md)
and the [renamed control](../../../../experiments/2026-10-21-engine-naming/README.md).

The separate probe populates three interleaved maps with 100,000 or 1,000,000
rows each in earlier committed calls. Single-insert complete means improve
about 1.17% at both scales; the 219-update mixed screen changes −0.065%/+0.792%.
At the larger scale, some read batches touch one additional 64-KiB heap region,
paying 80,000 for access and again for dirtying. Their read computation differs
by only three instructions; this is not a broad read-path speedup. Grown stable
capacities remain 41,025,536/409,665,536 bytes. The probe uses its own newer
diagnostic server and is compared only with its matching artifacts. Its means
include SDK/Wire/page work, with loading noops before uninterrupted sequences
and no subtraction. A bounded replay reproduces the affected call exactly and
attributes the extra access/dirty pair to `WorkingSet::load` incrementing the
strong counter of an `Rc<Segment>` cache entry. The allocation address within
that page is not retained; its metadata class and triggering operations are
established by the exact dictionary and installed load/store opcodes.
The earlier Rc control-slab experiment `efb7f4f6` regresses both Heavy16 and the
populated-map screen and is not integrated. The later fixed dense-slot experiments
have separate, mixed workload results below.

The separate [mutation probe](../../../../experiments/2026-10-21-hylix-map-mutation/results.md)
measures 753 public update calls and records 15 loading noops separately at
300k and 3M total rows. Encoded removal leaves the ten earlier access/insert
sequences exactly equal to encoded insertion and improves every added deletion
sequence. The selected bottom-up policy changes occupancy and tree shape: its
ascending 3M-row screen falls **35.90%**, while the 300k-row screen rises
**3.09%**. Distributed batch deletion changes −60.45%/+29.66%, respectively;
several lookups, transfers and deletion cases regress. These are exact older
probe artifacts, not a new map screen of final MAIN, a universal lookup win or
additive savings. No noop is subtracted.

The closed follow-up batch retains these unselected experiments:

| Experiment | Complete Heavy16 instructions /rounds | Decision and scope |
| --- | ---: | --- |
| Shape-preserving search + leaf prefixes | 385,380,186,301 /66 | More instructions than original bottom-up; life5 passes |
| Bottom-up + leaf prefixes | 382,888,534,880 /70 | More instructions and rounds than original bottom-up; lifecycle not run |
| Dense-fast cache controls | 393,455,396,610 /69 | Above the 391.405B removal control; unselected |

Smaller leaves reduce the separate ascending 3M screen by 6.55% and stable
capacity by 46.87%. The newly audited 300k screen saves **3.04%**, using
**21,823,488 stable bytes** versus 41,025,536 for removal, but several read and
single-transfer cases regress. Its Heavy16 is +0.033% at 68 rounds. That layout
and the prefix/extent API are unselected. Component savings cannot be added.
See the [final report](../../../../experiments/2026-10-21-hylix-bottomup/README.md)
and frozen [round-three assessment](../../../../experiments/2026-10-21-hylix-round3/README.md).

Before naming, packed live prefixes plus inline allocator metadata saved
**6.73140%** against **bb5712ad**, with lower latency. The separate populated-map
screen cost **1.9265% more** overall while scans and single transfers improved.
Those exact archived artifacts remain [previous qualification](../../../../experiments/2026-10-21-db-layout/README.md),
not an unrun map-screen claim for the renamed binary. CLOCK, owner chunks and
larger fanout remain experiments. The cooperative 500M body threshold is not a
hard finalization cap; the renamed entry reaches 511,421,889 instructions.
Native protected vectors include the user-accepted +50,045 instructions versus
`5d5fb059`; no additional Nyxus regression is introduced by naming.

Frozen earlier results remain component and historical evidence:

| Complete Heavy16 artifact | Instructions | Rounds |
| --- | ---: | ---: |
| Starting stable control, 839eeb49 | 1,132,909,046,630 | 179 |
| Previous qualified stable, b230329b | 745,060,274,341 | 123 |
| Rejected typed rows, 8970dee2 / c182f1c8 | 739,107,638,416 | 128 |
| Warm buffered arena alone, 2e1ce8f2 / dcd19888 | 705,221,613,346 | 115 |
| Dirty-key component, e0f94465 | 673,429,448,936 | 108 |
| Qualified dirty-key main, ad5861eb / 8f21ce75 | 673,429,448,936 | 108 |
| Dense-pool component, 25904736 | 653,114,199,925 | 105 |
| Previous dense main, 0e27c706 / c2e7ccce | 653,114,199,925 | 105 |
| Inline4 alone, 8c95d939 | 647,886,515,379 | 105 |
| Fused reads alone, 72bcbc25 | 629,688,851,502 | 105 |
| Previous Inline4/fused main, b993d5ad | 625,581,024,473 | 104 |
| SharedCell alone from dense, b31a0e80 | 644,198,198,701 | 105 |
| Previous SharedCell main, ac3f0441 | 621,395,602,261 | 103 |

The warm component improved admission latency to 51.6/62.4/64.8 seconds, with
125,503,280,000 observed heap-page instructions and 305,856,512 stable bytes.
Its same-artifact lifecycle and independent raw/source audit pass; see the
[buffered arena report](../../../../experiments/2026-10-20-stable-working-set/fresh-buffered/README.md).
The dirty-key main result had 47.4/57.0/60.0-second admission latency,
89,799,520,000 observed heap-page instructions and 298,909,696 stable bytes.
The dense component and its previous actual-main reproduction retain their
separate source pins. Inline4 alone improved latency; fused reads alone had
mixed latency and were not selected standalone. The previous Inline4/fused main
raised admission/receipt medians **0.6s/1.2s** versus dense while improving
p95/max latency. SharedCell alone from dense saved 1.36515% instructions but
raised both medians 0.6s; that result does not predict its gain over the 625B
combined main. Each combined artifact is a separate measurement; component
gains are not added.

The rejected typed-row experiment saves 0.798947% instructions but raises
admission latency to 57.6/68.4/70.8 seconds. Its API and RRts adoption are removed;
the [frozen report](../../../../experiments/2026-10-20-stable-working-set/typed-working-set.md)
retains its source, tests and lifecycle evidence. Component gains are not additive,
and Codec-backed RRts measurements do not qualify the separate native Plain proof.

The workload mainly exercises workflows and transport with counter-style
reducers; it does not qualify multi-gigabyte business ledgers.

The implementation amortizes module records within a frame, uses typed ownership
identities and single immutable materialization, keeps cold transient caches
small, combines shared mutable records in one allocation, reuses segment control
and payload allocations, moves unchanged encoded insertion planes, decodes
other working nodes from scoped bytes, uses
class-local slabs and bounded coherent byte buffering, groups small
live node sets, and batches peer edits within callback-free transport work. Dynamic
liveness, generation, bounds, ownership and loan checks remain. Stable-specific
buffering/metadata are evaluated on complete instruction and latency costs;
removing machinery is not an independent objective. Heap-page trace fees do not
by themselves measure stable source/copy costs or pure computation.

The tiny parent-row edit helper was removed after its worktree improvement failed
to transfer to the main artifact. Full-zero workspaces and packed descriptors
also lost on instructions. Earlier results, the separate byte/materialization
tradeoffs, exact artifact identities and lifecycle scopes remain in the
[previous combined report](../../../../experiments/2026-10-20-stable-simplification/integrated.md).
Historical promotion/Motoko and first stable controls are preserved in
[promotion qualification](../../../../experiments/rrt/qualification/native-promotion-2026-10-20)
and the [previous integration](../../../../experiments/2026-10-20-store-next/integrated.md);
they retain their exact sources and are not measurements of the newly merged backend.

The frame-buffering SDK at frozen source `c5750e15` passes
actual wasm64 qualification with twelve fresh artifacts: three ordinary SDK
groups, four generated-root groups, seven stable ownership/conversion groups
and the million-row sliced conversion. Tests cover repeated projected writes,
forgotten module/nested guards, current buffered owner retirement, dirty-source
conversion, late-trap rollback, exact KEEP and fresh work. The million-row
conversion takes 3,198,604,082 bracketed instructions and two install rounds,
with an unchanged 331,643,072-byte allocation frontier. Stable-image digests
and retained attachment/catalog/counter checks pass; this does not claim a full
retained-heap image digest. Exact sources, artifacts and limits are in the
[buffering IC report](../../../../experiments/2026-10-20-stable-simplification/cache-gates.md).

## 9. Current limits and next work

Native collections, rooted module ownership, scoped services, explicit nested
conversion and checked drained KEEP are implemented. The final selected SDK
suite passes **206 checks: 176 native and 30 doctests**. RRts passes **139 checks:
134 native and five doctests**, with 958 source guards unchanged across the
fresh runs. Independent review verifies the final receipts. Both actual MAIN
artifacts pass all five lifecycle gates as recorded in the final qualification.
Earlier standalone, callback, timer, pending-local, schema/conversion and example
gates retain their exact frozen source and overlapping dependency cohorts; the
fresh suite is not a rerun of every historical IC fixture. No dedicated actual-IC
zero-record endpoint or Plain application upgrade is claimed. The optimization
batch is closed and no further experiments are scheduled.

The initial stable arena, codecs, same-tree records and collections passed
focused native tests and ten actual IC lifecycle gates: shared ownership, reuse, query
immutability, forgotten Cell/Map writer traps, rollback, incompatible-contract
rejection, conversion and KEEP. Conversion preserves the complete 80-byte
collection carrier, changes nine stable bytes and leaves the allocation frontier
at 36,992 bytes. See the [integration report](../../../../experiments/2026-10-20-stable-runtime/integration.md).
The current RRts artifact passes public IC drained KEEP/recovery gates and
matched Heavy16 exact-work checks. Historical SDK/root/conversion evidence
remains bound to its frozen artifacts. Explicit stable
ownership and the retained kernel anchors remain important limitations.
Hash/Radix/spatial
collections from the removed encoded Store are not exposed as if they already
worked here. Memory declarations, owning catalog closure, scoped service adapters
and ordinary transient root inventories are generated. Custom interpretation
inputs and owner-local construction/conversion remain explicit. Large
business ledgers and nontrivial reducers need dedicated workloads; Heavy16 mainly
measures workflow/transport machinery. Broader pending-work upgrades, moving compaction,
tracing collection and automatic workload placement remain future designs.

Source-pinned local-work KEEP passes ten dedicated actual IC checks, including
reordered transient drivers, unchanged absolute deadlines, changed-source and
changed-namespace rejection, late restore rollback, live callback rejection and
physically idle uncertain-effect rejection without replacement sends. This is a
narrow native RRT opt-in, not automatic support for pending RRts/remote work.
An invalid source-only contract without a graph signature fails const evaluation
when the definition is used. The source/helper/configuration closure itself is
still explicitly authored.

Stable integration is measured against a fresh retained control, with a
separate `rrts/` workload port. It keeps one Store tree with small retained module
descriptors, stable domain records and transient decoded snapshots. Native
directory and attachment metadata remain retained kernel anchors. The
[stable implementation report](../../../../experiments/2026-10-20-stable-runtime/README.md)
records the implementation lanes, placement disclosure and matched measurement
requirements. Stable API/copy charges must be measured separately from heap-page
tracking. Segment hits can avoid provider calls; misses still pay the stable
API/copy charges and heap buffering costs.

[Conventions](../../convention.md), [composition goals](memory-layout-and-goals.md),
[locality](automatic-locality.md) and [status](../docs/status.md) describe the same
selected implementation. There is no compatibility obligation to abandoned
prototype formats or APIs.
