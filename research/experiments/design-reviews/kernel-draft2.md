# Historical draft: superseded by the implemented Store

This is the original Draft 2 proposal from 15 October 2026, retained for research.
Its APIs, open choices and qualification agenda are not current implementation
claims. The [current whitepaper](../../archive/docs/ver1/design/kernel.md), [SDK guide](../../../ver1/crates/cdk-rsx/README.md),
[application conventions](../../archive/docs/convention.md) and
[verification record](../../archive/docs/ver1/docs/verification.md) supersede it.

The implemented system is cdk-rsx with one Store over retained and stable64
arenas on wasm64. See the [current backend contract](../../../ver1/docs/backends.md).
The temporary wasm32 experiment is no longer a supported target.
Generated root hooks guard runtime quiescence, validate saved
contracts, convert the root synchronously and reconstruct runtime bindings.
KEEP preserves the retained metadata needed by both arenas; DTS slices remain
inside one atomic installation. Current lifetime accounting uses counted
persisted references and bounded reclamation; there is no tracing collector or
local undo journal. Recommendations below about the initial target, a separate
schema compiler or unimplemented hybrid storage belong to the historical
proposal. The current wasm64-only profile follows the linked contracts; the old sketches
are not instructions to restore superseded APIs.

# A Persistence Kernel for Modular Rust Canisters

**Design whitepaper · Draft 2 · 15 October 2026**

This paper specifies a proposed persistence kernel for Rust canisters on the
Internet Computer. It is an architecture and a set of implementation obligations,
not a description of an implemented library. The concrete port requirements are
in [needed.md](../../archive/docs/ver1/design/needed.md). Source findings, platform details and review decisions
are collected in [research/](README.md). API examples are sketches.

## Abstract

Takt, Reactor, Rechain and their application modules depend on persistent,
independently owned state. Their Motoko implementations compose nested mutable
collections, preserve shared identities, reconstruct executable behavior after
upgrades, and evolve stored representations through explicit conversions.
Financial and transport uncertainty add a stronger requirement: an upgrade must
preserve the meaning and identity of unfinished work.

The proposed Rust kernel preserves this programming model through named module
roots, typed durable handles, versioned records, independently accessible
collections, and resumable migration. Its contracts separate durable authority
from ordinary transient Rust objects. The lead prototype is a generated,
controlled retained arena, including hybrid placement of bulk bytes in stable
memory. A stable-memory-only backend supplies a reference design and comparison
path, not a required implementation dependency. The proposed
performance backend uses independent collection roots over a shared allocator,
with compact storage for small maps and reusable pages for larger trees and
sequences. Logical collections do not consume individual MemoryManager IDs.
This is a design target to qualify against a simpler shared-table baseline,
not a measured performance result.

Motoko provides important precedents: a versioned persistence anchor, an explicit
division between persistent roots and transient behavior, compatibility checks
before interpretation, preservation of aliasing, and bounded relocation. Its
retained heap additionally depends on compiler-generated layouts, root tracking,
barriers and linker changes. This kernel adopts the applicable principles without
requiring arbitrary ordinary Rust allocations to become persistent. A controlled
persistent arena with generated layouts is a different, deliberately scoped option.

The central guarantee is conditional and testable: for supported storage formats,
owner schemas and lifecycle transitions, each committed state can be reopened
without losing reachable data, changing durable identities, or exposing a partly
installed migration. Application policy continues to decide when work may finish,
when uncertainty is resolved, and when state may be reclaimed.

## 1. Problem and scope

The desired unit of composition is a small stateful module:

1. Its memory contract defines all of its stored types.
2. Its constructor establishes a persistent root once.
3. Its runtime binds to that root after installation or upgrade.
4. Other modules use its public operations and read-only selectors.
5. A later release can change its representation without rewriting unrelated
   module state.

The existing mosup implementation supplies a shell containing an optional value,
access, conversion and retirement of the old shell. Motoko supplies persistence
of the reachable object graph. A Rust equivalent must provide both a durable
root protocol and a way to represent the graph beneath it. [S1]

The first implementation targets the graph shapes required by the current
libraries: nested collections, records and variants, shared immutable data,
multiple references to the same owner-controlled object, and references to
longer-lived resources such as Rechain's page pool. Execution and message graphs
can contain cycles of logical IDs. Their storage lifetimes are explicit.

The reference design uses explicit scopes rather than tracing arbitrary Rust
pointer graphs. Durable closures, futures, vtables, borrowed native references
and unqualified standard-allocator state are outside that contract. A generated
persistent arena can preserve explicit layouts and offsets without preserving
all Rust heap objects. Tracing or compiler instrumentation remains an option
if a demonstrated workload or authoring benefit justifies its obligations.

The safety obligations are stronger than the implementation preferences. Do not
lose committed state, reinterpret unsupported bytes, reuse an unresolved effect
identity, or reclaim retained resources. Tree family, page geometry, compiler
integration, cache strategy, scope helpers and backend placement remain open to
better evidence. Existing library shapes are qualification workloads, not a
requirement to reproduce every implementation detail.

Custom memory allocation, persistent layouts, memory-specific startup/linker
integration and build tooling are within project scope. Existing memory crates
are optional components, references and benchmark baselines. IC async machinery
stays unchanged: executors, futures, call routing and callback ABIs are outside
this project. The memory layer integrates with the chosen runtime's allocation
lifetimes and upgrade lifecycle while defining its own persistent ABI.

This project starts with a fresh Rust V1 format. It does not add speculative
historical decoders or convert existing Motoko installations. Future conversions
are introduced only for actual published source formats.

## 2. What the Motoko implementation teaches

The compiler checkout inspected read-only is
`../motoko_experiments/motoko_sha`, commit
`9f6ebeedc547e389a0529b4c91442e46b88fcbe0`. The requested path
`../motoko/motoko_experiments` was absent in this workspace.

### 2.1 Retained bytes require a representation contract

Motoko's enhanced orthogonal persistence retains Wasm main memory and uses a
compiler/runtime layout that remains meaningful across program versions. The
inspected implementation places persistent metadata at 4.5 MiB and starts its
dynamic heap at 5 MiB. These are observations about that implementation, not
addresses proposed for this kernel. The leading comment in `persistence.rs`
mentions 6 MB; the constants and design document establish the actual inspected
layout. [M1, M2]

The metadata includes a format identity/version, the stable actor root, type
descriptors, incremental collector state and other persistent roots. The runtime
checks the persistence version before resuming. A compatible ordinary upgrade
does not serialize the entire live heap. [M2]

Rust's `repr(C)` is useful for tightly controlled runtime headers, but applying
it to an application struct does not make its `Vec`, `String`, pointers,
allocator or executable references upgradeable. Motoko's own runtime comments
require layout assertions alongside shared representations. [M6]

### 2.2 Compatibility is checked before old data is interpreted

The compiler emits persistence type descriptors. Their persistent representation
uses relative offsets; temporary absolute-address tables are reconstructed for
checking. The runtime compares the old and new descriptors and rejects an
incompatible upgrade. [M3]

This relation is not ordinary wire compatibility. Mutable aliases require
invariance, and some Candid-compatible transformations are not compatible heap
transformations. For example, adding an optional field to a nested record is not
automatically an in-place Motoko heap extension. Adding an actor root field is a
different operation: generated recovery code retains existing fields and lets
new fields initialize. [M1, M4]

The transferable principle is to validate the stored contract before granting a
typed binding. The proposed kernel initially accepts exact schemas or explicitly
declared readers/conversions. It does not need a universal structural subtyping
engine to enforce that rule.

### 2.3 Sharing and reclamation are part of persistence

The runtime distinguishes persistent roots from transient roots. Incremental
collector state survives upgrades, and compiler-generated reads, writes and
allocations cooperate with forwarding and marking barriers. Reconstructing the
actor also reconstructs transient fields. [M2, M5]

Motoko tests explicitly exercise two fields sharing one mutable array, shared
records, and cycles. A tree serializer that duplicates those values would change
program behavior. [M7] The Rust kernel therefore makes identity explicit:
references to one durable object remain references to one object.

### 2.4 Large representation changes need bounded relocation

Motoko's graph-copy mechanism is an explicit path for changing persistent heap
layouts. Its generic copying algorithm records a source-to-target forwarding
relation, avoiding duplicate copies of shared objects. Work and cleanup advance
in increments, with instruction and memory-access monitoring. Ordinary program
execution is gated during this process. [M8]

We can adapt the forwarding relation, durable work cursor, separation of copying
and cleanup, and bounded work accounting. The Rust kernel need not adopt Motoko's
object tags or serialize its entire heap.

### 2.5 Direct reuse has limits

| Motoko mechanism | Use in this kernel | Additional work |
| --- | --- | --- |
| Persistence anchor and version check | Small durable bootstrap header and catalog | Define our own byte format and storage location |
| Persistent versus transient roots | Module roots versus runtime bindings | Explicit Rust registration and access capabilities |
| Type descriptors and pre-open checks | Stored schema identity and declared compatibility | Generate frozen codec manifests; validate them at binding |
| Sharing-preserving graph copy | Relocation map for explicit object migrations | Durable cursors, typed converters and owner gates |
| Instruction and memory work monitor | Bounded migration/reclamation steps | Measure actual backend costs and enforce item-size limits |
| Region metadata and logical addressing | Reusable byte-pool design reference | Integrate with the selected stable-memory manager |
| Moving collector and write barriers | Optional future managed-heap research | Compiler/API instrumentation, root discipline and auditing |
| Passive data segments and controlled startup | Relevant to a future retained-heap backend | Custom linker/build pipeline, allocator and ABI qualification |

The inspected linker converts the Rust runtime's active data segments to passive
segments and inserts controlled startup loads. Linking `motoko-rts` into an
ordinary Rust canister would not reproduce that machinery. [M4]

Any future source extraction must preserve the source revision and applicable
notices. This repository currently contains original design prose and source
references; it does not vendor runtime code.

### 2.6 The transferable parts of mo:fast

The inspected `mo:fast` map is a managed B-tree whose native operations are
emitted as Wasm by a compiler plugin. It is not a standalone Rust map in the
Motoko runtime. Its degree-16 layout holds up to 31 entries, uses binary search
inside nodes, and specializes scalar comparisons when their semantics are
known. Keys and payloads remain shared Motoko values. Splits move references
rather than serializing application payloads. [F1, F2]

The Rust design adopts specialized lawful key ordering, bounded structural
cells, distinct operations for discarding or returning old values, and streamed
iteration. It does not copy that fanout without stable-memory measurements.
The plugin's managed loads, forwarding and mutation barriers cannot be lifted
into an ordinary Rust stable-memory store. Its queues and history rings also
justify specialized sequence primitives rather than implementing every
collection as a map. [F3]

## 3. Model and invariants

Let committed state be:

~~~text
K = (format, allocation_map, module_catalog, objects, collections,
     scopes, pins, byte_pool, migrations, reclamation_jobs)
~~~

Each module has a permanent owner identity. Each object and collection belongs
to exactly one owner and one lifetime scope. Root records connect modules to
their stored resources. A handle identifies a resource; it is not a memory
address and does not by itself authorize mutation.

