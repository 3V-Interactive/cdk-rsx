# A Native Persistence Store for Modular Rust Canisters

**Design whitepaper · Draft 70 · 20 October 2026**

## Abstract

The Store keeps one actor-owned tree of opaque module memories in preserved
wasm64 memory. Modules contain ordinary typed native values and collections
allocated through an explicit retained allocator. Transient services bind to
module identities and share scoped execution capabilities. Persistence does not
require encoding every value, assigning every tree node a resource identity, or
maintaining an ownership graph for every collection entry.

A compiled representation certificate admits the retained image before any saved
native pointer is interpreted. Explicit owner-local conversions transform accepted
source versions into the target root. The IC supplies installation atomicity,
rollback and deterministic time slicing within its finite upgrade budget. SDK
hooks hide startup, teardown and restoration from public endpoints.

This is the selected implementation in `ver1/crates/` and `rrt/`. It replaces the
previous encoded-object Store and its per-resource bookkeeping. Historical
experiments preserve the evidence; they are not an alternative application SDK.
An experimental stable arena, fixed-record adapter and offset-backed collections
reuse this module tree. They pass focused native and actual IC lifecycle gates;
the separate stable-domain-state RRT workload completes the matched Heavy16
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
transient. Ordinary retained values are recursively admitted by `RetainedData`;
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
| `cdk-rsx-memory` / `-derive` | explicit `Retained` allocator, lifecycle and recursive data admission |
| `cdk-rsx-stable` / `-derive` | stable64 arena, explicit ownership and compiled positional record codecs |
| `cdk-rsx-collections` | native containers plus stable Map, Set, Vec, Queue, Blob, String, Cell and Shared |
| `cdk-rsx-store` | module identities, opaque attachments, scopes, owner capabilities and conversion |
| `cdk-rsx-memory-abi` / `-derive` | compiled native layout and source-interpretation certificates |
| `cdk-rsx` / `-macros` | typed Wire endpoints, root lifecycle, calls, executor and timers |
| `cdk-rsx-wasm` | final artifact validation and controlled startup transformation |
| `rrt/crates/` | Reactor, Rechain, Takt and JSON workflow generation |
| `rrts/crates/` | separate stable-domain-state port of the same orchestration libraries |

Store does not depend on Collections. Native collection algorithms use Memory's
allocator and data contract. An independent crate can supply a new retained data
structure with the same allocator, recursively valid ownership, and a complete
physical/interpretation certificate. It need not invent another root or allocator.
A future R-tree or hash table needs an actual ABI recipe for its private nodes;
being an ordinary Rust container alone does not establish upgrade safety.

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

Retained `Map<K,V>` wraps `BTreeMap<K,V,Retained>`; it is currently a B-tree, not the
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
maintenance remain proposals in [the placement whitepaper](../../memorywhitepaper.md).

### Stable allocation and records

The isolated `stable-round4/fresh-buffered` research branch replaces the stable
arena below with class-local slabs and a bounded segment working set. It saves
only stable offset/generation identities, lends pinned initialized buffers to
synchronous reads and flushes dirty spans after module publication. Its distinct
`Plain` proof lends pointer-free native records directly from aligned buffers;
RRts initially uses the existing codec/collection interface as a workload adapter.
The frozen warm variant has native evidence, same-artifact lifecycle checks
and a complete Heavy16 result of 705,221,613,346 instructions / 115 rounds.
A separate dirty-only worklist variant now avoids visiting or writing clean
cached Rc metadata during finalization; its actual-IC measurements are pending. The warm
variant may retain only clean bounded cache entries across messages; committed
state remains wholly recoverable from stable bytes after discarding the cache.
The selected performance/lifecycle results below belong to their explicitly
pinned baseline artifacts, not to this prototype. See the
[working-set experiment](../../research/experiments/2026-10-20-stable-working-set/fresh-buffered/README.md)
for authoring limits, buffering lifetime, required wrapper hooks and qualification.

The experimental stable arena owns the exclusive stable64 byte provider. A fixed
anchor stores its format/contract, allocation frontier, generation counter and
size-class free lists. Allocation reuses power-of-two blocks or advances the
frontier; a block descriptor contains an offset and generation. Opening checks
fixed metadata rather than scanning allocations. Stable capacity grows in
64-KiB units; individual objects do not reserve a whole page or consume a
developer-assigned memory-manager slot.