The kernel must maintain these invariants:

| ID | Invariant |
| --- | --- |
| K1 | Nonempty storage is interpreted only after its format and allocation identity have been validated. |
| K2 | A complete logical identity is never reassigned. Reusable descriptor slots and physical allocations carry checked incarnations; counters never wrap. |
| K3 | Every typed open verifies owner, kind, schema family and supported representation. |
| K4 | Every accepted command leaves its required records, indexes, counters and ownership edges mutually consistent. |
| K5 | No persistent write authority escapes the owning runtime or its authorized commit/migration boundary. |
| K6 | A root becomes active only after all required target state is complete and validated. |
| K7 | Saved message bytes and domain identities are unaffected by physical relocation. |
| K8 | Reclamation requires owner authorization and cannot remove pinned or reachable live state. |
| K9 | Maintenance advances with bounded instructions, bytes, allocations and durable progress. |
| K10 | Runtime views and handlers are rebound and timers are rearmed. Ordinary physical callbacks must drain before Wasm replacement; durable IDs do not reconstruct native futures. |
| K11 | A small control-field update does not implicitly rewrite an unbounded retained payload. |
| K12 | Cache contents cannot survive reuse of an allocation under another identity or interpretation. |

These are storage guarantees. The kernel cannot infer that a reservation is safe
to release, that a remote payment failed, or that a workflow definition change
preserves business meaning. Those decisions remain with Rechain, Reactor, Takt
and the application.

## 4. Identity and version domains

The following identities must remain separate:

| Identity/version | Meaning |
| --- | --- |
| Kernel format | Bootstrap, catalog, handle and metadata encoding |
| Backend format | Stable-structure and allocator representation |
| Physical store key | Permanent identity of a backing allocation |
| Module key / OwnerId | Permanent module instance identity, independent of Rust paths |
| Schema family / version | Meaning and encoded shape of an owner's stored values |
| Root generation | Which complete representation of a module is active |
| Resource serial | Nonreused identity of one logical object or collection |
| Descriptor slot | Reusable location through which a resource is opened |
| Physical allocation incarnation | Distinguishes reuse of a node/chunk address |
| Collection mutation revision | Invalidates cursors after structural mutation |
| Binding epoch | Validity of reconstructed runtime bindings |
| Workflow definition version | Executable graph and operation compatibility |
| Wire reader version | Ability to interpret queued protocol payloads |

Permanent keys are explicit declarations. They are not derived from Cargo
package versions, `std::any::TypeId`, source paths, enum position or link order.
Names can map to compact numeric IDs in the persistent catalog. Existing
assignments are retained; checked counters allocate new IDs.

A schema update does not rename its physical store. Creating a new generation
of a collection does not consume another MemoryManager slot. Existing workflow
namespaces, chain IDs, block IDs and operation keys remain domain identities;
they are not replaced with storage IDs.

For Takt, the generic library memory version, each concrete workflow memory
version, and its graph definition version stay independent. A frozen concrete
contract pins the library contract it embeds. A current Rust reexport selects a
schema for new implementation code; changing the reexport cannot migrate bytes.

## 5. Layers and minimal kernel modules

~~~mermaid
flowchart TB
    A["Application reducers and workflow payloads"]
    B["Takt, Reactor, Rechain runtimes"]
    C["Typed module roots, handles and commit access"]
    D["Schemas, collections, migration and reclamation"]
    E["Allocation registry and selected backing profile"]
    F["IC stable64 and/or controlled retained memory"]
    A --> B
    A --> C
    B --> C
    C --> D
    D --> E
    E --> F
~~~

The proposed kernel is a storage/runtime library with optional generation and
build tooling. Workflow execution and scheduling remain with the existing owners.

| Module | Responsibility |
| --- | --- |
| `substrate` | Checked backing domains, reads/growth and allocation binding |
| `format` | Fixed bootstrap/header encodings, checked lengths and discriminator handling |
| `catalog` | Module roots, permanent identities, supported schema registrations and lifecycle |
| `codec` | Frozen codec/layout profiles, checked interpretation and ordering-preserving keys |
| `handle` | Owner/kind/schema checks and binding-epoch validation |
| `collections` | Cells, ordered maps/sets, sequences, queues and history rings |
| `bytes` | Immutable blobs, reusable page pool and chunk/arena handles |
| `commit` | Synchronous write batches and owner-scoped capabilities |
| `migration` | Durable representation-transition plans and cutover |
| `reclaim` | Durable scope/collection retirement and bounded deletion |
| `binding` | Explicit host composition, transient reconstruction and readiness gates |

These can begin as modules in one crate. Separate crates are justified by
dependency or auditing boundaries, not by a need for one crate per concept.
Business action types, retries, participant methods and graph control flow stay
outside the kernel.

## 6. Reference storage backend

This section makes the stable-only reference concrete. The preferred retained
and hybrid prototype is described in §18. A custom stable-memory registry can
replace an existing manager; MemoryManager's slot namespace is not a kernel limit.

### 6.1 One physical manager, many logical collections

Use one manager for a concrete canister's stable memory. A small set of
permanently named virtual memories backs the following logical services. They
can share one virtual memory; the list does not require a slot per service:

- Kernel metadata and the module catalog.
- Object/collection descriptors.
- A shared allocator holding independent collection trees and small records.
- Maintenance journals and durable progress.
- Byte-pool data and its mapping/free-space metadata.

Exact slot numbers are installation policy, recorded and frozen by the chosen
allocation registry. They are not assigned per execution, peer, chain or nested
map. The inspected stable-structures manager has 255 usable IDs and grows
virtual memories in buckets. This is a physical allocation domain, not a limit
on the number of logical collections. [R1]

`ic-memory` is a candidate allocation adapter. Its current design validates
permanent store-to-slot ownership before opening stores. It does not validate
record schemas or perform application migrations. Its 0.41.0 ledger release
also explicitly changes earlier persisted ledger formats without supplying a
converter. Pin and qualify that dependency as part of the backend format. [R2]

If another allocation adapter is selected, it must provide equivalent ownership
checks. Two independent managers must never initialize the same physical
address space.

### 6.2 Bootstrap format

The kernel superblock lives at offset zero of its own virtual metadata memory,
not at physical stable-memory offset zero. Physical offset zero belongs to the
selected manager; with ic-memory its governance allocations also belong to that
adapter.

The superblock has an explicit byte encoding containing a magic discriminator,
kernel-format version, backend-profile identity, initialized-state marker and
catalog locator. Integer widths, byte order, reserved-field rules and length
limits must be specified before V1 is published. Rust struct layout is not its
encoding.

Bootstrap proceeds as follows:

1. Classify backing storage as fresh or as a supported manager/registry format.
2. Validate the complete physical allocation declaration.
3. Open the kernel metadata store and validate its superblock.
4. Recover the module catalog and outstanding maintenance descriptors.
5. Check this binary's bounded set of module/schema declarations.
6. Construct only bindings whose dependencies are ready.

A known store with an absent header, invalid root, unknown mandatory format or
unsupported schema fails closed. No decoding error is converted into an empty
store. An omitted historical module is retained, not implicitly deleted.
Fresh initialization and recovery are separate code paths.

Checksums may detect accidental metadata damage; they do not make incompatible
data compatible or provide authorization. IC message rollback supplies the
atomicity of writes. A native file backend requires its own transaction/crash
protocol before it can claim equivalent durability.

### 6.3 Record and key encoding

A logical record carries a schema family, schema version, checked payload length
and encoded body, either directly or through its collection descriptor. Empty
data, a missing record and an unsupported version are distinct outcomes.

Use an explicit tagged encoding for evolving records. CBOR with fixed field tags
is a reasonable initial candidate; exact codec options and byte fixtures must
be frozen. Frequently updated control records may instead use a generated fixed
layout or bounded field directory with separately declared evolution rules. These
profiles need explicit identity and fixtures too; the choice must not force
whole-payload serialization on every field update. Required field removal, defaults, enum tags and unknown-field policy
are declared per schema. Generic Serde derives alone do not define this contract.

Keys have a separate, stable order encoding. Composite keys need unambiguous
framing and deliberate component order. A tuple comparison over decoded values
must agree with the backend's ordering. Changing key order requires rebuilding
the index. In particular, sorting Candid-encoded bytes does not automatically
implement numeric or domain ordering.

Variable-sized values use a backend representation that permits growth, such as
`Bound::Unbounded`. Application byte/count limits remain mandatory. Immutable
fixed-width index records can use fixed encodings. A persisted collection's
fixed-size assumptions cannot be silently changed.

Storage bytes, ordinary Candid wire bytes and Rechain canonical block bytes are
three contracts. No storage codec is implicitly used for network identity or
canonical block hashing.

### 6.4 Shared allocation and bounded descriptor resolution

The backing allocations contain one common reusable pool, or a few deliberately
separated pools with explicit capacity accounting. The allocator subdivides
backing chunks into a finite set of slab classes for small records and compact
maps, bounded tree pages, descriptor pages and chunked byte/log extents.
A tree page is not an IC 64 KiB page or a MemoryManager bucket. Tiny maps must
not each reserve an entire backing page or bucket.

Empty slabs return to the common pool. Free lists or bitmaps locate reusable
space without scanning all collections. Large objects can use noncontiguous
chunks; contiguous-run I/O is an optimization. Allocation, initialization and
freeing have per-operation limits, including when stable memory must grow.
A large request advances through explicit chunk progress rather than an
unbounded free-list initialization loop.

A durable typed handle contains a reusable descriptor locator and a nonreused
resource serial:

~~~text
ResourceRef = (descriptor_slot, resource_serial)
Descriptor = {
    resource_serial, owner, kind, schema_and_order, scope,
    lifecycle, access_revision, representation, length,
    allocation_membership_head
}
~~~

A paged slot directory resolves a slot by arithmetic within its page and a
bounded-depth directory lookup between pages. Directory geometry is a backend
format choice. Reuse freed slots before growing the directory. The slot stays
fixed while its resource is live; backing descriptor pages can move through the
directory, and resource data/root pages can move independently. Validation
checks the serial before reading the descriptor as the expected resource.

After complete reclamation, a slot can be reused with a fresh serial. An old
handle fails even when the replacement has the same owner and schema. This
avoids a permanent descriptor for every historical collection. Serial overflow
fails explicitly. Direct resolution means bounded indirection, not a promise
of a single stable read or an always-hot cache.

The allocator records `scope -> resources -> physical allocations`. Membership
changes commit with allocation and publication of references. Intrusive links
or equivalent bounded indexes allow cleanup to find owned pages without
loading application values or reconstructing the map. Shared blobs and shared
records are separate resources; their storage never belongs simultaneously to
two independent allocation lists.

Stock StableBTreeMap owns an allocator that assumes exclusive use of its
backing memory. Independent trees sharing this pool require an explicit
allocator-aware implementation or adaptation, not overlapping ordinary map
instances. Rechain's pool is a useful ownership precedent, but its current
multi-page growth/release loops are not kernel work-budget guarantees. [R5, S5]