Stable records use compiled positional codecs, independent of Rust padding.
Field order and enum variant order belong to the owner's frozen version.
`Codec` derives encoding; `StableValue` delegates explicit ownership hooks to
fields. These hooks do not run on decoding or ordinary snapshot Drop. A removal
transfers ownership to its caller; a displaced value must move to another owner
or be explicitly retired. Shared carriers require an explicit additional owning
edge. There is no automatic per-entry Store ownership graph or local journal.

The pinned IC charges the stable API and copied bytes on every nonempty read or
write. Heap-buffer and stable mapping charges are additional. Its first-read
path can copy an untouched stable source directly from the PageMap; overlapping
reads can instead map a charged 64-KiB stable region. The arena combines bounded
header/payload reads to avoid a redundant overlap when possible. This is not a
universal saving per record: earlier accesses in the same region matter. Exact
source pins and the 132-call probe are in
[the stable cost report](../../research/experiments/2026-10-20-stable-runtime/ic-costs.md).

The arena owns allocation, reuse and bounded byte access. Each collection owns
its node/record geometry, read lengths and operation-local buffer reuse. There
is no general arena cache or prefetch policy. `Storage::read_with` lends an
initialized provider workspace synchronously so a collection or codec can decode
without a second buffer and copy. The borrowed slice cannot escape the callback.
Its bounded stack backing initializes only the actual header/prefix/payload
span before exposing an initialized slice to Memory; its unused tail is never
borrowed or read. The same checked path serves copied and scoped reads.
Buffering still pays heap access/write charges and copying work; reading more
bytes is useful only when the operation reuses enough of them. This preserves
the native design's division between allocation and collection algorithms while
acknowledging that stable reads copy rather than lend durable native references.

Stable Map and Set use a separate bounded-node B-tree; their representation is
not the native std B-tree image. Queue and Vec use stable ring buffers. Blob and
String keep variable bytes out of fixed records; Cell and Shared provide explicit
mutable and shared carriers. Map ranges seek to their lower bound instead of
scanning the prefix. Searches decode only probed keys and the selected value;
existing-key replacement writes only that value's span. Encoded iterator frames
decode rows as they are yielded. A collection row `Edit` publishes on Drop;
Store's frame buffering of module records does not defer these row writes.
Collection algorithms and retirement live in Collections,
which uses the arena's Storage interface; Store has no concrete collection
dependency. Node reads target 4,080 bytes plus the 16-byte allocation header so
the arena can fuse them within its bounded 4-KiB read path.

The stable authoring API remains experimental. Persisted carriers and decoded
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
unsafe `FieldwiseValue` certificate, generated by struct `StableValue` derivation,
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

The stable adapter uses the same ModuleRef, private MemoryKey and opaque
Children. Its native Data is `stable::Record<StableData>`, a small block
descriptor. `stable::binding::Memory` lends the existing module read/write loan
over one frame-local decoded record. The first access decodes the record;
subsequent guards share its current value. After all native and collection
loans end, successful finalization retires pending owners, publishes each
remaining dirty record once and discards the transient table. Read-only frames
never publish.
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
RRts immutable payload and fixed shared-record carriers keep their cold decoded
cache behind a transient Box pointer. The stable encoding contains no pointer
or cache; first materialization fills that cache only for the current transient
carrier. Typed nonowning snapshots move allocation identities without encoding
and without acquiring a second owner. Persisting an additional shared edge still
requires explicit sharing, and retiring a changed edge still releases its owner.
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
A stable root independent of preserved heap is not a requirement. Retained kernel
anchors are an accepted part of this design; optimization targets their actual
cost rather than removing the dependency for its own sake.

Stable edit guards carry an execution-frame loan. Finalization rejects a live or
forgotten writer before a frame can return; an old epoch cannot publish into a
new provider/frame. Mutable Cell aliases share a transient borrow table whose
buffer is released when the last loan ends, allowing checked transient teardown.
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
3. Memory's `ALLOCATOR_POLICY`, Collections' `COLLECTIONS_POLICY`, Store's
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
are not currently admitted. Deriving `RetainedData` does not replace a physical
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