### 6.5 Physical references and caches

Internal node/chunk references include pool, location and allocation
incarnation. Public handles never contain native pointers. A shared cache keys
physical entries by that full identity; decoded entries also identify the
collection and schema interpretation. Reallocation invalidates old cache
entries, and reads validate the expected allocation identity before reuse.

The entire kernel has a bounded cache budget, accounting for decoded keys,
records and buffers as well as raw pages. There is no default private cache for
every logical map. Cache small structural metadata preferentially; a returned
large value must not silently enlarge it. Cold startup does not eagerly open
every collection.

Start with write-through persistence and clean read caches. Mutation updates or
invalidates affected cache entries before dependent reads. Promotion, root
splits, transfer, retirement and migration invalidate the relevant descriptor,
cursor or binding revisions. Allocation ownership and cache changes occur in
the same IC execution; a trap rolls back both Wasm and stable state. A native
backend requires an explicit rollback harness to test this property.

Any future dirty cache, background compaction or copy-on-write tree generation
requires a separate correctness and cost argument. None is required for V1
local atomicity: the IC already rolls back a trapped execution.

Query behavior matters to this cache policy. Independent queries do not commit
cache fills or LRU changes for subsequent queries. They may use cache contents
committed by updates. Composite-query temporary state, replica result caching
and operating-system page caching are separate mechanisms. Benchmarks must
separate update-warmed reads, independent queries and composite queries. [I1]

### 6.6 IC memory access and locality

The public size/grow unit is 64 KiB, or 65,536 bytes. It is neither the kernel's
required allocation size nor a promise that every field access reads 64 KiB
from disk. Stable-memory reads and writes specify byte ranges and copy between
stable memory and main Wasm memory. User code has no directly dereferenceable
stable pointer. The replica's internal native stable memory does not expose a
second user-loadable memory; current upstream rejects user multi-memory. [I2]

Several distinct granularities must remain separate:

| Unit | Meaning |
| --- | --- |
| 64 KiB Wasm page | Public memory size/grow accounting |
| OS page | Page-map and protection granularity; 4 KiB on the inspected Linux path |
| Replica tracking region | Current upstream maps and meters access in 64 KiB regions; configuration and implementation may change |
| MemoryManager bucket | Capacity assignment inside that library |
| Kernel chunk/slab/node | Our allocator and collection layout decision |

The local IC checkout and current upstream differ materially. The inspected
March 2026 checkout uses the earlier memory-tracking path. The pinned October
upstream uses deterministic tracking: under its default Linux configuration,
first mapping a region and first writing it each charge 16 OS pages at 5,000
instructions per page, or 80,000 instructions per 64 KiB region. These are
source/configuration observations, not a protocol price guarantee or evidence
of a particular subnet's deployed version. [I3]

There is also a native stable-read fast path. When the requested stable OS pages
are all unaccessed in that execution, it can copy directly from the page-map
buffer into main memory instead of mapping the stable source into the tracker.
Other reads use the instrumented memory-copy path. Destination heap access still
matters. Thus an extra header read before a body read can change the path;
coalescing is an experiment, not an unconditional optimization. Neither path
implies physical disk I/O for every request. [I3]

The design consequence is to optimize both bytes copied and the execution's
working set. Pack tiny maps; keep hot descriptors, counters and upper tree nodes
near the records used together; separate cold payloads from frequently changed
control fields; reuse bounded transient buffers. Allocator/free-list, pin and
membership metadata count in that footprint. A tree node need not be 64 KiB,
and assigning each small map a separate 64 KiB extent can be especially costly.
Access locality and lifetime locality may conflict, so the allocator must be
qualified on both live access and deletion patterns.

The pinned stable read/write instruction component is `20 + byte_length`, in
addition to applicable tracking and execution work. The inspected instruction
tables charge ordinary loads/stores differently for wasm32 and wasm64. A stable64
store can exceed the wasm32 main-memory address space without requiring a
memory64 application. Select the address-width/toolchain profile explicitly;
measure whole-execution instructions, bytes and cycles rather than inferring
cost from Rust operation counts. [I3]

[The IC research note](ic-execution.md) records the exact revisions,
paths, cost qualifications and lifecycle implications. No fixed node size or
claimed performance multiplier follows from these observations alone.

## 7. Nested collections and shared identity

Rust stable structures do not prohibit nested application data. A custom
`Storable` value can encode a record containing vectors, maps and other records.
That representation is a serialized value: changing a deeply nested member
usually means decoding and replacing its containing value. It does not preserve
mutable aliases automatically, and a native stable-map object is not itself a
portable nested value. [R4]

The relevant choices are:

| Representation | Suitable use | Persistence obligation |
| --- | --- | --- |
| Nested encoded value | Small bounded records, immutable snapshots | Decode and replace the containing value; freeze its codec |
| Durable handles to nested collections | Independently changing or large state, shared resources | Preserve identity, ownership and child schemas |
| Retained managed heap | Direct persistent object access | Control the allocator, object ABI, roots, startup and evolution machinery |

The reference stable-memory backend combines the first two. Nesting is a logical property of
the module's types; it does not require physically nesting MemoryManagers or
allocating one virtual memory for each child collection.

A `MapRef<K,V>` is a typed ResourceRef. Its descriptor verifies owner, kind,
schema, key order and lifecycle; its Rust marker supplies the expected codec.
Copying the handle preserves identity and grants no write authority.

The performance target is an adaptive ordered map:

~~~text
Empty (descriptor only)
  -> Compact (byte-bounded sorted block)
  -> Tree (independent B+ tree root in the shared pool)
~~~

Promotion updates the representation in one synchronous commit without changing
the handle. The compact form has explicit byte and entry bounds. Automatic
shrink/promotion oscillation is excluded from the first implementation; shrinking
can be explicit maintenance or later use a qualified hysteresis policy.

B+ internal pages contain bounded separator keys and child references. Leaves
contain ordered key slots and small inline values or durable object/blob handles.
Large payloads do not become arbitrary overflow chains inside structural nodes.
Splits, merges and leaf compaction touch bounded pages along a bounded path.
Key length, inline-value length, node size and maximum height are checked parts
of the collection/backend profile. Their joint geometry must admit every allowed
entry with legal splits and minimum fanout. Height/directory bounds cover the
supported address space and occupancy; they are not arbitrary application
backlog quotas. Exact sizes require measurement.

B+ trees duplicate separator keys and always descend to a leaf. That is a
tradeoff accepted to separate structural work from payload size, not a claim
that B+ is universally faster than B-tree. A B-tree storing payload handles can
also isolate large values; the B+ candidate additionally favors leaf-oriented
ranges. A comparison backend multiplexes
`(OwnerId, CollectionId, Key)` entries in shared B-trees. It can pack many tiny
maps densely and reuse hot upper nodes; it remains a qualification baseline.

### 7.1 Value semantics and frequently changed records

Persistent types distinguish these cases:

~~~text
MapRef<Key, SmallValue>           value is an encoded snapshot
MapRef<Key, ObjectRef<Record>>    value identifies a shared mutable record
MapRef<Key, BlobRef<Payload>>     value identifies immutable encoded data
~~~

Small bounded records can remain inline. An independently mutable object uses
an ObjectRef so a field update need not replace the map entry or rewrite its
ancestors. Large immutable inputs, replies and wire bytes use separate payload
resources with saved encoded lengths. Do not add indirection to every scalar.

For example:

~~~text
WorkflowRoot.executions -> Map<ExecutionId, ObjectRef<Execution>>
Execution.nodes         -> Map<NodeId, ObjectRef<NodeControl>>
NodeControl             = phase, flags, attempt, input_ref, reply_ref, ...
input_ref               -> immutable typed payload
~~~

Takt phase/attempt updates and Reactor due/blocked/retry updates should touch
bounded control bytes independent of retained payload size. This separation is
an explicit frozen application/library layout, not automatic runtime reflection
that silently changes its representation. Typed payload encoding and exact
wire-byte retention remain separate contracts. [S2, S3]

A decoded value is an owned snapshot. Editing it does not persist anything
until the owning commit applies it. An ObjectRef preserves shared identity;
cloning a snapshot with reference fields preserves those referenced identities.
A deep clone is an explicit bounded operation with its own ownership rules.

### 7.2 Operations and traversal

The map API expresses the work a caller actually needs:

| Operation | Required behavior |
| --- | --- |
| `contains_key`, key-only range | No application-value decode |
| `put`, `delete` | Do not decode a discarded old application value |
| `swap`, `take` | Explicitly return the previous value |
| `len`, encoded-length metadata | No scan or payload materialization |
| `first_key`, `first_entry`, `pop_first` | Ordered access; combined removal avoids a second search |
| Scoped entry replacement/edit | One located entry and explicit apply; no persistent write from Drop |
| Bounded range | Stream only requested keys/values under byte and item limits |

Removing or replacing a reference-bearing value still processes its retention
edges. A generated/frozen visitor records them in kernel-readable durable edge
metadata at write time. Cleanup uses that ledger even without the application
decoder linked. Avoiding application-value decoding never means skipping
ownership bookkeeping.

Key order is part of the frozen schema. Use monomorphized pure scalar/composite
key operations, immutable key bytes and explicit framing. No application
comparator callback runs during structural mutation. Equal-key insertion must
specify whether the stored key is replaced; the mo:fast-compatible facade
replaces both key and value. Key/order changes require rebuilding the index.

A live cursor borrows its map, retains a bounded descent stack and avoids
materializing whole arrays. It cannot overlap incompatible structural mutation.
A durable cursor stores the full collection identity, schema/order facts and
last key or sequence, never a stack of physical page addresses. Source-frozen
migration can resume strictly after that key. A range over concurrently changing
data needs its own documented visibility policy; it is not a snapshot merely
because its cursor is durable.

An internal prepared entry token may retain a located path between preparation
and apply in the same synchronous dispatch. It carries collection revision and
binding facts. A path token is only a structural optimization. Re-seeking is permitted when
the owning prepared plan proves intervening changes preserve its validated
semantics; otherwise expected record/revision facts are checked. A semantic
mismatch requires revalidation before writes or a trap after apply begins.
No physical path token survives an await or upgrade.

### 7.3 Reactor publication as a required primitive

The current Reactor publication operation detaches a topic's recipient map and
stores that same map in a pending publication. It performs indexing work without
iterating the subscribers. Later subscription changes cannot affect the captured
set. [S4]

Represent this as:

~~~text
topics[topic]                       = RecipientSetId
open(RecipientSetId)[addr]        = ()
publications[id]                   = { recipients: RecipientSetId, bytes, ... }
~~~

One synchronous commit removes the topic's edge, installs the publication's
edge, and transfers the recipient set's lifetime ownership. A future subscription
creates a new set. The delivery driver consumes old recipients incrementally.
No recipient data copy or scan is required at publication. Transfer changes the
owning edge and access revision, invalidating old topic-bound mutation views;
a copied MapRef alone does not authorize modifying the captured set.

Publication payloads can outlive the originating execution and the publication
itself once queued to recipients. V1 uses separate owner storage for cross-owner
bytes: copy exact bytes once into Reactor ownership when needed. Inside Reactor,
explicit immutable-blob retention can share those bytes among pending deliveries.
The final publication removal releases only its own retention edge. Cross-owner
typed mutable storage handles are not part of the application API.

### 7.4 Rechain's shared page pool

Every Rechain arena references the same module-owned `PoolId`. Reopening an
arena resolves that ID through the pool service. Deserializing several arenas
must not create several allocator copies. Page ownership, free-list changes and
arena mappings commit together.

The byte pool uses reusable pages or chunks within its stable allocation.
Deleting entries from a map may reuse space within that map; it does not return
MemoryManager buckets to unrelated virtual memories. Rechain requires explicit
pool reuse across chain arenas, including reclamation of archived prefixes. A
plain append-only StableLog is insufficient for that lifecycle. [S5, R1]

### 7.5 Other structures share allocation, not one algorithm

| Structure | Representation and operation requirements |
| --- | --- |
| Cell / ObjectRef | Bounded encoded record; scoped reads and explicit replacement/edit |
| Queue / deque | Lazy fixed-capacity chunks, endpoint operations, bounded spare capacity and chunk reuse |
| History ring | Segmented retained window, monotonic sequence, indexed paging; pruning does not reset sequence |
| Small vector / attempt ring | Bounded inline slots where the declared limits make copying cheap |
| Deadline index | Ordered keys with stable tie-breakers; minimum/pop and efficient cancellation |
| Reactor sequence store | Append and prefix deletion, bounded ranges; incoming processing supports holes and delayed/blocked items |
| Rechain log | Fixed-width descriptor stream separated from bytes; length-only inspection and complete-page prefix release |
| Small chain directory | Compact/direct table for the bounded 256 chain IDs |
| Expiry bucket | Incremental queue/set consumption; equal-expiry batches never require rewriting an unbounded list |

These forms use the same handle, ownership, codec, cache and allocator contracts.
They do not force queues, rings or byte streams through a B-tree. Rechain can
coalesce contiguous physical runs for I/O while preserving correctness under
fragmented allocation. Its published certification tips/witnesses remain a
Rechain policy; kernel atomicity does not require rebuilding certification on
every business dispatch. [S5, S6, F3]

## 8. Ownership, lifetimes and reclamation

Module ownership determines write authority. A lifetime scope determines
retention. The kernel provides explicit storage reclamation, not a tracing
collector for arbitrary Rust pointer graphs.

A module root owns scopes such as executions, publications and temporary
indexes. Constructors inherit the current owner and scope; ordinary same-scope
nesting needs no handwritten pins. Resources within a scope may alias and form
cycles. Scope-parent ownership forms an acyclic forest with a checked maximum
depth. Ancestor references do not independently retain the ancestor: their
validity follows from containment and the ancestor resource's declared lifetime.

Retained references across independent scopes require a registered retention
edge. The reference no-tracing policy assigns immutable retention ranks: ownership
containment cannot increase rank, and independent retention edges strictly
decrease it. This excludes cycles mixing ownership and pins, not only cycles
of pins. Creation, transfer and adoption validate both rules. A violating edge
is rejected or the resource is moved to a suitable shared lifetime domain.
This is one implementable policy; a different collector/ownership policy may
replace it if it proves equivalent reclamation safety and bounded progress. The kernel does not collect
cycles of mutually retaining independent scopes. Cross-owner mutable handles are prohibited;
libraries exchange domain IDs, selectors and explicit byte transfers.

An ObjectRef is an alias, not proof that removing one map entry destroys its
target. Independently disposable objects inside a long-lived module need their
own retirement unit. The reference API therefore offers `OwnedMapRef<K,T>`:
a scope-aware wrapper whose entries own child scopes, while `get_ref` returns
a typed alias. Prepared `remove_and_retire` removes the owning edge and retires
the child only after domain eligibility and external-pin checks. Secondary
indexes retaining that child must release their edges in the same prepared
operation or continue to block retirement. It is not tracing collection.

Use plain inline values when cheap, execution-owned ObjectRefs when the whole
execution dies together, and owning-entry helpers for individually removed
listings or records. Replacing a plain ObjectRef never silently collects its
old target. Immutable shared blobs use explicit retention tokens and a declared
final-release retirement policy; releasing the last token authorizes bounded
cleanup of that blob, not arbitrary graph collection. Encoded wire blobs are
self-contained bytes, not hidden containers of unchecked kernel references.

Typed persistent reference fields have generated edge visitation or an explicit
frozen equivalent. Inserting, replacing and removing them updates ownership/pin
metadata in the same commit. Plain numeric domain IDs do not establish memory
retention. Same-scope references do not require a reference count on each read
or each temporary handle clone.

Retirement first checks owner eligibility and incoming obligations originating
outside the candidate subtree, including obligations to descendants. Bounded
ancestor-path summaries maintain those blockers; internal edges between scopes
being retired together must not falsely count as external pins. A denied
retirement leaves required data readable. An accepted retirement prevents new
ordinary access and records a cleanup job.

Cleanup follows `scope -> resources -> allocations` in two durable phases.
First release the retired subtree's recorded retention edges in bounded batches
while its descriptors remain allocated. Then free resource allocations and
slots. One cleanup job owns the subtree during these phases; a descendant job
cannot free a descriptor still needed by edge release. Internal aliases/cycles
therefore do not become dangling cleanup work or force reference-count cycles.

Each batch records full identities, captures its next member, updates the
relevant lists and advances its cursor in one execution. Descriptor reuse waits
for edge release, allocation cleanup and scope unlinking. Physical cleanup does
not need the application value decoder; its edge ledger remains available until
its own release is complete.

A whole collection with no crossing retention obligations can transfer its
owning scope edge in bounded work. The Reactor recipient-set case has this
shape. General transfers with many boundary edges require a staged protocol;
the kernel does not promise constant-time arbitrary graph reparenting.

Logical clear/detach can install an empty representation and queue old storage
for cleanup. Actual reclamation remains proportional to freed resources and
pages. Retired storage still counts against capacity until reclaimed, so repeated
clear cannot evade admission accounting or create an unbounded unpaid backlog.

Dropping or forgetting a Rust handle releases no persistent data. Correctness
must not depend on destructors, including entry guards. The owner explicitly
retires state; the kernel schedules and resumes the physical work.

Physical memory need not shrink. The relevant guarantee is reusable capacity
for bounded live state and bounded size distributions, with measured
fragmentation. Account separately for live data, pins, retired allocations,
reserved capacity, slab slack and pool high-water usage. No design promises a
constant high-water mark under every possible fragmentation pattern.

## 9. Synchronous commits and Rust access discipline

Atomicity covers application heap and stable-memory changes of one Wasm
execution. Several synchronous commands can share that execution; if it traps,
their application changes are discarded. A reply/reject callback is a separate
execution. Its cleanup handler may subsequently commit its own changes; charges,
logs and protocol response bookkeeping are not a general rollback domain.
Consumed callbacks are not automatically delivered again. The kernel neither
invents a stored result nor treats callback failure as certainty about the remote
effect. Durable operation identities and library recovery rules remain necessary.
[R3, I1]

Replica deterministic time slicing pauses an execution without committing a
kernel batch. Only successful execution completion commits the batch. Explicit
durable cursors are still required for work spanning messages and upgrades.
An arbitrary Rust `await` is not a commit instruction: a ready local future may
stay within one execution, and issuing an outgoing call does not protect earlier
writes from a subsequent trap before the handler yields. [I1]

The kernel supplies synchronous command batches. It does not implement a
distributed transaction and does not hold a transaction across `await`.

The baseline path is:

1. Validate using read-only owner views and immutable input/configuration.
2. Build private prepared changes; encode and check expected limits.
3. Obtain the authorized commit context.
4. Apply all affected records, indexes, counters and ownership edges.
5. Complete synchronous library consequences, including notification enqueue.

An expected validation failure performs no application mutation. If an
unexpected failure occurs after writes begin, trap so the IC rolls back the
message. Returning `Err` after partial writes is not a rollback mechanism.
Capacity preflight reduces failures but cannot guarantee physical growth will
succeed; the final allocation path must preserve atomicity too.

Rechain grants reducer write access only while invoking its private commit
callbacks after all reducers validate. A Rust prepared-change object can
represent a callback's captured data, but it must not become a public command
that arbitrary code can execute. Validation cannot observe another reducer,
read clocks, call participants or reserve persistent space.

Representation migration of reducer-owned records must also pass through the
owner's authorized Rechain lifecycle/maintenance dispatch boundary. Kernel
metadata installation is distinct from business-state mutation. The generic
migrator cannot be an alternate public reducer writer.

Views borrow a context created inside a synchronous access closure. The API must
prevent returning a view or a future that captures that context, using a fresh
borrow lifetime and a result type independent of it. Merely marking a type
`!Send` would not prevent holding it across `await` in a single-threaded canister.
Drivers retain IDs and reopen views on the next message. Private constructors,
owner marker types and this closure boundary enforce borrowed authority. They
do not constitute a Rust effect system: code may still call a global clock or
spawn an unrelated owned future. Restricted dependencies, private bindings,
architecture checks and review enforce validation purity and effect placement.
Runtime checks enforce persistent owner/schema/epoch facts. This is an internal
correctness boundary, not isolation against malicious code compiled into the
same Wasm module.

The normal API has `prepare(read, action) -> Result<Prepared, DomainError>`
followed by dispatcher-only `apply(commit, prepared) -> Output`. Prepared data
is bounded, owned and transient; it grants no mutation authority. All reducers
prepare before Rechain appends a block and invokes their private apply paths.
The dispatcher keeps an owner's validated semantic state unchanged until its
prepared plan applies: no reentrant mutation or unsupported duplicate-owner
registration may invalidate it. Semantic state revision is distinct from tree
path revision. Earlier operations in the same plan must have specified ordered
semantics; a stale prepared value is never silently applied to changed state.

An authorized `edit` convenience operates on a bounded scratch record and
explicitly writes it when its synchronous wrapper regains control. It does not
persist from guard Drop. Its apply closure has no expected business-error path;
fallible domain decisions belong in preparation. A general write-through
`transaction(|tx| -> Result<...>)` is excluded unless an actual rollback mechanism
is specified. Returning Err cannot silently promise rollback.

Allocation-backed apply reserves bounded storage inside the authorized commit,
initializes bytes and ownership metadata, publishes references/counters, and
releases replaced allocations or queues their bounded cleanup. Unexpected
failure traps. Reactor can synchronously invoke Rechain, consume an inbox item
and enqueue its response in this same IC execution; per-owner capabilities must
support that composition without exposing a global mutable store.

## 10. Module roots and reconstruction

A module root descriptor contains:

~~~text
ModuleRoot {
    owner_id,
    schema_family,
    active_schema_version,
    active_generation,
    root_object_id,
    lifecycle,
    migration_job_id?,
}
~~~