The final named-record one-million-row conversion used 3,210,318,319 bracketed
instructions; the complete post-upgrade used 3,231,228,513 across two default
application installation rounds (2B per slice, 300B total). The allocation frontier remained
331,643,072 bytes, and subsequent exact KEEP preserved the whole stable image
without repeating conversion. This demonstrates sliced conversion with reuse
for that layout, not unbounded migration. Smaller actual gates also verify late
trap rollback and automatic temporary-owner disposal. The earlier raw-owner
probe used 2,443,920,042 bracketed instructions; the final named-field path costs
31.36% more at the same encoded row width/frontier. Complete sources differ,
so this does not isolate field-token overhead. See
[combined qualification](../../research/experiments/2026-10-20-store-next/integrated.md)
and [ownership details](../../research/experiments/2026-10-20-store-next/ownership.md).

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
[root admission](../../research/experiments/2026-10-20-store-next/root-admission.md).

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
[upgrade review](../../research/experiments/2026-10-20-store-next/ic-upgrades.md).
An opt-in source contract without a graph signature fails const evaluation;
source/helper/configuration dependency completeness remains an explicit authoring
obligation. The namespace is bound independently in a transient service digest.
Registered transient teardown remains explicit; arbitrary static pointers are
not discovered. Active workflow migration, unresolved asynchronous handlers and
cross-compiler retained-memory upgrades remain unsupported.

## 8. IC costs and measured evidence

The pinned Linux PocketIC runtime meters first access and first write of aligned
64-KiB Wasm regions at 80,000 instructions each, resetting tracking for each
execution/callback. These charges are included in complete traced instructions.
OS 4-KiB pages and Wasm 64-KiB growth units are separate concepts. Stable reads
also involve their destination heap buffers; only exact source/runtime evidence
establishes their charges.

The RRts `stable-page-reuse` diagnostic extends the existing opt-in stable
provider counters for the first 16 synchronous Reactor controller turns. Each
JSON row resets its counters and includes Store frame finalization and the final
stable segment flush. It observes successful physical `Memory` read/write
requests below the working cache, including call/byte totals, zero-length calls,
absolute aligned 64-KiB region occurrences, repeated occurrences and read/write
overlap. It tracks at most 4,096 distinct regions and reports omitted occurrences;
region-derived summaries are lower bounds after truncation. Histograms and eight
top region IDs keep the output bounded. The scope is a controller turn, not a
complete IC message or native heap trace. Repeated requests describe API/copy
work and never imply repeated first-touch or dirty-region charges. Even the first
logical stable-region occurrence need not imply a mapping charge: the native
stable read path may bypass mapping for wholly untouched 4-KiB source ranges.
This feature and its transient table are absent from ordinary artifacts; its
instruction samples include observation overhead and are diagnostic evidence.
The bounded four-canister diagnostic captured 32 nonempty controller turns:
1,020 provider reads (4,177,920 bytes) and 1,539 writes (4,048,196 bytes),
without log gaps or tracker truncation. Its repeated 64-KiB-region occurrences
do not identify overlapping bytes or mapping bypass eligibility. The partial
eight-round slice is separate from workload qualification; see the
[capture report](../../research/experiments/2026-10-20-stable-page-reuse/README.md).
A follow-up reuses those region IDs for aligned 4-KiB read/write masks, adding
64 KiB of table memory without a second table. It classifies nonempty successful
reads against prior observed reads or writes as wholly novel, prior-overlap or
unknown when incomplete tracking prevents a novelty claim. Known overlap stays
certain despite an untracked suffix; zero-length and rejected calls add no
history. These are controller-turn observations, not true execution-level first
access or mapping-bypass eligibility. This follow-up passes 14 focused native
tests and has not been built or measured as Wasm; the 32-turn capture above is
the unchanged earlier artifact without these 4-KiB fields.

Optimize whole executions: compact directory access, dense native carriers,
batched owner guards, payload sharing and callback-free commit windows reduce
both computation and page fees. The SDK retains timer self-call isolation because
a trap in the initial global-timer poll has different recovery behavior. Removing
that boundary solely for fewer calls changes semantics.

The current selected main source **2718742c**, artifact **b230329b**,
completes the unchanged Heavy16 workload in **745,060,274,341 instructions /123 rounds**,
including ordinary certified publication and maintenance. This is **34.2348%**
fewer instructions than this round's stable control and **7.0780 times** the
qualified retained control. Stable/retained parity is not achieved.

| Complete Heavy16 | Instructions | Rounds |
| --- | ---: | ---: |
| Starting stable control, 839eeb49 | 1,132,909,046,630 | 179 |
| Selected stable, b230329b | 745,060,274,341 | 123 |
| Retained control, 5d5fb059 | 105,264,735,031 | 49 |

All complete 19,200 workflows, 594,000 visits, 202,800 attempts, 180,000 endpoint
messages, 360,000 frames and 27,600 blocks. All seven JSON graph inputs and public
Wire contracts match; 1,024 typed block samples verify, with zero traps, rejects
or reoffers. Selected stable p50/p95/max latency is
**53.4/67.2/69.6 seconds**.
Fleet-grown heap/stable capacities are 269,484,032/288,620,544
bytes, not live allocation or RSS. Finished replicated execution totals include
page fees; aborted DTS, observers and scheduler-only entries are excluded.
The 500M cooperative turn threshold is unchanged, not a hard finalization cap.

The workload mainly exercises workflows and transport with counter-style
reducers; it does not qualify multi-gigabyte business ledgers.

The selected design amortizes module records within a frame, uses typed ownership
identities and single immutable materialization, keeps cold transient caches
small, narrows read/encoding workspace initialization, groups small live node
sets, and batches peer edits within callback-free transport work. Dynamic
liveness, generation, bounds, ownership and loan checks remain. Stable-specific
buffering/metadata are retained when they reduce complete instruction costs;
removing machinery is not an independent objective. Heap-page trace fees do not
by themselves measure stable source/copy costs or pure computation.

The tiny parent-row edit helper was removed after its worktree improvement failed
to transfer to the main artifact. Full-zero workspaces and packed descriptors
also lost on instructions. Earlier results, the separate byte/materialization
tradeoffs, exact artifact identities and lifecycle scopes remain in the
[combined research report](../../research/experiments/2026-10-20-stable-simplification/integrated.md).
Historical promotion/Motoko and first stable controls are preserved in
[promotion qualification](../../rrt/research/qualification/native-promotion-2026-10-20/)
and the [previous integration](../../research/experiments/2026-10-20-store-next/integrated.md);
they are not measurements of the selected source.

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
[buffering IC report](../../research/experiments/2026-10-20-stable-simplification/cache-gates.md).

## 9. Current limits and next work

Native collections, rooted module ownership, scoped services, explicit nested
conversion and checked drained KEEP are implemented. Selected Store/Stable/
Collections packages pass **142 tests/doctests across 22 cohorts**, zero
failed/ignored; this is not a newly measured full-workspace total. RRts passed
182 native tests and five doctests before the empty-record constructor fix; its
nonempty workload and five application lifecycle checks pass again on the actual
selected binary. Empty-record borrowing/retirement/conversion/reuse has focused
native and independent source-review evidence; no actual-IC zero-record endpoint
is claimed. Older standalone, callback, timer, pending-local and example gates
retain their exact frozen source in the linked qualification packets. Dependency
cohorts overlap and are not a unique combined test count.

The initial stable arena, codecs, same-tree records and collections passed
focused native tests and ten actual IC lifecycle gates: shared ownership, reuse, query
immutability, forgotten Cell/Map writer traps, rollback, incompatible-contract
rejection, conversion and KEEP. Conversion preserves the complete 80-byte
collection carrier, changes nine stable bytes and leaves the allocation frontier
at 36,992 bytes. See the [integration report](../../research/experiments/2026-10-20-stable-runtime/integration.md).
The separate RRts port passes its complete native behavior suite, public IC
drained KEEP/recovery gates and matched Heavy16 exact-work checks. It establishes
a stable performance baseline; subsequent measured access improvements are
recorded above. Explicit stable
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
[stable implementation report](../../research/experiments/2026-10-20-stable-runtime/README.md)
records the implementation lanes, placement disclosure and matched measurement
requirements. Stable API/copy charges must be measured separately from heap-page
tracking; repeated access does not eliminate the API's copy cost.

[Conventions](../../convention.md), [composition goals](memory-layout-and-goals.md),
[locality](automatic-locality.md) and [status](../docs/status.md) describe the same
selected implementation. There is no compatibility obligation to abandoned
prototype formats or APIs.