Lifecycle states distinguish ready, draining, frozen for migration, and
explicitly retired; source-cleanup progress is separate from target readiness.
Root metadata uses the kernel's small
versioned encoding rather than an owner's potentially large payload codec.

Construction is explicit:

~~~text
declare required module instances and frozen contracts
bootstrap the backing store once
open or explicitly create each module root
validate dependency readiness
bind selectors and owning runtimes once
attach their drivers to one shared scheduler
~~~

Adding a new module initializes only its absent, newly declared root. Reopening a
known module never runs an empty replacement constructor. Renaming a source file
does not affect the module key.

Each binding captures the active root generation and runtime epoch. A migration
retires its source binding; stale drivers fail ownership validation before work.
Activation happens at a controlled lifecycle boundary with no live borrowed
views or physical callbacks for the affected runtime. Draining first blocks new
effects while keeping source completion/acknowledgment handlers authorized.
Only verified physical drain permits freezing the source. A timeout does not
establish drain, and a running handler never swaps its raw memory underneath
itself.

The kernel provides maintenance readiness and bounded `step` functions, not
timers. Hosts attach migration and reclamation to the shared Reactor scheduler.
Scheduler construction must be possible before all transport stores are ready,
so migrating Reactor does not depend on running its unbound transport. It is the
same scheduler instance subsequently used by the libraries.

An owner migration and a Wasm replacement have different drain scopes. The host
and existing IC runtime establish the safe binary-upgrade boundary; this design
assumes canister-wide physical callback drain, including native future/callback
environments and relevant call contexts. The IC does not enforce this condition
for every upgrade. The memory layer consumes that lifecycle guarantee and does
not implement a new callback ABI. Persisted Reactor deliveries and logical
response addresses can remain pending; they do not reconstruct old Rust callback
environments. [I1]

The global timer is one-shot and is cleared on upgrade. It is consumed before its
handler executes; if that handler traps, its attempted rearm can be rolled back
while the old timer remains consumed. Persisted jobs therefore make progress
recoverable, not self-starting. The shared host scheduler rearms from durable
absolute deadlines after upgrade and provides an authorized recovery kick;
subsequent ingress or completions can also restore scheduling. Timer-trap tests
must establish this recovery path without adding private polling timers. [I1]

## 11. Schema evolution and independent upgrades

### 11.1 Compatible reading

A schema can explicitly support reading an older encoding with defaults or
optional fields. Compatibility requires defined tags, types, defaults and
semantics. Unknown mandatory variants or unsupported versions return a
structured incompatibility result; they never silently become defaults.

Read compatibility does not mean old bytes have been rewritten. Removing a
decoder requires evidence that no retained record still needs it. Pure queries
decode without performing migration writes. Lazy conversion alone cannot prove
completion if some records are never read.

For simplicity, V1 should initially use exact versioned readers and explicit
conversions. Carefully specified additive reading can be added without changing
the owner model.

### 11.2 Explicit conversion

An owner supplies a deterministic typed converter from a frozen source contract
to a frozen target contract. It performs no network effects and cannot create
replacement domain identities. A migration manifest binds the plan identity to
source/target schemas, key-order and codec identities, saved parameters and a
frozen converter revision/fingerprint. A later binary cannot silently substitute
different code under the same plan name.

Small conversions can complete within one upgrade execution after eligibility
checks. Large conversion uses a durable state machine:

~~~mermaid
stateDiagram-v2
    Ready --> Draining: block new work
    Draining --> Copying: physical handlers finished and source frozen
    Copying --> Copying: bounded conversion and cursor commit
    Copying --> Validating: target complete
    Validating --> Validating: bounded checks
    Validating --> ActiveTarget: atomic root and activation-token switch
    ActiveTarget --> Complete: bounded source cleanup finished
    Copying --> Aborting: supported pre-cutover abort
    Validating --> Aborting: supported pre-cutover abort
    Aborting --> Ready: provisional cleanup and source rebind
~~~

Draining leaves source completion and acknowledgment paths available. Copying
freezes affected source writes. Unaffected owners may continue when dependencies
permit. Incoming messages are stored under the applicable transport policy or
retained by their sender for retry; no unstored prefix is acknowledged. Persistent
intent to drain is distinct from proof that physical handlers have finished.

The job stores source/target generations, manifest identity, phase, source-order
cursor, relocation-map handle when needed, validation/adoption progress and
cleanup progress. Source/target records and batch cursor advance atomically.
Chunk progress bounds large records and blobs; an item limit alone is inadequate.

When key representation or ordering changes, scan with the source comparator
and source cursor and build a new target index. Insert with duplicate detection:
transformed-key collisions reject conversion unless a typed, deterministic merge
policy explicitly permits them. Equal counts do not prove key/value conservation.

Preserve handles for adopted unchanged resources. If a conversion creates new
resource identities, its relocation map rewrites every participating reference
in the target owner graph, preserving sharing and cycles. All incoming typed
references must be accounted for; V1 excludes cross-owner typed storage handles.
An unresolved incoming reference outside the conversion prevents retirement.
Do not leave a permanent chain of forwarding records as an unspecified fallback.

### 11.3 Bounded activation, adoption and abort

Cutover checks source generation, target validation, dependency readiness,
physical drain and library eligibility. It atomically changes the active module
root and one migration activation token. No loop over all records, collections,
retained aliases or adopted children belongs in this commit.

Adoption is staged. Each unchanged scope/resource records a transfer intent
identifying the job, source and target ownership. Membership/retention summaries
for the target are prepared and checked incrementally. Before activation those
resources belong to the source; after activation the token makes their prepared
target ownership effective. Source cleanup consults the intents and excludes
adopted resources. Descriptor/index normalization happens in bounded follow-up
steps. Foreground operations resolve effective target ownership through the
token and modify current target metadata. Normalization checks the full resource
identity and pending job, removes indirection, and never restores a preactivation
snapshot over newer writes. Source cleanup rechecks effective ownership; slot
reuse or target retirement cannot turn a stale source member into a free target.
Permit at most one unresolved transfer intent per resource; normalize it
before another representation transition. The job cannot be deleted while any
intent still depends on its token.

An unchanged child keeps its frozen codec and order contract. Changing a parent
schema does not reinterpret its children. A root generation is separate from a
resource's allocation serial, physical page incarnation and iterator revision.

Before cutover the source remains authoritative. A supported abort discards only
provisional target resources and cancels intents in bounded steps. Source
rebinding waits until abort cleanup and library eligibility permit it. A binary
without the exact converter/abort manifest leaves the job gated and reports the
missing support; it does not initialize empty state.

After cutover the target may serve work while source cleanup continues. A trap
rolls back the current batch, not previous batches, and cleanup can never
reactivate the old root. Redeploying an old binary is not an automatic rollback
protocol.

After the fleet completes the transition and obsolete data is reclaimed, remove
unneeded installers, readers and runners. Retain those still required by
unresolved work or imported frozen contracts. Startup never rebuilds an entire
historical migration chain.

### 11.4 Changing the kernel itself

Module migration assumes the kernel can already open its catalog. A kernel,
manager or allocator format change therefore needs a separate bootstrap
transition, possibly an explicit bounded export/import procedure.

The bootstrap reader must recognize the source discriminator before writing.
It cannot initialize a new manager over old storage to make it readable. The
format version is a guard, not an implementation of conversion.

## 12. External obligations and behavior reconstruction

A storage migration preserves bytes and identity; a workflow-definition
migration additionally needs proof that the new executable graph can own the
saved operation.

For the target libraries:

- Drain physical handlers before upgrading or rebinding their runtimes. A task
  timeout does not cancel a call or release its physical accounting.
- Retain unresolved Reactor response addresses and expected producer identities.
- Keep Ready and entered externally addressed event waits on their original
  definition until resolved.
- Preserve request bytes, caller, memo, creation time, admission expiry and
  required reader version.
- Preserve peer lane cursors and the exact acknowledged/stored prefixes.
- Reconstruct timers from absolute deadlines. Elapsed time is not restarted.
- Retain the financial replay horizon independently of indefinite delivery retry.

These rules are evaluated by library adapters and migration planners. The kernel
exposes lifecycle gates and pins to enforce their decisions. It cannot infer a
new permission from a timeout or an unknown outcome.

## 13. Bounded work and capacity

Every maintenance operation has a progress measure and a work budget covering
records visited, encoded bytes, stable reads/writes, transient allocation and
instructions. A single record or callback must have a known upper bound because
a budget check cannot interrupt an arbitrary Rust operation.

Startup cost should depend on the bounded registered module set and necessary
metadata, not the number of queued Reactor frames or Rechain blocks. For the
Reactor port, persist counts and ready/due indexes with the authoritative lane
changes, or use a specified gated incremental rebuild. Current Motoko constructors
scan incoming frames and topic/publication counts; directly reproducing that
work over stable bytes is not the desired startup contract. Eligible work has
one scheduling entry, deferred/blocked work is not made runnable, and ordinary
idle polling is not a substitute for recovery. [S7]

Migration may need both source and target plus relocation/adoption metadata and
cleanup state. Its capacity plan must include these costs. An allocator
reservation is durable and excluded from ordinary owners' available capacity;
merely observing free bytes is not a reservation. Reserve cleanup metadata too.
Physical growth can still fail. If a batch cannot acquire its bounded resources,
it remains space-blocked with the source authoritative before cutover. The plan
must expose that state and its abort path. Never reclaim live work to make an
upgrade fit or claim guaranteed completion from a capacity estimate alone.

Reactor delivery has no application backlog quota. This does not imply infinite
physical memory. Notification enqueue must remain in the same atomic execution
as the business commit: an unexpected physical failure rolls back that message,
so there is no committed business block with a silently lost notification.
An already acknowledged incoming prefix remains stored.

The kernel must expose capacity measurements without conflating payload bytes
with allocated stable pages. Backend bucket slack, B-tree nodes, metadata,
encoded values and transient decoding all contribute different costs.

## 14. Cost model and qualification

The performance objective has three parts: search a local collection, touch
bounded structural/control bytes, and decode only requested application data.
It is not a promise that Rust or independent roots beat Motoko or shared trees.

For the stable-memory backend, let D be descriptor/capability resolution; h the
levels visited; R_i the bytes read at level i; C_i the key comparison/decoding
work; V the requested value bytes; and A allocator/ownership metadata work:

~~~text
lookup = D + sum(read_cost(R_i) + C_i) + decode_cost(V)
update = locate_cost + encode_cost(new_value)
       + write_cost(changed_nodes_and_records) + A
range  = initial_seek + visited_nodes + requested_key_and_value_bytes
~~~

Independent-root depth depends on local map size n; shared-tree depth depends
on total table size N. Fanout, occupancy, key width and cache misses determine
whether that difference matters. Opening nested handles is part of D and must
be measured. Slab slack, membership/pin writes and descriptor access are not free.

The inspected stable B-tree decodes returned values and, when saving a V2 node,
loads and rewrites that node's entries, including variable-sized data. These are
specific costs to avoid or measure, not evidence of a universal implementation
ranking. The proposed B+ layout bounds structural pages; explicit ObjectRef and
BlobRef layouts keep large payloads outside those writes. [R4, R5]

Independent maps can lose when most maps are tiny and cold, when interleaved
access thrashes many roots, when nodes are poorly occupied, or when queries
need cross-collection order. A shared tree packs small entries and shares hot
upper nodes. One large map gains little from splitting other collections.
A globally ordered query needs an explicit global index in either design.

Add replica tracking/mapping work for the distinct regions/pages touched to this
model; include both main-memory scratch and stable accesses without double
counting. For the retained arena, replace stable copy/codec terms with its
checked direct field/node access costs. A hybrid pays the appropriate cost for
each authoritative resource. Descriptor, lifetime and commit checks remain.

Compare six candidates with the same logical contracts and operation traces:

1. Current Motoko mo:fast, including scalar-specialized operations.
2. Raw Rust stable structures.
3. Kernel handles/ownership over shared tables.
4. Compact maps and independent B+ roots over the shared stable allocator.
5. Generated records/collections in a controlled retained Wasm arena.
6. Retained control/maps with stable64 bulk bytes and logs.

Measure both common-layout and individually optimized-layout variants. Giving
only one candidate indirect payloads would confound the tree comparison. Hold
total cache memory constant, include cold and warm runs, and charge all cleanup.
Motoko root detachment is cheap because GC does later work; Rust detach versus
complete reclamation must not be compared as equivalent work.

| Qualification workload | What it resolves |
| --- | --- |
| Empty, singleton, 4/16/32-entry maps; then large maps | Descriptor/slab overhead and representation crossover |
| Fixed local size while unrelated storage grows | Local-root advantage versus shared-root cache reuse |
| One hot map, round-robin maps exceeding cache, cold upgrade | Cache policy, descriptor resolution and startup |
| Scalar/composite/Blob keys, long common prefixes | Key codec/order costs and comparison bounds |
| Takt phase/queue/attempt update with large retained input | Whether control updates avoid payload-size-dependent work |
| Reactor retry metadata, prefix acknowledgment, reader deferral | Index consistency, payload retention and fairness |
| Publication capture with 1, 1,000 and 100,000 recipients | No recipient scan or replication during capture |
| Rechain descriptor reads, append, partial-page archive deletion | Log I/O, prefix correctness and cross-chain reuse |
| Huge equal-expiry bucket with bounded pruning | Cleanup work independent of bucket length |
| Promotion oscillation, split/merge cascade, allocator growth | Worst uninterrupted command cost |
| Long creation/retirement churn at bounded live size | Descriptor, slab, allocation and retention leaks |
| Repeated object replacement/deletion in one permanently live map | Owning-entry lifetime correctness; no detached-object growth |
| Copy/abort/cutover/cleanup under foreground load | Migration reserve, cache validity and progress |

Record replica revision/configuration, compiler, wasm32/wasm64 profile and build
flags. Include page/region footprint, whole-message cost, cycles, Wasm code size,
startup and upgrade work. In-message counters alone can omit charges applied
after execution in older replicas. Sample budget counters with headroom rather
than charging one system call per field. Separate queries from updates and
charge Motoko GC and Rust reclamation over equivalent complete workload windows.

Report Wasm instructions per useful operation, stable calls and bytes,
application bytes decoded/copied, heap peak, occupancy, live/free/retired/reserved
capacity, cache hits, and maximum command/turn work. Run actual Wasm to include
IC execution costs. Native microbenchmarks support diagnosis but cannot decide
the production format.

Before V1 publication, define acceptance budgets from the real library traces.
The independent-tree implementation must earn its maintenance complexity through
those results. If it does not, select the shared-table backend behind the same
handles and contracts before publication. Changing a published physical backend
later is an explicit kernel-format migration, not a free runtime toggle.

## 15. Safety arguments and verification obligations

The design admits the following argument structure; implementation must
establish each premise.

**Reopening.** Permanent allocation identities recover the same stores.
Supported headers and schema checks select the intended interpretation.
Full serial/incarnation validation prevents stale references or caches from
resolving to replacement allocations. Reusable descriptor slots keep that
guarantee independent of the number of historical resources.

**Atomic local behavior.** Every domain command either fails before mutation or
installs its records and consequences in one successful Wasm execution. A trap
undoes that execution's application changes. Callback cleanup and protocol
bookkeeping follow their separate rules in §9. No correctness argument treats
an await or a returned error as an atomic transaction boundary.

**Migration safety.** Until cutover, the source root remains authoritative.
Durable cursors and relocation mappings make copying resumable and preserve
sharing. Validation precedes atomic root activation. Cleanup cannot reach
resources adopted by the target or protected by pins.

**Reclamation safety.** Scope retirement requires owner proof of eligibility.
Durable ownership edges and pins prevent live targets from being freed.
Deletion does not recycle logical identity.

The minimum failure matrix is:

| Injection or attempted change | Required observation |
| --- | --- |
| Swapped physical store binding | Bootstrap refuses before opening application stores |
| Unknown schema or format | Explicit incompatibility; original bytes remain |
| Trap after any commit write | Real canister test observes rollback of that execution's application changes; callback cleanup is tested separately |
| Ordinary business rejection | No partial business state, block or notification |
| Upgrade after any migration batch | Resume at the recorded phase/cursor |
| Upgrade after cutover, before cleanup | Target remains active; cleanup resumes safely |
| Two references to one migrated resource | Both resolve to the same target identity |
| Stale binding after retirement | Work is refused before mutation |
| Source cleanup after collection adoption | Adopted collection remains intact |
| Physical allocation failure | No partial accepted business command or lost stored prefix |
| Unresolved response during upgrade | Same address/request survives; no replacement effect |
| Repeated create/delete workload | Descriptors and allocations reuse capacity under bounded live state; identities never wrap or alias |
| Reuse a descriptor slot or page under another schema | Stale handle/cache entry is rejected before access |
| A transformed key collides during migration | Explicit rejection or declared merge; no silent overwrite |
| Callback arrives during Draining | Source completion path works; new effects remain gated |
| Thousands of adopted collections | Activation work stays bounded; source cleanup skips adopted storage |
| Pinned descendant during parent retirement | Retirement is refused without making required data unreadable |
| Mixed ownership/pin cycle | Rank/topology policy rejects it, including at reparent/adoption |
| Target mutation/retirement before adoption normalization | No stale ownership snapshot overwrites target changes |
| Interrupt edge-release and allocation-release phases | No reused descriptor is visited by stale cleanup |
| Abort before cutover | Provisional storage is reclaimed; source authority remains intact |
| Converter changes under the same plan name | Manifest mismatch refuses continuation |
| Forget/drop a handle or entry guard | Persistent state and required commit bookkeeping remain correct |
| Delete a map without its application decoder | Allocator/edge metadata supports bounded reclamation |
| Unrelated owner consumes free space during migration | Reservations hold or a safe space-blocked state is reported |

Native Memory-backed tests validate codecs and structure behavior. Catching a
Rust panic over VectorMemory does not undo previous writes. Use an explicit
transactional test harness where rollback is claimed, and real Wasm upgrade and
trap tests to establish IC behavior.
Golden byte fixtures cover every published bootstrap, record, key and envelope
format. Cross-language vectors cover Candid messages and Rechain identities.
Model/property tests exercise arbitrary batching, interruption and cleanup order.

## 16. Decision framework and implementation boundary

The first implementation should establish the catalog, typed collections,
synchronous commits, scope cleanup and one resumable owner migration before
porting the workflow engine. [needed.md](../../archive/docs/ver1/design/needed.md) gives the staged acceptance
criteria.

Correctness obligations remain: explicit durable identity and interpretation,
owned mutation, atomic application changes, preserved unresolved effects,
reclamation that respects retention, and resumable bounded lifecycle work.
The observable library contracts are the starting qualification workload.

Preferred implementation candidates, open to evidence before publication:

- A controlled retained arena for maps and hot records, with stable64 for bulk
  payloads/logs where hybrid placement benefits the workload.
- Compact maps and independent trees over shared allocation, compared against
  shared tables and a stable-only reference.
- A slot/serial descriptor directory, shared allocator and bounded read cache.
- Explicit scopes/owning-entry helpers rather than a general tracing collector.
- Generated contracts and typed accessors over a small handwritten runtime.
- Purpose-built allocation and memory startup integration, with existing IC
  async machinery preserved and memory-crate dependencies optional.

Experiments should choose the backend, tree family, page geometry, cache policy,
field layout and degree of generation. Stronger tooling may reduce manual API
steps; a collector may simplify sufficiently complex shared lifetimes. Neither
is excluded merely because a pure library prototype is simpler. Each proposal
must preserve the safety obligations and pay for its maintenance complexity in
measured workload or authoring benefits.

Before publishing V1, select and freeze the actual byte/layout profile and the
supported toolchain. Retain room for later explicit migrations; do not conflate
prepublication design flexibility with permission to reinterpret deployed bytes.

## 17. Application authoring experience

Application authors work with ordinary typed contracts and familiar collections.
They declare a module identity, frozen data schema and constructor; bind owning
behavior and selectors once; and perform domain operations through those facades.
They do not assign slots, track pages, synchronize free lists or manage pins for
ordinary nesting inside one scope.

The following Rust-like sketches specify intended ergonomics. These macros and
APIs are proposed, not implemented or compile-verified.

~~~rust
// memory/v1.rs: published representation is frozen.
#[derive(StableRecord)]
#[stable(family = "shop.listings.root", version = 1)]
pub struct Root {
    #[stable(tag = 1)]
    pub listings: OwnedMapRef<ListingId, Listing>,
    #[stable(tag = 2)]
    pub claims: MapRef<ListingId, PurchaseId>,
}

// Listing, Amount, IDs and their complete frozen contracts belong here too.
// Listing keeps small mutable fields and a handle to immutable description bytes.
~~~

Derives emit explicit tagged codecs, size/reference visitors and reviewable
schema manifests. Key codecs declare order and bounds. Unsupported native
pointers, closures and accidental native-layout persistence fail declaration.
Custom codecs must supply the same explicit contracts; deriving Serialize alone
does not satisfy them. A frozen module may depend only on necessary frozen
contracts, never the current implementation or another live owner's schema.

The constructor receives owner/scope context and creates empty maps or child
records through it. Construction installs the root once. Known missing/corrupt
roots are errors, not a call to `Default`. A host declaration names the permanent
module instance; two instances of one Rust owner type still have distinct runtime
OwnerIds. The host consumes the owning binding into the reducer/library runtime
and exposes only its selector facade.

~~~rust
// reducer.rs: private methods registered with Rechain.
fn prepare(
    read: ReadView<'_, Listings, Root>,
    action: &ChangePrice,
) -> Result<PreparedPrice, Error> {
    let root = read.root();
    let listing_ref = read.owned_map(root.listings).get_ref(&action.id)
        .ok_or(Error::Missing)?;
    let saved = read.object(listing_ref).get(); // Owned small-record snapshot.
    if read.map(root.claims).contains_key(&action.id) {
        return Err(Error::PurchaseInProgress);
    }
    let replacement = checked_price_change(saved, action.price)?;
    Ok(PreparedPrice { listing_ref, replacement })
}

fn apply(
    mut commit: CommitView<'_, Listings, Root>,
    prepared: PreparedPrice,
    _block: BlockId,
) {
    commit.replace(prepared.listing_ref, prepared.replacement);
}
~~~

`checked_price_change` performs domain/size validation without persistent
mutation. Rechain records semantic revision facts and alone supplies the commit
view after every reducer validates. Apply replaces the prepared small Listing
record without decoding it again, changing the map entry or rewriting its
immutable description bytes. An explicit scoped edit is an alternative when a
prepared replacement is unnecessary. Storage corruption or unexpected allocation
failure traps; there is no expected business Err after partial apply.

The owning-map constructor creates a child lifetime for each listing. Its
prepared deletion helper releases required secondary-index edges and retires
that child's scope. An existing retained alias blocks retirement; an ordinary
MapRef<ObjectRef<_>> would require an explicit lifetime policy instead.

App-facing usage stays small:

~~~rust
let listing = app.select.listing(id);       // Owned domain snapshot.
let result = app.dispatch(change_price);   // Synchronous Rechain boundary.
~~~

For nested state, an owner resolves a collection/object handle inside one scoped
read or commit and uses ordinary `get`, `put`, `edit`, `range` or queue operations.
Bindings reuse checked descriptors inside that scope. New children inherit its
scope; explicit `transfer` or `retire` handles the exceptional lifetime changes.
Raw collection handles, general mutable stores and executable commit callbacks
are not returned through application selectors.

A scoped-read signature can take this form:

~~~rust
fn with_read<R>(
    &self,
    f: impl for<'v> FnOnce(ReadView<'v, Owner, Root>) -> R,
) -> R;
~~~

Private constructors, invariant borrowed internals and an output independent of
the fresh lifetime prevent a view or a future borrowing it from escaping. Owned
snapshots/IDs can leave the call. The design must prove this using compile-fail
fixtures; higher-ranked lifetimes do not prevent unrelated global effects.
No cleanup or write-back relies on Drop, which safe Rust can suppress. [R6]

Upgrades keep the same module key and supply one explicit source-to-target plan
for a real deployed transition. Tooling should show changed field/variant tags,
child schema dependencies, key order, bounds and required readers. Diagnostics
name the module, stored/expected schema, lifecycle and missing plan. Macros can
remove boilerplate; they cannot decide business compatibility or effect certainty.

DX acceptance requires a small reducer, Reader-shaped module, Takt nested node
update and Reactor publication to be readable without allocator knowledge.
Compile-fail tests cover escaped views and forged/cross-owner write authority;
runtime tests cover distinct instances of the same owner type, schema mismatch,
stale bindings, expected failure without writes, and forgotten temporary guards.

## 18. Generated persistence and backend selection

### 18.1 One schema compiler, several implementation opportunities

The proposed authoring tool is a small persistence compiler. Its first frontend
can be stable Rust derive/attribute macros; a schema DSL or richer compiler
integration can use the same canonical intermediate representation later.

~~~text
annotated contracts / optional schema language
    → canonical schema and ownership IR
    → frozen manifest + typed generated Rust + source diagnostics
    → ordinary Rust compilation
    → optional controlled Wasm transformation and final validation
~~~

The IR records explicit module/schema/field/variant identities, supported
representations, codecs, bounds, key ordering and reference-edge semantics.
Source paths, field order, Rust TypeId and compiler names are not durable IDs.
Generated code supplies root constructors, owner-scoped views, field accessors,
size/reference visitors and typed migration bindings. The handwritten runtime
API remains usable and generated code remains inspectable.

Macros operate on supplied tokens. They can emit trait bounds for Rust to check;
they do not see the resolved whole program or intercept arbitrary assignments in
callees. Cargo generation belongs in OUT_DIR and must not silently rewrite frozen
manifests. The host declares concrete module instances and supported feature/type
profiles; build validation checks a deterministic manifest for that composition.
[I4]

For a small bounded record, `commit.edit` can offer ordinary field assignment to
a temporary snapshot with explicit wrapper write-back. Hot fixed fields can use
generated projections, for example `commit.set(node, Node::attempt, next)`.
Such a projection requires a physical layout supporting the field update; a
generic serialized blob does not acquire constant-size updates from a macro.
Transient Vec and String values are useful for bounded snapshots. Persisting
their native allocator representation is a separate, unsupported operation.

Rust monomorphization already specializes typed code. Begin by measuring normal
Rust and generated Rust, including code size. A shared structural tree core with
specialized comparators/codecs may outperform duplicating the complete tree for
every type. The mo:fast precedent suggests conveying known type and representation
facts to the backend, rather than assuming all speed requires handwritten Wasm.

A Wasm stage may validate features/imports, transform marked intrinsics, control
startup or optimize a measured hotspot. It cannot recover owners, field tags,
retention rules or commit boundaries from arbitrary numerical loads and stores.
It needs frontend metadata and a versioned intrinsic ABI. Runtime schema authority
must also be ordinary data/code: generic custom sections may be stripped and are
ignored by Wasm execution. The IC-recognized retention section below is a specific
platform protocol, not a substitute for our own layout validation. [I4, I5]

A rustc HIR/MIR plugin could improve effect diagnostics or field syntax. Its
internal APIs are unstable and require a qualified pinned toolchain. LLVM passes
and custom code generation have similar coupling obligations. They remain options
when a concrete benefit justifies them. An effect-checking plugin may be valuable
before any custom code generator: ordinary derives cannot prove reducer purity.

### 18.2 Controlled retained arena

A retained backend makes generated durable records and collection nodes directly
accessible in main Wasm memory. It retains an explicitly managed arena, not
arbitrary Rust allocator objects. It uses the same module, identity, ownership,
commit and migration contracts as the stable backend; physical layouts may differ
and their backend/profile IDs are part of the durable interpretation contract.

The IC supports `wasm_memory_persistence = keep` together with the new module's
private `enhanced-orthogonal-persistence` custom section. These validate retention
intent, not Rust heap compatibility. Globals and code/table meanings belong to
the new binary. Ordinary retained bytes do not preserve native futures, closures,
vtables or unrestricted references across binary replacement. Wasm32 can use
retention; memory64 is a distinct toolchain and capacity decision. [I5]

The retained profile requires:

1. A bootstrap anchor at a controlled location, with backend/layout, allocator
   and root-catalog versions independent of ordinary Rust global initialization.
2. Explicit zones or a common manager that safely separates stack/statics,
   durable allocation and transient allocation. All allocators and memory growth
   obey that manager; the default allocator cannot claim arena-owned bytes.
3. Persistent free-space and membership metadata with the same bounded reuse and
   retirement rules. Direct main-memory access removes copy overhead, not lifetime
   accounting.
4. Controlled new-binary startup covering active/passive data, BSS, statics,
   constructors, allocator globals, stack placement and IC runtime initialization
   (including any reused CDK).
   Converting data segments to passive form alone is insufficient. The build must
   reject layouts that could overwrite durable data. Post-upgrade reopening
   rejects a missing or incompatible retained anchor; it never takes the fresh
   initialization path. A missing retention setting must fail the upgrade rather
   than silently install an empty arena.
5. Generated checked field loads/stores and nonescaping views. No persisted native
   references and no unchecked transmute of bytes into Rust enums, booleans or
   pointer-bearing structs. The unsafe core must establish validity, alignment,
   bounds and aliasing; ordinary repr(C) does not stabilize nested Vec layouts.
6. Validated schema reopening or explicit bounded conversion. Retention does not
   turn a new struct definition into a compatible interpretation of old bytes.

Transient does not mean message-local. Rust futures and IC callback environments
can survive between executions; their allocation domain cannot be reset after
each message. An upgrade can reconstruct/reset that domain only after the required
physical drain and controlled startup. Short-lived decoding scratch may have a
narrower reset lifetime when separately proved.

An external Cargo/Wasm build tool can initially implement this profile without
a rustc fork, but startup and allocator separation are substantial proof and
integration work. They are acceptance gates, not consequences of adding the
retention custom section. The first experiment should use wasm32; the current
Rust wasm64 target has a less mature toolchain and requires separate standard
library, IC runtime and import qualification. [I6]

### 18.3 Hybrid placement and optional tracing

A particularly relevant candidate places descriptors, compact maps, tree nodes,
Takt control records and Reactor due/cursor state in the retained arena, while
large immutable wire bytes and Rechain block/log arenas use stable64. Frequently
changed control data then uses direct access; bulk bytes use the larger stable
storage domain. The physical resource descriptor identifies its backing domain,
and each resource has exactly one authoritative representation. A cache never
becomes a second unsynchronized source of truth.

One synchronous IC execution can atomically change application state in both
memories. Mixed placement still requires qualified bootstrap, allocation and
upgrade protocols for both domains. Cross-backend relocation preserves public
identity through descriptor indirection and updates the backing-location metadata
only when the target is ready. The hybrid is attractive enough to prototype,
but no measured result yet establishes that its added complexity is justified.

None of these profiles inherently needs tracing GC. Scopes, owning-entry helpers
and explicit retirement cover the proposed workload shapes. If their authoring
cost proves excessive, tracing only the generated persistent graph is a narrower
alternative to persisting arbitrary Rust graphs: declared roots and generated
reference visitors already describe its edges. Incremental tracing would still
need barriers, borrowed-root rules, bounded work and recovery proofs. Keep that
option open without quietly including a collector in the initial kernel.

### 18.4 Development and qualification sequence

Proposed commands such as `cargo kernel check`, `schema`, `expand`, `inspect`,
`upgrade-test` and `bench` should make contracts, generated code and format changes
reviewable. These command names describe an intended experience, not existing
tools. Ordinary app work should consist of a contract, constructor, selectors,
private owner operations and host registration. A conversion is written only
when an actual published representation changes.

Lead with a common schema/accessor vertical slice over a controlled retained
wasm32 arena. Prove startup and allocator separation with two independently
compiled binaries and changed statics, then add stable64 bulk storage for the
hybrid experiment. Use small stable-only/raw-library baselines for comparison;
building a complete stable-only kernel first is not a prerequisite. Compare the
same nested-map and hot-record workloads across the qualified candidates.
Select a release backend only after safety, complete-operation cost and authoring
experience are measured. Do not spend a complete library port on an unqualified
memory model.

Required additional qualification includes changed constructors/statics without
arena overwrite, missing retention flags/section, stripped manifests, incompatible
allocator layout, pending async allocations, callback-trap cleanup, consumed-timer
recovery, queries that discard fills, and a trap after a DTS pause. Tests must show
that failures reject safely and leave the relevant committed state interpretable.
The compiler toolchain, storage layout and deployment procedure form one release
profile; a schema macro alone is not that profile.

### 18.5 Memory-manager scope and runtime boundary

The project owns the persistence layer and its memory integration:

| Component | Owned responsibility |
| --- | --- |
| Backing-memory access | Checked main/stable-memory access and growth for the selected profile |
| Memory startup integration | Persistent anchor initialization/reopen, protected durable ranges and coordinated static/stack initialization |
| Allocation domains | Persistent arena, runtime-lived transient allocation and bounded scratch with coordinated growth and reuse |
| Resource and collection storage | Durable identities, checked layouts, extensible node allocation and reference bookkeeping |
| Lifecycle work | Schema validation, bounded migration, root activation and reclamation |
| Memory access and caches | Owner-scoped views, noncommitting query behavior, mutation/reuse coherence and bounded cache allocation |
| Build and deployment tooling | Memory-layout manifest, required linker/Wasm transformations, retention settings and final-artifact checks |

The existing IC async machinery remains outside this scope. The memory project
supplies no replacement executor, callback dispatcher, call registry, callback ABI
or message-routing system. Ordinary Rust async/await and the chosen IC runtime
continue to work as before. Reactor owns scheduling; the kernel exposes bounded
maintenance steps that the host attaches to it.

The integration contract is narrow. Runtime allocations may outlive a message and
must remain valid until their runtime releases them; only separately scoped
scratch can be reset earlier. Persistent views end before yielding, while durable
handles can be reopened afterward. The host supplies the safe upgrade boundary
before transient allocation domains are reconstructed. Memory-specific startup
must cooperate with existing runtime initialization rather than replace its async
behavior. Neither allocator may claim the other's live ranges.

There is no required MemoryManager layout or stable-structures collection API.
A custom stable-memory registry can assign its own resource namespace while
maintaining one allocation authority per backing domain. IC page units remain
platform semantics; virtual slots, slab geometry and tree layout belong to our
implementation.

Collection authors use a narrow internal allocation/access interface with checked
resource identities, owner authority, durable reference bookkeeping and layout
versions. They own their node layouts and algorithms. This supports specialized
maps, queues and future R-trees or other structures without implementing them on
top of Map. Custom nodes may use generated fixed layouts or checked byte access;
reclamation membership and commit consistency remain mandatory. Qualify this
extension boundary with structurally different collections early in the prototype.

Custom memory machinery is an explicit deliverable. Its correctness and measured
benefit determine the release profile; replacing IC async machinery is not part
of that deliverable.

## Source notes

Local links refer to the inspected sibling checkouts. Symbols are given because
line numbers may change. Tracked Motoko sources were clean at inspection;
its existing untracked `tmp/` directory was not used or modified.

- **M1:** [Motoko orthogonal persistence design](../../../../motoko_experiments/motoko_sha/design/OrthogonalPersistence.md).
- **M2:** [PersistentMetadata and initialize_memory](../../../../motoko_experiments/motoko_sha/rts/motoko-rts/src/persistence.rs).
- **M3:** [TypeDescriptor and memory_compatible](../../../../motoko_experiments/motoko_sha/rts/motoko-rts/src/persistence/compatibility.rs).
- **M4:** [EnhancedOrthogonalPersistence and upgrade entrypoints](../../../../motoko_experiments/motoko_sha/src/codegen/compile.ml), [make_rts_data_segments_passive](../../../../motoko_experiments/motoko_sha/src/linking/linkModule.ml).
- **M5:** [Collector roots](../../../../motoko_experiments/motoko_sha/rts/motoko-rts/src/gc/incremental/roots/enhanced.rs), [write/allocation barriers](../../../../motoko_experiments/motoko_sha/rts/motoko-rts/src/gc/incremental/barriers.rs).
- **M6:** [Runtime representation contracts](../../../../motoko_experiments/motoko_sha/rts/motoko-rts/src/types.rs), [region implementation](../../../../motoko_experiments/motoko_sha/rts/motoko-rts/src/region.rs). Historical region-design capacity figures are not current IC limits.
- **M7:** [Aliasing and cycles fixture](../../../../motoko_experiments/motoko_sha/test/run-drun/stable-mutable/canister1.mo), [mutable-array compatibility fixture](../../../../motoko_experiments/motoko_sha/test/run-drun/upgrade-mutable-array/version1.mo).
- **M8:** [Graph-copy design](../../../../motoko_experiments/motoko_sha/design/GraphCopyStabilization.md), [GraphCopy trait](../../../../motoko_experiments/motoko_sha/rts/motoko-rts/src/stabilization/graph_copy.rs), [ExecutionMonitor](../../../../motoko_experiments/motoko_sha/rts/motoko-rts/src/stabilization/graph_copy/limit.rs). Historical numerical budgets in the design are not adopted as current platform limits.
- **S1:** [mosup 0.1.1 shell](../../../../takt/.mops/mosup@0.1.1/src/lib.mo).
- **S2:** [Takt memory V1](../../../../takt/src/memory/v1.mo), [memory conventions](../../../../takt/guide.md), [storage policy](../../../../takt/storage.md).
- **S3:** [Reactor memory V1](../../../../reactor/src/memory/v1.mo), [scheduler](../../../../reactor/src/Scheduler.mo).
- **S4:** [Reactor Events.publish](../../../../reactor/src/Events.mo).
- **S5:** [Rechain memory V2](../../../../rechain/src/memory/rechain/v2.mo), [Arena](../../../../rechain/src/storage/Arena.mo), [RegionLog](../../../../rechain/src/storage/RegionLog.mo).
- **R1:** [Stable-structures MemoryManager](../../../../../stable-structures/src/memory_manager.rs), [Log](../../../../../stable-structures/src/log.rs), local revision `b5d1650463f477affb3d358e86b1113953fc9937`, package 0.7.2.
- **R2:** [ic-memory package contract](https://github.com/dragginzgame/ic-memory/blob/2c4a6871a805214628b35a634fba65e968e7e1ee/crates/ic-memory/README.md), [ledger format](https://github.com/dragginzgame/ic-memory/blob/2c4a6871a805214628b35a634fba65e968e7e1ee/docs/current-ledger.md), revision `2c4a6871a805214628b35a634fba65e968e7e1ee`, 0.41.0. The separate local `/srv/shared/ic-memory` checkout is older (0.6.2) and is not the API baseline.
- **R3:** [IC inter-canister execution semantics](https://docs.internetcomputer.org/guides/security/inter-canister-calls/), [IC upgrade specification](https://docs.internetcomputer.org/references/ic-interface-spec/abstract-behavior/).
- **R4:** [Stable BTreeMap custom stored values](../../../../../stable-structures/src/btreemap.rs), [Storable and size bounds](../../../../../stable-structures/src/storable.rs), at the R1 revision. The kernel's nested-handle layer is a proposed abstraction over those primitives.
- **F1:** [mo:fast Map contract and operations](../../../../motoko_experiments/plugins/packages/fast/src/Map.mo), [mutable-map plugin contract](../../../../motoko_experiments/plugins/plugins/mutable-map/README.md), plugins revision `d635e59a6dcb23f0ca7a89ddc12b6ec93845e1b3`.
- **F2:** [Native map Wasm generator](../../../../motoko_experiments/plugins/plugins/mutable-map/compiler/generator.ml): `locate`, `compare`, `split`, `replace`, scalar dispatch. This is compiler-generated managed code, not a standalone Rust map.
- **F3:** [Chunked Queue](../../../../motoko_experiments/plugins/packages/fast/src/Queue.mo), [HistoryRing](../../../../motoko_experiments/plugins/packages/fast/src/HistoryRing.mo), [IndexedPriorityQueue](../../../../motoko_experiments/plugins/packages/fast/src/IndexedPriorityQueue.mo).
- **S6:** [Rechain published certification state](../../../../rechain/src/internal/TipCertification.mo), [idempotency reducer](../../../../rechain/src/reducers/idempotency/lib.mo).
- **S7:** [Reactor transport recovery and processing](../../../../reactor/src/Transport.mo), [publication construction and fanout](../../../../reactor/src/Events.mo), [Takt engine mutations](../../../../takt/src/Engine.mo).
- **R5:** [Stable-map allocator ownership](../../../../../stable-structures/src/btreemap/allocator.rs), [V2 node loading/saving](../../../../../stable-structures/src/btreemap/node/v2.rs), [node cache](../../../../../stable-structures/src/btreemap/node_cache.rs), at the R1 revision.
- **R6:** [Rust higher-ranked trait bounds](https://doc.rust-lang.org/reference/trait-bounds.html#higher-ranked-trait-bounds), [Rust destructor rules](https://doc.rust-lang.org/reference/destructors.html). These establish language mechanisms, not a proof that the proposed API has been implemented correctly.
- **I1:** [IC execution and lifecycle research](ic-execution.md), including local `response.rs`, `call_or_task.rs`, `nonreplicated_query.rs`, `install_code.rs` and `upgrade.rs`; [message execution properties](https://docs.internetcomputer.org/references/message-execution-properties/), [global timer contract](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/#global-timer).
- **I2:** [Stable-memory API](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/#stable-memory), [pinned upstream user feature validation](https://github.com/dfinity/ic/blob/7975589f1cba0bd3a73a1cb5287a20aa9be0ac29/rs/embedders/src/wasm_utils/validation.rs#L1757).
- **I3:** [Pinned deterministic tracker](https://github.com/dfinity/ic/blob/7975589f1cba0bd3a73a1cb5287a20aa9be0ac29/rs/memory_tracker/src/deterministic.rs#L330), [default configuration](https://github.com/dfinity/ic/blob/7975589f1cba0bd3a73a1cb5287a20aa9be0ac29/rs/config/src/subnet_config.rs#L141), [stable-read replacement](https://github.com/dfinity/ic/blob/7975589f1cba0bd3a73a1cb5287a20aa9be0ac29/rs/embedders/src/wasm_utils/system_api_replacements.rs#L589); exact paths and local/current comparisons in [the research note](ic-execution.md).
- **I4:** [Rust procedural macros](https://doc.rust-lang.org/stable/reference/procedural-macros.html), [Cargo build scripts](https://doc.rust-lang.org/cargo/reference/build-scripts.html), [monomorphization](https://rustc-dev-guide.rust-lang.org/backend/monomorph.html), [rustc internal interface](https://rustc-dev-guide.rust-lang.org/rustc-driver/intro.html), [Wasm custom sections](https://webassembly.github.io/spec/core/binary/modules.html#custom-section); comparisons in [toolchain research](toolchain.md).
- **I5:** [IC keep/retention checks](https://github.com/dfinity/ic/blob/7975589f1cba0bd3a73a1cb5287a20aa9be0ac29/rs/execution_environment/src/execution/upgrade.rs#L911), [replacement execution state](https://github.com/dfinity/ic/blob/7975589f1cba0bd3a73a1cb5287a20aa9be0ac29/rs/execution_environment/src/hypervisor.rs#L267), [upgrade specification](https://docs.internetcomputer.org/references/ic-interface-spec/abstract-behavior/#ic-management-canister-code-upgrade).
- **I6:** [Rust Vec representation guarantees](https://doc.rust-lang.org/std/vec/struct.Vec.html#guarantees), [Rust wasm64 target](https://doc.rust-lang.org/rustc/platform-support/wasm64-unknown-unknown.html); these do not qualify a production IC toolchain by themselves.
