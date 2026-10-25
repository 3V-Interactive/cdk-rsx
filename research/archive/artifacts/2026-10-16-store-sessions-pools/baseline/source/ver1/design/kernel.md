# A Persistence Store for Modular Rust Canisters

**Design whitepaper · Draft 28 · 16 October 2026**

The public Rust type is `Store<M>`, with `store` used for application bindings.
“Kernel” in this paper names the underlying memory machinery. A `StoreId`
identifies its persisted namespace; the canister host returns a `HostedStore`
guard. This naming does not change serialized layouts or structural contracts.

The implementation is packaged consistently under `cdk-rsx`: the SDK hosts
`cdk-rsx-store`, `cdk-rsx-store-derive` generates its contracts, and
`cdk-rsx-platform` supplies the physical adapters. `cdk-rsx-wasm` and
`cdk-rsx-candid` perform native build-time work; `cdk-rsx-bench` exercises storage
layouts. Crate names are build identities, separate from stored format and codec
domain identifiers. Applications import `cdk_rsx_store` directly and use the SDK's
root marker and scoped accessors. There are no previous-name package aliases.

This paper describes the architecture implemented by `ver1`, its qualification
results, the single-root Candid canisters, and the remaining
design opportunities. Section 11 explains composed child memory and upgrades.
Section 11.4 describes the implemented root-as-actor-body lifecycle and atomic
IC installation boundary. Section 12.4 specifies the cdk-rsx runtime fork,
wasm64 build contract and upgrade drain boundary.
It replaces the earlier proposal as the current design reference. The [previous draft](research/kernel-draft2.md)
is historical research, not a list of implemented guarantees. The
[port requirements](needed.md), [implementation limits](../docs/status.md) and
[verification record](../docs/verification.md) complement this paper.

The [application conventions](../../convention.md) specify how to author memory
folders, root constructors and composed upgrades against this architecture.
The [application memory layout and goals](memory-layout-and-goals.md) explain the
intended code organization and the distinction between persistent attachments,
startup services and scoped views. [Automatic locality](automatic-locality.md)
covers physical placement separately; both arenas use the one Store namespace.

The four application builds embed their checked `.did` interfaces as public
`candid:service` Wasm metadata. Interface discovery adds no application method
or runtime Candid generator. Build checks verify the exact metadata and exports;
PocketIC qualification installs those artifacts and confirms their module hashes.

## Abstract

The goal is to use what we have learned from Motoko and its best practices to
build an even better memory store in Rust. Rust's types, ownership model, code
generation and control over representation provide opportunities to improve
performance, safety, upgrade behavior and developer experience. Existing patterns
guide the design and remain open to improvement as the prototype develops.

Takt, Reactor, Rechain and their application modules use persistent nested
collections, shared identities and independently versioned memory contracts.
Motoko supplies persistence of their reachable state. A Rust port needs an
explicit substrate that preserves these properties while allowing collections
to choose efficient representations.

The kernel separates durable identity, physical placement and executable
behavior. The application marks one actor memory root and composes module-owned
records and handles beneath it. Generated lifecycle hooks create that protected
attachment and run its typed upgrade to completion inside IC installation;
children need no individual catalog registration.
Opaque handles identify resources beneath the root; checked allocation and byte
access let collection plugins implement their own layouts. Structural codecs describe stored
data independently of native Rust layout, type names and source paths. A memory
revision is declared once per complete versioned module contract, separately from
its representation; ordinary member records need no family/version annotation.
Build-time recursive contracts protect root binding. Bounded commands, automatic
rooted lifetimes and a bounded migration engine preserve consistency without a
general tracing garbage collector. IC time slicing can suspend the installation
across execution rounds while its enclosing rollback protects the whole upgrade.

V1 exposes one logical kernel over controlled retained wasm64 and stable64
arenas. Each resource has persisted placement; typed handles can cross arenas
within the same namespace and owner graph. Module constructors choose an arena,
and subsequent child updates inherit that saved choice. One shared write frame and retention graph cover both physical stores; the IC
provides execution rollback, with no Store undo journal. There are no application-assigned numeric memory slots. Maps keep
searchable keys separate from packed value slabs, using shared allocation for
tiny maps and automatic placement groups for larger trees. The interface also
supports Cells, queues, history, blobs and an R-tree.

Qualification establishes byte-range isolation, reusable allocation, namespace
checks, independent migration and actual retained-memory upgrades above 4 GiB.
It does not establish universal performance superiority. Grouping improves
single-map index locality, while added validation and indirection can make small
value lookups slower. Those tradeoffs are measured and remain open to further
optimization.

## 1. Scope and principles

The unit of composition is a module with a complete persistent contract,
private mutation operations and read-only selectors. One actor root contains
module memories, ordinary fields and collections of further module memories. A
module-owned `memory/` directory freezes each representation in `vN.rs`; its
`mod.rs` selects the current namespace. Each successor owns the typed conversion
from its predecessor. The actor root's upgrade delegates to these
conversions and publishes their completed result together. A module's
implementation can change without changing other modules' representations;
changes to a nested typed representation can change ancestor schema fingerprints.
A semantic-only inline child revision may leave those fingerprints unchanged;
`ModuleRef` also incorporates its child memory revision into its handle contract.
In both cases the parent and actor root explicitly advance their revisions and
compose the conversion.
Nested collections are ordinary typed handles inside that contract, rather than
separate actor-level stores that an application must manually number.

The kernel owns memory access, allocation, identities, reference bookkeeping,
schema validation and bounded lifecycle work. The IC owns execution rollback. It does not own
Rechain dispatch, Reactor scheduling, Takt admission, effect certainty, remote
request identities or the IC async runtime. Those systems decide whether a
business operation or migration is eligible. Storage consistency alone cannot
authorize a refund, replace an unresolved request or prove a callback has drained.

The safety obligations are fixed; implementation choices remain revisable:

1. Reopening committed bytes preserves reachable data and durable identities.
2. Unsupported formats, foreign handles and incompatible schemas fail before
   they can be interpreted as valid local state.
3. Mutations either commit together or restore their previous logical state.
4. Reclamation respects retained references and progresses in bounded steps.
5. Migration exposes a complete source or activated target, never a partial root.
6. A collection's layout and algorithm need not conform to Map.
7. Application code chooses semantic names and contracts, not physical slots.

`ver1` is an unreleased prototype whose current storage format is 7. It provides
no compatibility with earlier experimental layouts. Freeze a production format and toolchain
before relying on deployed-state compatibility.

The product requirements do not freeze the present byte-store architecture.
Concise application code, module-owned composable memory, one persistent actor
root and explicit typed upgrades take precedence over retaining today's
descriptors, handle widths, codecs or allocator organization. A shared application
API can use different physical access strategies for retained and stable memory.
The [next architecture experiments](../../research/2026-10-16-next-store-experiments.md)
tested compiled object access, compact allocation authority, scoped publication and
host lifetime. Format 7 integrates compiled Cell/module layouts and compact private
sequence links into the rooted Store. Other experiments remain research, with
their omitted guarantees stated explicitly; they are not supported runtimes.

## 2. Motoko precedents and the Rust boundary

Motoko demonstrates the importance of a versioned persistence anchor, persistent
roots distinct from transient behavior, compatibility checks before
interpretation, preservation of aliasing and bounded relocation. Its compiler
and runtime also supply object layouts, root tracking, barriers and collection.
Those are not obtained by copying a heap image into a Rust program.

The transferable principle is to make durable interpretation explicit. A Rust
record's native layout, an allocator pointer, a vtable or a future is not the
persistent contract. The kernel stores encoded records and qualified handles.
Transient services, executable functions, caches and borrowed views are reconstructed
after upgrade.

The existing mosup shell suggests independently replaceable module roots.
`mo:fast` suggests specializing collection algorithms and representations for
known types and access patterns. Rechain's page pool suggests shared reusable
allocation beneath independent logical stores. These are useful precedents,
not requirements to reproduce their implementation details. Source investigations
remain in [design research](research/README.md).

## 3. Architecture and invariants

The application module graph, stored type contracts, collection implementations
and converters are known when building the canister. “Pluggable” collections
means independently implemented Rust modules linked into that build; there is no
runtime plugin loader or unknown module/schema discovery. A typed root binding
checks the installed contract against compiled constants, then ordinary code uses
its statically selected types. Runtime handles select data instances, not code.

The layers are:

```text
Application / Takt / Reactor / Rechain
    -> private module operations and read-only selectors
    -> typed root contracts, codecs and migration plans
    -> collection plugins
    -> resource identities, retention and allocation groups
    -> shared namespace, descriptors and tagged byte routing
    -> retained wasm64 + stable64 arenas | native test backing
```

A resource descriptor records identity, owner, retained/stable placement, lifecycle, kind/schema, logical
length, root and collection-specific auxiliary data, revision, and allocation
and retention membership. Persistent bytes describe data and maintenance jobs;
they do not preserve arbitrary Rust executable state.

The principal invariants are:

| Invariant | Mechanism |
| --- | --- |
| Identity survives placement and upgrades | Persisted kernel namespace, resource serial, catalog and saved handles |
| Reused storage cannot resurrect stale handles | Descriptor serial and allocation incarnation checks; counters never wrap |
| A resource has one owner | Owner-scoped access and same-owner retained edges |
| A public root cannot become allocator metadata | Checked allocation membership and protected group-control blocks |
| Structural changes preserve reference accounting | Generated visitors and mutation-scoped ledger changes |
| Persistent mutation failure cannot publish partial state | Immediate trap and IC execution rollback |
| Upgrade cannot silently recreate missing state | Separate format/create and open paths |
| An actor has one application root | Persisted actor-owner designation; other owners and named roots rejected |
| Root contract changes cannot bypass the declared conversion | Compiled revision, compact schema and recursive SHA-256 contract compared at binding |
| Detached application objects do not become hidden roots | Automatic disposal intent, final-pin accounting and bounded reclamation |
| Migration activation is bounded | Catalog root/generation switch after explicit target construction and validation |

This is an architectural boundary inside trusted canister code. Raw kernel
capabilities and custom collection implementations are trusted maintenance code;
the library is not a sandbox against malicious code in the same Wasm module.

## 4. Automatic identity without upgrade instability

### 4.1 Module discovery

The normal actor marks one root with `#[cdk_rsx::root]` and permits only that root's owner.
The named-attachment facilities below belong to raw stores; actor mode rejects
independent named roots. Child modules are ordinary root-reachable data.

The kernel provides one fixed default root attachment. The generated initializer
designates the actor owner, then uses `Module::create`; ordinary methods use
`Module::open`. Neither operation derives discovery identity
from a Rust type, its shape or a path from the root. Ordinary child modules are
values and allocated handles inside that root and need no catalog registration.

Plain `#[derive(Persistent)]` describes each record's structural codec. Complete
child and actor memory boundaries use `#[derive(Persistent, MemoryContract)]`
in `memory/vN.rs`. Actor roots additionally use `actor_memory!` to declare
installation behavior and the successor's exact predecessor/converter.
Compilation obtains N from the
final Rust module component. The catalog checks revision, compact schema and
recursive contract separately. Type declarations allocate no instances; the
generated initializer performs the actor attachment.

Advanced hosts can explicitly name additional attachments with `create_named`
and `open_named`. These labels share one namespace per kernel, independent of the
stored types. The empty label selects the default root. Labels are case-sensitive
UTF-8, at most 256 bytes, and have no 255-instance limit. Catalog resources consume
the same descriptor pool as other resources. Ordinary applications need no labels.

V1 derives a compact owner lookup key from a domain marker and framed label bytes.
The catalog stores and compares the complete label on create/open. A hash collision
fails explicitly; it cannot silently open another root. Duplicate creation returns
`AlreadyExists`, even if the requested Rust type differs. Opening an absent
attachment returns `NotFound`; it never runs an initializer. Opening with a wrong
memory revision, compact schema or recursive contract returns `SchemaMismatch`.

### 4.2 Nested resource identities

The kernel allocates an opaque public handle:

```text
ResourceId = (store_namespace: 128 bits,
              descriptor_slot: 64 bits,
              resource_serial: 64 bits)
```

Applications do not choose these fields. A root stores the handle returned by
`Map::new`, `Cell::new` or another constructor. Another map may store that
handle too. Reopening loads the saved root and its saved handles; it does not
recreate collections in constructor order.

Adding child memory or a nested collection does not shift existing identities.
Renaming a Rust type or moving its source module preserves its structural codec
when member names and contained codecs remain unchanged. Field and variant names
define their identities automatically; renaming one changes the schema. A memory
revision is separate: moving a contract from `v1` to `v2` advances that revision
without inherently changing its encoded shape. Changing an explicit root label
selects a different attachment and requires an application plan to move state.

The path through parent fields is not a child's durable identity. A child may be
repeated in several maps, aliased, or moved to another field while keeping the
same resource handle. Parent fields describe representation; saved handles
identify allocated objects. Build-time plan fingerprints are a separate contract:
a refactor that changes selected type/converter tokens or listed source content
can change a plan even when storage identities remain unchanged.

Every descriptor lookup validates the namespace-qualified identity. An immutable
read scope can reuse a checked block by its complete resource/block identity;
that cache entry already establishes its namespace and owner.
Slot reuse gets a fresh serial. Block identity is a local offset/incarnation,
used only with the qualified resource whose allocation it belongs to.
Committed retired identities are not reused. A trap restores identity counters
with the image; identities created only in that failed execution never publish
and must not escape its enclosing host boundary.

Native formatting obtains a 128-bit namespace from operating-system entropy and
persists it. The IC hybrid adapters validate one canister-local domain under exclusive
authority. Both arena anchors bind to the same kernel namespace. That configured
domain is part of the profile and stays unchanged across compatible upgrades. They are not globally
unique cross-canister addresses or authorization tokens.

Copying a native image copies its logical identity. Hybrid snapshots must capture
both backings from the same committed state: namespace checks cannot distinguish
two snapshots taken at different times in the same graph. Independent writable
forks or portable image import need a rekey protocol that V1 does not implement.

### 4.3 Upgrade sequence

The `#[cdk_rsx::root]` marker selects the actor's current memory module and initializer.
Its generated `canister_init` formats both backings, records the single actor
owner, constructs the current root directly and drains unattached allocations.
It does not replay historical constructors.

Generated `canister_post_upgrade` opens the retained image and requires the saved
actor designation. If the current contract is already installed, it validates
and opens that root. Otherwise it requires the exact compiled predecessor and
executes its converter. It does not discover or replay a historical upgrade chain.
Copying, publication, job cleanup and reclamation finish
inside this installation. An existing unfinished staged job is rejected rather
than silently adopted. Errors trap the whole installation; earlier successful
internal transactions also roll back. IC time slicing preserves this outer
boundary across rounds. Section 11.4 specifies the driver and its finite limits.

Ordinary updates and queries reuse the startup service graph, acquire fresh
Store access and check the active root generation. They do not reopen the typed
root, reconstruct services or run startup conversion on every method. A folder called `root`,
the Rust type name and fields such as a shop name are source/data conventions,
not attachment keys. Missing state never triggers replacement initialization.
Dropping a runtime binding releases access authority, not persisted state.
Allocation metadata and counters survive with the graph. Raw hosts may separately
use the lower-level APIs for multiple named attachments or staged migration;
the designated actor does not admit those independent roots.

Changing a root's representation or declared meaning requires an explicit
migration to a strictly greater memory revision. Automatic discovery does not
infer conversion or make a missing image recoverable. Stable payloads remain
dependent on retained metadata. The complete hybrid graph therefore requires the
checked keep-memory startup profile described below.

### 4.4 Persisted root signature and upgrade rejection

On fresh installation, Store saves the root's compact `SCHEMA`, 32-byte
SHA-256 `CONTRACT` and memory revision in its persistent root catalog. The
contract is computed during compilation from the declared types reachable
through the root: field/variant names, codec bounds, collection key/value
contracts and nested child contracts. `ModuleRef` also incorporates its child's
memory revision. This is a signature of the declared storage types, not a hash
of live values, object counts or the current arrangement of allocated objects.

The generated upgrade hook compares that saved signature against constants in
the new executable before opening the root with its expected type:

| Saved contract | Upgrade behavior |
| --- | --- |
| Exactly matches the current root's schema, contract and revision | Reopen the existing graph without conversion |
| Exactly matches the declared predecessor | Run the compiled predecessor-to-current conversion |
| Matches neither | Return `SchemaMismatch` and trap the installation |

For example, changing a persisted V1 field from `u64` to `BoundedString<64>`,
including inside a typed child or collection value, changes the root contract. Replacing
the binary without declaring a conversion is rejected. Editing the frozen V1
definition that a V2 converter consumes also changes its expected predecessor;
the saved V1 no longer matches. The supported path keeps the source contract
intact and defines the target types and conversion in V2.

A mismatch never falls back to an empty constructor. The generated hook traps
on failure, and IC installation rollback restores the prior executable and both
memory arenas, including changes from earlier internal conversion transactions.
The compatibility comparison uses fixed-size saved metadata and build-computed
constants; it does not scan every map or hash the live graph. Actual conversion
and reclamation remain proportional to the work they perform.

This serves the same safety purpose as Motoko EOP's upgrade compatibility check.
The acceptance rules differ: this Store uses exact contracts plus explicit
conversion, while Motoko checks a type compatibility relation that admits some
structural changes. Our check runs in the generated lifecycle code; the IC
provides retained memory, time slicing and installation rollback, without
interpreting the Rust schema. See the
[Motoko EOP research](../../research/motoko-actor-upgrades.md).

The signature protects declared representation compatibility. It cannot prove
that a converter preserves balances or other business invariants, detect a
change in a key's `Ord` behavior with unchanged codec declarations, or establish
that a handwritten codec describes its encoding truthfully. Meaning-only
changes require an explicit revision and conversion. An inline child's revision
alone does not enter its codec contract, so its containing memory boundaries
must advance as described in Sections 1 and 9. These limits are separate from
the guaranteed rejection of mismatched declared contracts.

## 5. Backing memory and IC execution

`Store<M>` uses a byte-addressed `Memory` interface with length, growth, reads,
writes and namespace authority. The hybrid superblock is at retained offset
zero, mapped to the controlled durable arena base. Physical stable offset zero
contains the secondary anchor binding that arena to the same namespace. An
external virtual-memory adapter could supply an exclusive range for the stable
arena while keeping the common metadata retained.

V1's stable adapter owns the entire stable64 address space. It uses no numbered
slot from `ic-stable-structures` or `ic-memory`. A future adapter could place
the stable arena inside one library virtual memory; hundreds or thousands of
collections would still be internal resources of the same hybrid kernel. The adapter would need
exclusive authority, paired namespace validation, correct bounds and zeroing,
and the Memory failed-write contract.

The familiar 255 IDs are a particular memory-manager convention, not an IC
limit on logical collections. Its default 8-MiB buckets are allocation policy,
not equal partitions of all stable memory. They impose no minimum map size here.
See [stable-memory slot research](../research/stable-memory-slots.md).

Several granularities must remain separate:

| Unit | Meaning |
| --- | --- |
| 64 KiB / 65,536 bytes | Public Wasm and stable-memory growth unit |
| 4 KiB on the inspected Linux path | OS page-map/protection granularity |
| Replica mapping/tracking region | Implementation-specific working-set and charging unit |
| Store buddy extent | Allocation and reuse geometry |
| Collection node/slab | Algorithm-specific data layout |

A requested byte range is not a promise that only those physical bytes are
mapped, nor evidence of a disk read. Replica tracking differs across the inspected
IC revisions. Stable reads may use a page-map copy fast path; destination heap
traffic matters too. The pinned source findings and their cost qualifications
are in [IC execution research](research/ic-execution.md). Native address-region
counts below are not measurements of those faults or charges.

## 6. Shared allocation and descriptor resolution

Each opaque resource slot directly encodes an immutable retained descriptor-page
location and its position among that page's 64 records. Resolution uses checked
arithmetic and validates that page's allocation; it does not traverse a directory
or depend on the number of other pages. This persisted location is not a native
Rust pointer or an application-assigned memory slot. The resource serial still
prevents a recycled descriptor from reviving an old handle.

There is no fixed 65,536-resource table: capacity is constrained by backing
memory, checked `u64` arithmetic and identity counters. Freed descriptor slots are
reused before pages are added. Descriptor pages and owner/kind index nodes remain
allocated at their high-water count; this is not a claim of practical capacity
for every representable slot.

Buddy arenas contain 1 MiB of allocation space with bounded metadata. Blocks
range from 256 bytes through 1 MiB; the current header is 96 bytes. The maximum
single payload is therefore 1 MiB minus that header. Large objects use chunks.
Physical backing memory grows but need not shrink; freed capacity is reusable.

Direct descriptor resolution avoids scanning unrelated resources. Validation checks
namespace, serial, owner, lifecycle, kind and schema. Allocation reads additionally
check incarnation, membership, extent and a live-allocation-start bit. Each arena
has one bit per 256-byte allocation granule, maintained at allocation/free
chokepoints; a 512-byte bitmap fits within its existing metadata. Buddy tree state
still governs allocation and coalescing, but ordinary block access need not walk
its ancestors. An obsolete interior header cannot authorize access after its
start bit has been cleared, even if its bytes survive inside a larger allocation.

Every resource has an allocation membership list. Separate exact-u64 Patricia
indexes resolve owner and resource-kind metadata with at most 64 branch decisions
plus a leaf. Owner metadata contains its retirement head; the module catalog is located through
that index rather than by scanning resource slots. `Store::open` checks fixed
anchors only. Descriptor pages, roots and retirement records are validated along
the paths actually used, with no startup sweep over live or retired resources.
Retention metadata allows cleanup without decoding application values. All index
publication, queue heads, allocator links and counters participate in rollback.

### 6.1 Automatic placement groups

A plugin may create Index, Payload or General groups under its resource:

```rust,ignore
let index = tx.new_group(resource, AllocationRole::Index)?;
let payload = tx.new_group(resource, AllocationRole::Payload)?;
let keys = tx.alloc_in(resource, index, key_bytes)?;
let values = tx.alloc_in(resource, payload, value_bytes)?;
```

The role expresses intent; each group has separate free fragments regardless of
role. Ordinary `alloc` remains available for dense shared placement. A group is
not a fixed physical partition, a map ID or an external virtual-memory slot.

The runtime group token includes its full ResourceId and local block incarnation.
Persisted local group words can be reconstructed only in their owning resource's
context. Passing a foreign runtime group with a local resource is rejected.
Public writes and root assignment reject allocator-control blocks.

A control occupies one 256-byte block. Initial refills are 1 KiB, increasing
through 4, 16 and 64 KiB as reserved capacity grows. A larger individual request
can obtain a larger extent. Group-local buddies coalesce only with the same
group. Normal deallocation returns some fully free fragments; explicit bounded
`trim_group` returns more without moving live blocks. Resource reclamation
returns all reservations before freeing its controls.

`allocation_capacity` includes the allocator header when selecting usable
capacity, avoiding a collection's accidental double rounding. Reserved bytes
include live grouped blocks and unused fragments; they overlap allocated bytes
and must not be added to them.

Groups express locality opportunities, not guaranteed physical isolation.
Small groups can share pages, growing groups can have multiple extents, and
allocation order need not equal sorted-key order.

## 7. Map layout and payload-independent search

V1's ordered Map has a descriptor-only empty form, bounded compact storage, and
an independent B+ tree with up to 32 leaf entries or separator keys per node
(a branch can therefore have 33 children) under its geometry.
Compact maps normally hold up to eight entries before promotion; key-size
constraints are part of the checked layout.

Internal nodes hold separator keys and child block references. Leaf index
blocks hold ordered keys and payload locations/lengths. Encoded values and
reference ledgers occupy separate bounded packed slabs. Keys are decoded and
compared with the key type's lawful, stable `Ord`; raw little-endian bytes are
not assumed to have numeric sort order. Custom ordering must remain pure and
consistent across compatible upgrades.

This layout gives a precise requested-byte contract:

- Misses, membership checks, key ranges and key-only cursors request no value slab.
- A successful get requests only the selected encoded value's range.
- Range upper bounds are checked before fetching an excluded value.
- Retention ledgers are available for mutation and cleanup without becoming part
  of the selected value's read path.

Small values are packed rather than receiving a minimum allocator block each.
Insertions, replacements, splits, borrows and merges can repack bounded affected
slabs. This is a read-path optimization, not a claim of single-field writes for
every mutation. Large immutable payloads can instead be Blob handles.

Never-promoted compact maps use shared-pool index and payload allocations
without group controls or reservations. Promotion copies their bounded contents
into automatic index/payload groups and releases the original blocks in one
command. Payload groups are unnecessary until actual payload or reference bytes
exist. Previously promoted maps can retain groups after becoming empty and reuse
them when refilled; physical cleanup remains explicit.

This policy arose from measurement: eagerly grouping every tiny map inflated
1,000 eight-entry maps to about 3.05 MiB. Delaying groups restored approximately
1.03 MiB while retaining key/value separation.

Map cursors are owned continuation state, checked against resource identity and
mutation revision. They can be resumed through a fresh read view, including after
reopen if their checked state remains valid. A live Rust borrow is not persisted.
Per-read metadata caches do not authorize stale or foreign cursors.

## 8. Pluggable data structures

The kernel supplies checked blocks, subrange reads/writes, allocation groups,
typed resource descriptors, retention and retirement. A collection supplies
node layout, algorithm, bounds, schemas, reference visitation and its public
mutation boundary. It need not store its nodes in Map.

V1 includes:

| Structure | Implemented representation |
| --- | --- |
| Map / Set | Compact and B+ forms, separate index/payload, ranges and key cursors |
| Cell | Independently mutable compiled object or bounded variable record |
| Deque / Queue | Chunked endpoints, lazy radix chunk index, bounded prefix pruning |
| HistoryRing | Indexed retained window, durable absolute sequences and seekable scans |
| AppendLog | Absolute append positions, indexed paging and bounded prefix pruning |
| NodeStore / NodeId | Typed recursive logical nodes with explicit owning-store lifetime |
| Blob / BlobBuilder | Immutable chunks, incremental construction and radix-indexed reads |
| RTree | Independent spatial nodes, quadratic splits and bounded intersection cursors |

The R-tree already demonstrates a structurally different plugin. A future
specialized R-tree could group bounding-box nodes separately from object
records; it can use the same placement API without adopting Map's slab format.
Deque and history use a lazy radix-32 chunk directory for indexed lookup and
seek once before linked scans. AppendLog reuses that engine with absolute
positions and bounded explicit prefix pruning. Log and Ring publish their next
absolute position in the shared mutation metadata update. Ring eviction and append
carry one current metadata/header state through the operation, and prefix pruning
publishes its final state once. Reference-free discarded values need not be
decoded; reference-bearing values still release their counted edges. Format 7
uses eight-byte internal links, a 64-byte sequence header, 256-byte radix nodes
and 16 bytes of chunk links. Fixed object values of at most 64 bytes occupy exact
slots without a per-value length word; other inline or external values retain
bounded framing. The full indexed engine, cursors, prefix pruning and reference
ledger remain in use. Public resource and external allocation identities keep
their generation checks. Allocation,
freeing and graph work can advance revisions separately. R-tree deletion condenses the
affected path, reinserting entries at their original level without flattening
healthy subtrees; all node loads consume the deletion budget. NodeStore provides
a finite schema for typed recursive logical links without introducing cyclic
resource ownership. The R-tree spatial policy uses area enlargement and area first,
then exact half-perimeter ties for degenerate bounds. Quadratic seed selection
and distribution likewise distinguish distant collinear entries without changing
rectangle semantics, duplicate handling or cursor budgets. These spatial
heuristics belong to the collection, not the allocator.

Collections trap on persistent mutation failure; the IC restores the execution.
Detached edit callbacks and preflight checks may return ordinary errors before
performing persistent writes.
Custom codecs and reference visitors must be bounded and truthful. A plugin
cannot bypass these contracts merely because its algorithm is specialized.

## 9. Codecs, aliasing and lifetimes

Plain `#[derive(Persistent)]` generates little-endian record/variant codecs,
structural schema fingerprints, size bounds and durable-reference visitors.
No ordinary record declares a family or revision. `Record` exposes structural
reflection; `MemoryContract: Record` adds a positive `VERSION` for a complete
memory boundary. `#[derive(MemoryContract)]` generates that declaration for both
children and actor roots, inferring the revision from the enclosing `vN` module
during constant evaluation. It forces the revision, recursive `CONTRACT` and
codec `VALIDATE` to evaluate during compilation, even if the boundary is unused.
Derived boundaries are concrete; their fields may contain generic persistent
records. Low-level generated/test contracts may implement the trait directly.
`actor_memory!` separately supplies the actor's installation behavior. Field and variant identities are
derived from their normalized Rust names during macro expansion using a frozen
32-bit polynomial hash. All IDs within one schema are checked for collisions;
ambiguous schemas fail compilation with both names identified. There are no
manual numeric tags, runtime name hashing, string lookup or runtime sorting.

The canonical value codec encodes record fields in generated-ID order with fixed
integer IDs and bounded lengths. Maps and variable object records use that codec. Enums use dense zero-based wire ordinals in that same
canonical logical-ID order, preserving efficient integer dispatch. Logical
variant IDs remain available through schema introspection. Whole normalized names
also contribute to the compile-time schema fingerprint, so substituting a name
with the same 32-bit ID does not by itself preserve the schema. The existing
64-bit `SCHEMA` remains the compact value/resource check. Root binding additionally
compares `Codec::OBJECT_CONTRACT`, a domain-separated SHA-256 digest computed at
build time from the actual stored object representation and recursively included
child contracts. The canonical value identity remains `Codec::CONTRACT`. A
collection handle includes the contract of the representation it actually stores:
Map uses its key/value wire contracts; Cell and sequences use object contracts. `ModuleRef` incorporates the child revision. This is a strong digest,
not mathematical collision freedom, a heap-content hash or proof of handwritten
codec correctness. Custom composite codecs must propagate their child contracts;
opaque codecs and fixed library layouts retain their trusted schema declarations.
Per-object framing and migration alias checks still use compact `SCHEMA`.

An ordinary record's structural fingerprint describes the encoding domain,
member IDs, normalized member names and nested codec schemas. Its Rust type
name, source path and enclosing memory revision are excluded. `ModuleRef<R>`
is a distinct version-checked wrapper: its nested codec includes `R::VERSION`
as well as `R::SCHEMA`. Two separately declared Rust types with identical shapes
therefore share a codec; Rust's nominal type checking still distinguishes their
values. There is no hidden per-type family registry. Declaration order can change
without changing the representation; renaming a field or variant is a schema change. The naming scheme adds no runtime hashing
cost and changes neither record framing size nor enum-header size. It cannot
establish speed for every workload: bounded encoding, copying and storage access
still contribute. See [automatic field identity research](../research/automatic-field-identities.md).
Native struct layout, pointers, closures, Vec allocation headers and TypeId do
not establish the persistent representation.

Format 7 adds an explicit object ABI alongside the canonical value codec.
`OBJECT_SIZE`, `OBJECT_ALIGN` and `OBJECT_CONTRACT` describe its compiled layout.
Derived fixed records use canonical field order and constant offsets; enums use
an explicit tag and aligned payload. All leaves have explicit little-endian
encodings, and alignment is at most eight bytes. Layout version, size, alignment,
offsets, tags and recursive member identities participate in the object contract.
Build checks force nested layout bounds and alignment validation.

Bounded text and bytes with a capacity at most 256 bytes have an inline length
and reserved payload. Larger bounded values and custom variable codecs retain
their variable representation. A derived record currently has a fixed object
layout only when all its members do; otherwise it uses the complete canonical
record. This avoids reserving a large maximum for arbitrary variable data, but a
fixed prefix with separately mutable dynamic fields remains future work. Existing
handles to Cell, Blob or collections let applications separate independently
sized data without changing their ownership model.

Structural equality does not establish semantic equality. Changing an integer's
units can preserve its bytes while requiring conversion. The complete memory
revision captures that change and must advance explicitly. An index key's ordering
is also a semantic contract outside the codec fingerprint: reordering fields of a
key with derived `Ord` may preserve its codec while changing comparison behavior.
Such a change requires an index rebuild through a versioned conversion. See
[structural schemas and memory revisions](../research/structural-schemas.md).

V1 supports exact-schema reopening. Unknown fields/variants or changed dependent
representations are not silently accepted as a compatible version. Future
additive-reader policies would need explicit rules. Storage codecs, ordinary
Candid transport and Rechain canonical block bytes remain separate contracts.

Copying a durable handle preserves alias identity but neither writes state nor
retires it. Persisting typed handles creates counted edges; removing or replacing
them releases the corresponding counts in the same command. Cross-owner and
cross-kernel edges are rejected. Independent resources may share a retained
child under their common owner.

The resource retention graph is acyclic. The generated `Codec::REFERENCE_DEPTH`
computes a finite reference depth for statically typed contracts: plain values
have depth zero, records take their members' maximum, and a resource handle adds
its containing resource level. Typed resource constructors persist this immutable
depth. A ranked source may retain only a ranked target of strictly lower depth.
The runtime publication check compares the two actual descriptor values; no
ancestor or descendant traversal is needed for this common typed graph. This
checks that a stored/forged handle matches the compiled proof rather than
rediscovering the schema.

Opaque `ResourceId` fields and custom codecs without a finite depth use an exact
fallback. Persistent compressed tries count outgoing references, and each distinct
edge also links into its target's incoming list. Publishing `parent -> child`
walks the parent's reverse ancestry looking for the child. It does not scan the
child's descendants. Detached sources, leaf targets and unranked-to-ranked attachments have direct
safe paths; a ranked subtree cannot point back to an unranked source. Arbitrary
shared unranked ancestry is limited to 1,024 distinct ancestors and 4,096 reverse
edges per publication. Exhaustion rolls back. A ranked source cannot bypass its
proof by falling back to an unranked target. This is not a promise of unlimited
arbitrary cyclic or unranked graph mutation.

Creating a module establishes its protected owner-root anchor before running
the initializer. Subsequent resources under that owner participate in automatic
graph lifetime accounting. Persisting a handle pins its target. Removing its
last persisted reference, or leaving a new resource unattached at commit, makes
it eligible for retirement. Moving a handle between containers in one command
preserves it; a Rust copy of a handle alone is not a durable pin. Shared children
survive until the last pin disappears. Commit examines only touched candidates.
`Module::update` performs up to eight reclamation work units before the user
operation; installation drains its root's retirement queue before returning.
Physical cleanup follows counted edges in bounded steps, without decoding
application values or tracing the Rust heap. Idle canisters may retain queued
physical garbage until another update or optional reclaim operation; it is not
an additional application root. Raw unrooted owners retain explicit lifetime
APIs. Actor mode rejects other owners and independent named roots.

## 10. Synchronous commands, failures and caches

### 10.1 Build-time contracts and runtime state

The compiler should establish everything determined by the program: field and
variant identities, collision freedom within a schema, canonical encoding order,
codec bounds, finite reference-depth proofs, recursive contract digests, memory
revisions, converter signatures, Candid initializer argument bounds and typed
collection geometry. Explicit resumable plans also compile their code identities.
Ordinary operations should not reconstruct these facts from names,
reflection or schema descriptions. Generated code carries constants and typed
access paths into the executable.

A release may target exactly V1 → V2. The build knows both complete contracts,
all child types and the selected converter. Reading the saved root version and
migration phase confirms the expected predecessor or, for explicit resumable
APIs, the expected job. It does not discover an unknown schema. Catalog binding
checks revision, `SCHEMA` and `CONTRACT`; a job also checks its source/target
contracts against the catalog phase, active resource and generation. Collections
retain their compact kind/schema checks at access boundaries. No runtime schema computation or
module loading is involved, and these fixed header checks are distinct from the
static validation already performed by the build.

Other checks concern changing instances: a saved handle may have been retired,
an operation may exceed its work budget, or an allocation may belong to another
owner. The kernel checks those facts at access or publication. They do not
justify scanning the complete image before each method.

Opening the kernel and locating its root must use persisted direct indexes.
Opening is not a recovery sweep or a comprehensive integrity audit. Reclamation
and migration likewise resume from saved progress and consume explicit budgets.
The distinction is between static contracts, which belong in the build, and
state-dependent invariants, which require bounded checks against the state being
used. Removing the latter would allow stale handles or failed publication to
corrupt the graph; repeating global scans does not make them more effective.

### 10.2 Commands and access caches

`Store::write` supplies owner-scoped access, shared caches and deferred ownership
finalization. It has no undo journal, savepoints or local rollback protocol.
Persistent mutation failures trap; the IC restores the whole execution across
retained and stable memory, including earlier successful scopes. Installation
uses the same enclosing IC rollback boundary. Native recovery tests supply a host
snapshot boundary. Ordinary domain rejection does not itself undo successful
writes: validate business conditions before mutation. A pure `edit` callback can
reject before its detached value is written back.

`binding::Actor` holds the installed root binding and startup service graph.
An update opens one `Write` frame; all views of its services share that frame,
its coherent metadata caches and its pending disposal set. Reads during an update
use the same writer's current facts. A query lends an immutable `Read` instead.
Each collection operation takes a short borrow and releases it before returning.
`edit` holds its exclusive borrow until writeback; reentrant bound operations
inside it are rejected, preventing stale snapshot overwrite. Constructor callbacks
may use their supplied trusted raw writer but must not reenter a bound service.

Read and write views cache bounded descriptor and allocation metadata. Store also
lazily caches descriptor-page, owner-metadata and validated arena locations.
Caches keep their first entry inline, with bounded tree-backed spill storage;
a small operation need not allocate heap bookkeeping just to validate one resource.
These derived caches
are transient and are never authoritative persistence. Writes refresh or
invalidate affected entries; reopening starts empty. Resource revisions invalidate
cursors and root generations invalidate obsolete actor bindings.

Allocating or splitting free space preserves checked facts about disjoint live
blocks. Release/coalescing invalidates the write scope's block-access cache before
reuse, and promotion to allocator-control metadata invalidates the affected
entry. Write cache hits still check current descriptor liveness, ownership and
serial; they cannot authorize a retired resource. Immutable read scopes can reuse
a complete checked block identity before repeating descriptor work. Allocator
list links are not served from this access-fact cache. Private projections read
only the needed descriptor fields while keeping the same identity and liveness
checks. An operation with a freshly checked descriptor does not check it again
without an intervening mutation. `write_blocks` validates one resource and all
specified block ranges, writes their payload windows, and explicitly publishes
optional collection metadata with one new revision for that batch. Metadata
publication writes the affected descriptor words, preserving allocation and
reference links; cache updates change the corresponding fields in place.
`write_block` and `set_meta` use this same publication path. Complex operations
such as Map splits can use several batches and independently change allocation
or graph metadata; there is not yet one publication for every whole operation.
This batching is not a transaction layer: failures trap and the IC supplies
rollback. No destructor commits pending writes, and no cache borrow reaches
collection decoding or application callbacks.

Collection infrastructure can decode a checked block slice into an owned value
through `read_block_with`, `read_entire_block_with` or `read_bounded_block_with`.
Retained backends lend bytes for the callback; stable backends reuse scratch
capacity within the execution scope. The bounded variant rejects an invalid
allocation size before lending or copying. Scratch loans allow nested reads
without holding a cache borrow across the decoder. No borrowed bytes escape and
no decoded snapshot is cached across mutations. Cell, Map index/payload nodes,
sequence payloads and spatial nodes share these primitives.

Fixed objects have a second scope-local admission cache. The first access checks
the complete resource identity, kind, representation schema, logical length and
current root allocation. Subsequent fields reuse those facts, not payload bytes
or native pointers. Root/length changes, retirement, free/reuse and control
promotion invalidate affected facts. Each access resolves the current backing
range, so memory growth cannot leave a cached Rust pointer. Scalar writes keep
the valid object location while publishing the resource revision before return.

Trusted collection implementations can use private-range operations after
admitting their owning resource. Their unsafe interface requires proof of live
allocation ownership and extent; backing address and range checks still protect
Rust memory safety. Private offsets cannot be accepted from business arguments or
used after free/reuse. Short immutable loans and exclusive mutation operations
prevent invalidating a view during use. These operations are available beneath
future collection layouts, not special cases in application bindings.

A reference-free Cell replacement uses the codec's static zero-depth proof to
omit decoding its old value; edits and reference-bearing replacements still
inspect the needed old state. `codec::with_encoded` uses bounded stack storage
for codecs declaring a supported small fixed representation, with an owned
buffer for other codecs. `codec::EncodedBytes` keeps owned encodings of up to
32 bytes inline in collection workspaces, with a vector for larger encodings.
Map mutation keys use it to avoid a heap allocation for each short decoded key.
It changes transient entry size, not stored bytes or key ordering; measurements
must account for both allocation savings and larger workspace entries.
`alloc_initialized` writes a supplied prefix during
allocation and zeros the remaining requested payload without first clearing and
then rewriting that prefix. These are common collection primitives, available
to future structures without changing ownership or rollback rules.

Cache and codec optimizations are shared infrastructure; geometry and traversal
policy belong to the collection that defines them. Spatial grouping can improve
hits while making some gaps more expensive to reject. Qualification therefore
keeps hit/miss distributions, single versus batched access, and retained versus
stable placement separate. Successful benchmarks do not establish uniform gains
for every workload or future collection.

Generated view lifetimes cannot escape their access closure, including inside a
returned future. Query views lack `MutAccess`; ordinary writes fail compilation.
The SDK additionally rejects mutable scope acquisition during query execution,
including synchronous guards and cancellation destructors. This classification
does not change executor scheduling or task lifetimes. Owned snapshots and opaque
identities may leave a scope; later access checks their current validity. End the
scope before `await`, then obtain a fresh scope on resumption.

## 11. One actor root and composed module upgrades

### 11.1 Application composition

Persistent ownership and transient service composition are separate graphs. The
root attaches exact-version opaque child handles, ordinary fields and collections:

```text
actor memory root
  inventory: inventory::memory::v1::MemoryHandle  // retained
  settings:  settings::memory::v1::MemoryHandle   // stable
  branches:  branches::memory::v1::MemoryHandle   // stable
    inventories: Map<BranchId, inventory::memory::v1::MemoryHandle>
```

A child owns its complete memory contract and a public handle wrapper whose inner
`ModuleRef<Memory>` is private to that module. `#[persistent(transparent)]` forwards
the handle's encoding and recursive contract without extra framing. Parents may
store, share, move or omit it; they use public service methods to operate on the
child. Raw Store/codec/constructor interfaces remain trusted infrastructure: this
encapsulation is not a sandbox against deliberately bypassing those interfaces.
The wrapper is an opacity boundary, not a nullable shell: it adds no allocation
or stored bytes. Removal of persistent attachments determines retirement; the
wrapper needs no separate wipe or destructor protocol.

After installation or conversion, the root's `bind` function constructs transient
services from saved handles and injects dependencies. `Rc` shares the same service
instance with another service. `#[derive(Bindings)]` lends lightweight typed views
of those existing objects. An Inventory receives its own identity, not its parent
or a path from the root. It can therefore be attached in a root field, a nested
module or a map value without changing its public operations. Dynamic children
bind on demand; startup need not traverse their population.

A private service field `memory: Memory<Mem::State>` puts the record type in its
ordinary Rust type position. The wrapper comes from `cdk_rsx_store::binding`;
it is distinct from the low-level backend trait named `Memory`. `Bindings`
generates `bind(memory: Mem::MemoryHandle, dependencies...)` using the companion
handle convention in each memory module. The generated owner-local constructor
unwraps the handle and stores its typed identity. Rust verifies that the declared
state matches the companion handle's record type. Public constructor signatures
do not expose private state types or associated-type projections.

`MemoryContract` generates a typed memory view for its record. The service's
scoped view has that generated type as its private `memory` field. An operation
can write `self.memory.listings()?.get(&id)` or `self.memory.name()?`.
Field visibility remains the owner's Rust visibility. The extensible
`MemoryField` trait maps collection handles to scoped collection capabilities
and ordinary values to owned values; custom structures can implement it without
a compiler whitelist. Full-record `get` and `edit`, construction and service
access remain available through the underlying `Bound` capability.

A fixed-object field accessor checks the saved module revision, admits the current
object identity and requests only the generated field window. Retained memory
lends that range; stable memory copies that range into scope scratch. A generated
`set_name(value)` method writes only a fixed reference-free field and publishes a
new revision. Setters for reference-bearing fields use whole-record accounting,
preserving exact attachment multiplicity. Variable-layout records use canonical
framing and whole-record access. All paths observe replacement on the next access;
no decoded record snapshot is cached. View construction copies identity and access capability
without decoding a record or acquiring a storage borrow. Dependencies still
borrow the existing startup graph. `Memory<T>` has no persistent codec or raw
handle getter; parent attachments remain opaque `MemoryHandle` values. Build-time
checks reject public memory fields, incompatible binding modes, multiple memory
fields and unsupported state-path syntax. The derive recognizes the written
`Memory<Mem::State>` declaration, including qualified wrapper paths and memory
module aliases; it does not resolve arbitrary aliases hiding that declaration.

`root::read(|app| ...)` lends read views; `root::with(|app| ...)` lends write views
sharing one execution frame. Service methods have no Store argument or parent
forwarding closure. A Checkout view can call its injected Inventory view directly.
Each operation releases its short access borrow before another service operates.
Map views expose bounded key/value ranges, key-only ranges and forward scoped
cursors. A cursor retains traversal state plus the same access capability, not a
long-lived Store borrow. Each step returns an owned key or pair and releases its
borrow; same-map mutation invalidates its revision. It cannot escape the scope
or cross suspension. Resuming from an owned last key in a later scope is a new
seek against current state, not a persistent snapshot. The existing Map layout
and traversal algorithm are unchanged by this application-facing interface.

New children may be used before attachment and detached children may move between
parent attachments within that shared scope. Finalization retires candidates still
unattached when the scope ends; transient handles or service `Rc`s never pin them.
Descendant reclamation is bounded and can finish in later updates. Separate
`root::with` closures are separate finalization boundaries even within one message.

`ModuleRef::new_in` chooses the child's physical arena; bound construction restores
its saved placement. Both arenas share one owner graph. There is no per-child
catalog registration, globally named instance or numeric slot. Inline records
remain possible where an independent identity and private module boundary are
unnecessary. Structural contracts describe types; handles identify instances.

Every frozen parent version pins exact child versions. Service implementations may
use `memory::current`; a frozen parent schema must never use a child's changing
`current` alias. Updating a child contract is explicit in the next parent
contract. Child modules own their complete types and conversions, while parents
own composition. This permits frozen child-contract imports without importing
live implementation code or another reducer's business state. A child boundary
declares its own memory revision. Inline record codecs do not incorporate that
revision; `ModuleRef<Child>` deliberately does, so it can reject opening a child
under the wrong semantic revision even when record bytes have the same shape.
Parents pin the child successor, advance the affected root revision and invoke
the converter explicitly. Neither representation performs an implicit upgrade.

An actor V2 upgrade imports actor V1 and calls child V2 functions where a child
representation changes. Fixed bounded child records may compose further child
functions through one `UpgradeContext`. Unchanged fields and handles are retained;
changed maps are declared with `cx.rebuild_map(old, value_mapper)`. A separately
placed child is converted with `cx.upgrade_module(old_handle, child_converter)`,
which preserves its placement and manages replacement/retirement of the child
record. Rebuilt maps preserve their source placement too. The library
owns traversal, progress and activation. Children do not start nested kernel
transactions or activate roots independently. Code ownership stays modular while
publication has one outer boundary.

The actor driver uses the bounded engine internally and finishes it before
installation returns. The following lower-level modes describe that engine and
the explicitly staged policies available to raw hosts.

The root job stages the complete target graph in bounded steps,
keeps the source graph unchanged, validates the target and switches the root once.
The existing root freeze gates ordinary writes during this conversion. Old-root
reads can continue where the host keeps compatible readers available. The model
does not promise that sibling modules remain writable during a root migration.
Conversions fitting one kernel transaction can use `UpgradePlan::apply` to
convert and publish atomically. `begin` and bounded `step` calls provide
library-managed progress beyond that scope's work allowance.
These are kernel execution choices, not an IC requirement to return between
steps: one installation can span platform execution slices while remaining
atomic, as discussed in Section 11.4. `rebuild_map_with` passes the same typed context to
each value converter. It can discover changed child modules, Cells and nested
maps dynamically; persistent frames resume their work depth first before the
containing entry is published. Completed entries are not replayed.

Typed composition has a deliberate cost: changing a child schema changes
`Cell<Child>` and `Map<Key, Child>` codec fingerprints and can propagate to the
root contract. A map with changed value representation must be rebuilt by
bounded traversal and conversion. This does not imply copying every descendant:
unchanged maps, cells and blobs inside each converted record can retain their
handles. The implemented `ModuleRef` is typed and revision-checked; it is not
version-neutral indirection that hides changes from its parent.

New descendants use `cx.create` or `cx.create_in`; their constructors may write
only resources created by that invocation. The engine saves the returned value
and identities, checks that every birth is reachable, and tracks them for abort.
`convert_cell` handles bounded value changes. Replaced resources and the obsolete
root receive explicit deferred disposal at cleanup. Adopted/shared descendants
remain live while referenced; omitted descendants are reclaimed incrementally.
The advanced `discard` operation covers detached source resources managed
explicitly by raw hosts. Ordinary rooted resources already acquire automatic
disposal intent; application converters do not enumerate every omitted child.
The engine's birth pins and cleanup ledger protect incomplete targets and
preserve adopted aliases. This is counted ownership, not recursive tracing GC.
The graph spans both physical arenas of one kernel. Stored handles retain the
same namespace and identity regardless of the referenced resource's arena.
Independent stores still cannot exchange those handles.

The shop root contains opaque attachments: retained Inventory, stable Settings
(which owns the shop name), and stable Branches. Branches owns the directory of
Inventory handles and delegates their upgrades to Inventory. Root code only
composes attachments, version conversions and transient dependencies; domain
operations and lifecycle test probes stay in the owning module. Workflow has a stable child module;
quickstart and world use retained storage by default. Root V2 delegates inventory/stock conversion to
child-owned functions, preserves settings V1, adds a stable pricing module and
publishes once. Workflow and world also wrap their child memory in explicit V1
root contracts. Separate dynamic fixtures exercise map-contained children, nested
maps, cross-arena allocation and shared aliases; this remains typed conversion
code rather than an automatic inference of arbitrary representation changes.

### 11.2 Current root catalog and source layout

The catalog stores the exact attachment label, compact schema, 32-byte recursive
contract, memory revision, active root, generation, migration job and freeze state. Hot module
operations read a fixed 104-byte header rather than rescanning labels. Bindings capture the
catalog's qualified identity and generation.

The generated actor initializer installs a root once using `Module::create`.
`Module::open` validates it. Raw stores may use `create_named` and `open_named`
for additional attachments; designated actors reject them. A private
startup service graph retains direct memory identities and exposes domain
operations and read-only selectors through generated views. Rechain integration invokes writes only from its authorized
commit boundary; this memory API is not a replacement dispatcher.

Source organization gives the root the same module structure as its children:

```text
shop/
  root/
    mod.rs              root attribute and transient dependency composition
    memory/
      mod.rs            pub use v2 as current
      v1.rs             inventory V1 + branches V1 + settings V1
      v2.rs             inventory/branches V2 + settings V1 + pricing V1
  inventory/
    mod.rs              child operations and selectors
    memory/
      mod.rs
      v1.rs             complete child V1 contract and constructor
      v2.rs             child V2 contract and value conversion
  branches/
    mod.rs              child directory operations; no sample-data insertion
    tests.rs            construction, movement and detachment probes
    memory/
      mod.rs
      v1.rs             private Map of Inventory V1 handles
      v2.rs             child-owned conversion of the directory and inventories
  settings/
    mod.rs
    memory/
      mod.rs
      v1.rs             unchanged child contract
  pricing/
    mod.rs
    memory/
      mod.rs
      v1.rs             new stable child and policy Cell
```

Ordinary code imports the relevant `memory::current as Mem`. Frozen root files
pin exact child versions. Root V2 imports root V1 and declares
`actor_memory!(Memory, from v1::Memory => upgrade)`, delegating changed inventory
values to inventory V2. The library supplies cursor encoding, bounded traversal, phase dispatch, activation and
cleanup. A later current-alias change cannot retarget a frozen conversion. The
generated hook owns installation-time execution; the application establishes
business eligibility and any required callback drain. Frozen predecessor types may be reused when a child representation is unchanged.

The service graph is a statically compiled Rust object graph, not a persistent
registry or hot plugin system. Rebinding runs after the selected contract has
been installed or converted. Fresh installation constructs the current version
directly; it does not replay historical constructors. Older contracts remain only
while an intentional conversion or frozen dependency needs them.

### 11.3 Internal traversal engine and explicit resumable APIs

The normal actor API in Section 11.4 hides these execution details. It uses one
internal plan that cannot escape a successful installation. The source-manifest
requirements below apply when a raw host explicitly persists a job across calls
or executable replacements.

`UpgradePlan<S, T>` binds a typed conversion function to frozen source/target
memory contracts for one attachment. The target revision must strictly exceed
the source revision; their structural schemas may be equal for a semantic-only
conversion. The saved source/target revisions, compact schemas, recursive
contracts and plan identity are
checked on reopen and execution. Root composition constructs `T` from `&S` through
`UpgradeContext`; child converters can declare map replacements and explicit
discards. `rebuild_map` returns the target handle immediately and records a pure,
key-preserving value mapper. There is no stored Rust closure or suspended stack.

Resumable initialization creates target handles and saves the root's declaration
chain. One engine resource owns declaration blocks and per-map frames. Each frame
stores its last completed key and, while a child task is active, the current key,
encoded target value, declaration chain and child-task cursor. A copying turn
reconstructs callbacks by replaying the bounded root converter and active
ancestor entries only. Completed entries' declaration blocks are freed; there is
no replay or rescan of all previously converted entries.

A persistent alias map associates source resource identity with replacement
identity and source/target contracts. Shared maps, ModuleRefs and Cells convert
once, including when reached through different entries after reopening. The first
conversion defines the shared replacement; later compatible aliases reuse it.
Requesting a different target kind/schema fails. Authors must not assign different
semantic conversions to one shared source merely because its aliases have
separate paths.

The earlier global 128-declaration table is gone. Root and individual entry
converters remain bounded application code; their temporary declaration chains,
constructor work and recursion must fit the selected runtime and per-item limits.
Dynamic cardinality is handled by saved frames and the persistent alias map,
not by collecting every child task in one transient vector. Map key bounds at
most 512 encoded bytes are checked during compilation. Work budgets charge each
map entry's maximum key/source/target encoding bounds before payload work; they
are cooperative units, not instruction metering of arbitrary constructor code.

Each newly created/rebuilt target must be reachable from its returned record,
following the newly declared birth graph. Unused targets and superseded sources
retained in that declared subgraph are rejected. This check does not scan arbitrary
adopted collections. `create` constructors run once and their saved return bytes
are reused on replay; they cannot mutate existing source resources. Child/root
record bytes and active entry bytes are checked against saved values on replay.
These checks concern mutable migration state, not runtime discovery of schemas
or converter code, which were compiled into the canister.

`upgrade_plan!` generates the 32-byte plan identity at build time. It hashes an
explicit ordered source-file manifest, an optional revision and normalized
source-type/target-type/converter-expression tokens. File dependencies are
tracked for rebuild; source bytes and a runtime hashing routine are not emitted
into the canister for this operation. The author includes relevant helpers,
contracts and configuration or changes the explicit revision. The macro does
not infer all transitive behavior or prove purity. A saved job resumes with the
original reviewed behavior and identity; record-schema checks are separate.

Execution has two forms. `apply` invokes composition once, converts all declared
maps and activates the target within one write scope. Budget exhaustion or
mutation failure traps; IC execution rollback (or a native test-host snapshot)
restores the source and leaves no job. Success
returns an active target and a cleanup handle; source retirement can continue in
bounded later turns. It is atomic conversion/cutover, not a guarantee that every
byte is reclaimed in that transaction.

`begin`/`open`/`step` operate a persistent job for larger state. The low-level
phases remain:

```text
Copying -> Validating -> Ready -> Cleanup -> Complete
    |          |          |
    +----------+----------+-> Aborting -> Complete
```

The library charges key/old-value/new-value encoding bounds before reading each
payload, writes typed results and verifies map completion/cardinality. These
checks require no second full-map semantic comparison pass. The helper advances
the low-level validation phase automatically. Dedicated domain validation,
changed keys or custom collection conversion can use `Migration` directly. That
advanced API remains the engine beneath typed plans, not a compatibility layer.

The host establishes business eligibility and physical callback drain before
starting. Ordinary writes through the source root, including unchanged siblings,
remain frozen until cutover; separate catalog roots in raw multi-root stores
retain independent gates. Ordinary actor installations expose neither phase
between replicated calls.
Work budgets are cooperative accounting, not instruction metering. Composition
and callbacks must be bounded and deterministic; compile-time identities and
replay checks cannot prove arbitrary code correct or free of external effects.

Unchanged resources keep their handles. The engine tracks births for abort and
requests deferred disposal of the obsolete root/replaced resources after cutover.
Shared/adopted descendants retain their identities and remain usable while their
pins exist; cleanup does not wait for those aliases to disappear. A later final
unpin honors the saved disposal intent. Constructors expose a restricted birth
capability, not arbitrary source writes; `cx.read()` is read-only. Low-level
same-owner maintenance remains trusted and can bypass module gates if misused.
No arbitrary-graph rewrite, general reparenting or tracing GC is implied.

A kernel/allocator format change is separate from a module migration: the
bootstrap must recognize the source before writing. Opening old bytes with a
new schema and treating a failure as a fresh install is never an upgrade plan.

### 11.4 The root memory module is the actor body

The actor declares its selected root once with `#[cdk_rsx::root]`.
The macro generates initialization, a pre-upgrade drain guard, post-upgrade and allocator integration.
Root V1 declares `actor_memory!(Memory)`; a successor declares
`actor_memory!(Memory, from v1::Memory => upgrade)`. Fresh installation constructs
the selected current root directly. An upgrade checks the saved predecessor
contract and runs the typed conversion to completion inside the generated
`canister_post_upgrade`. Shop has no public migration-maintenance phase.

```rust,ignore
// root/mod.rs
#[cdk_rsx::root]
pub mod memory;
```

Child and root contracts derive `Persistent, MemoryContract`; only the outer
actor additionally uses `actor_memory!` for installation behavior.
Root V2 imports its exact V1 type and constructs the target record, adopting
unchanged handles, delegating changed child versions and allocating new fields.
The library owns traversal, alias preservation and cleanup. Children can be
inline records, ModuleRefs or entries in maps. They need no global registration.
Normal actor upgrades need no application-authored source-file manifest or plan
identity because the internal job never escapes a successful installation. Frozen predecessor
contracts remain explicit build inputs; runtime does not discover modules.

The driver loops the bounded migration engine inside one synchronous
installation: eight copy items and 64 KiB of logical encoding work per internal
step, followed by physical reclamation in sixteen-unit write scopes. Each scope
releases transient caches and finalizes its ownership candidates before the next. The generated
hook returns only after conversion, activation, job cleanup and reclamation
complete. Any error traps installation; the IC rolls back earlier successful
internal transactions together with executable replacement. Native callers that
merely return `Err` do not have this enclosing rollback guarantee.

IC deterministic time slicing can suspend this synchronous work across rounds.
Other replicated calls wait until installation succeeds or fails; nonreplicated
queries may observe the older certified snapshot. No partial conversion is
published. Internal transactions do not replenish the finite whole-install
instruction budget. Source-plus-target storage, per-item work and the 14-MiB
transient allocator remain limits. Exceeding installation limits fails the
upgrade; there is no automatic public staged fallback. Store does not duplicate
IC rollback with an install-only or normal-operation undo journal. Root conversion
remains synchronous, independent of the CDK executor.

The lifetime rules in Section 9 apply to the entire actor graph. Migration jobs
temporarily pin unfinished targets and alias bookkeeping across internal
transactions, then release those pins during cleanup. These are kernel-owned
installation state, not extra application roots. Adopted children remain live;
omitted children are reclaimed when their old references disappear.

The root catalog checks the build-time `CONTRACT`, compact `SCHEMA` and explicit
revision described in Section 9. Same-contract replacement opens the current
root without reconverting it. Unmarked stores and unfinished jobs left by an
explicit staged API are rejected. The ordinary marker emits initialization, a pre-upgrade quiescence guard and
post-upgrade hooks. The guard checks runtime liveness, without serializing the
root: the controlled startup/retention profile preserves the durable arenas.

The Motoko compiler also emits hidden standard lifecycle hooks and checks a
recursive type description before actor initialization. Its type relation and GC
are different mechanisms. See [Motoko findings](../../research/motoko-actor-upgrades.md),
[IC installation execution](../../research/ic-atomic-upgrade-execution.md),
[root implementation](../../research/root-as-actor-body.md) and the
[verification record](../docs/verification.md) for evidence and qualification limits.

## 12. One logical kernel over retained and stable memory

### 12.1 Namespace, descriptors and physical routing

The IC host supplies `HybridMemory<RetainedMemory, StableMemory>` to one kernel.
The retained bootstrap owns the resource namespace, counters, descriptor
locators and both arena allocator heads. Descriptor pages
remain retained. A resource descriptor stores its selected `Storage`; allocation,
group control, payload and retention-trie blocks follow that resource's arena.
Root cells and catalog records are resources and can also be placed explicitly.
This separates common identity metadata from each collection's storage choice.

The internal high address bit selects the stable backing; the remaining bits
are its byte offset. `ResourceId` does not acquire a storage tag: callers still
hold one namespace/slot/serial handle. `BlockId` carries the tagged address and
allocation incarnation. Range and descriptor checks reject an allocation whose
backing disagrees with its owning resource. Collection plugins continue using
checked byte reads and their own layouts rather than implementing backend calls.

Both arenas have their own buddy free space and locality groups. The retained
16-KiB bootstrap is `ICRMEM07`, format 7; the stable 16-KiB anchor records its
format and the same namespace. Format requires fresh backing; open validates the
saved backing configuration and the pair of anchors. This prototype intentionally
rejects earlier kernel formats rather than retaining a compatibility path.
Identity validation is not snapshot consistency: restoring mixed-time snapshots
of the same namespace remains invalid. A host must restore both arenas from one
committed snapshot.

### 12.2 Module placement and reference composition

```text
Store<HybridMemory<RetainedMemory, StableMemory>>
  attached actor root (retained)
    inventory: ModuleRef<Inventory> (retained)
      listing map -> retained stock cells, stable blobs if explicitly chosen
    settings: ModuleRef<Settings> (stable)
```

`Module::create_in` selects the outer module's storage; ordinary `create` uses
the retained default. `ModuleRef::new_in(tx, Storage::Stable, constructor)`
allocates a child record and runs its constructor in a stable allocation scope.
`ModuleRef::new` inherits the caller's scope. Child updates restore the resource's
saved scope, and nested choices restore the previous scope on return. This is a
construction policy for new resources, not a relocation command. Existing maps,
cells and blobs keep their persisted placement whatever the caller's current
scope happens to be.

Inline records share their container's bytes and cannot be placed independently.
A typed child handle provides that boundary without names, catalog registration
or hand-assigned slots. Handles from retained objects can target stable resources
and vice versa; they share the same owner, retention graph and lifecycle checks.
Cross-owner references and handles from independently formatted stores remain
rejected. Cycles are rejected across both arenas, so this does not introduce GC.

An IC trap restores both backings, including reference accounting and allocator
changes. Store does not provide local returned-error rollback. Bounded retirement
follows each resource's actual backing and updates shared descriptor metadata.
`Stats` reports totals; `storage_stats(Storage)` separates physical/logical capacity
and arena counts.

### 12.3 Upgrade and runtime contract

The controlled retained profile uses memory64 and a pinned nightly toolchain
with a locally built standard library. Its total address limit is 6 GiB.
Stack/statics occupy the first 2 MiB, reusable transient allocation extends to
16 MiB, and the durable retained arena occupies the remaining range. Stable
payloads use the separate stable64 address space. Capacity is not a performance
qualification of a fully populated graph.

The build tool validates memory/global/data layout, transforms initialization
into controlled passive-segment replay and supplies the IC retention section.
A keep-memory upgrade rebuilds runtime memory while preserving the durable
arena and validating both backings. The whole hybrid kernel requires this mode:
stable payloads depend on retained descriptors and may reference retained data.
They are not a standalone recovery image after main memory is discarded.

The host holds one exclusive hybrid-kernel lease per entrypoint. Reopening
validates the stable anchor even when the call only touches retained resources.
After open, retained-only operations need no stable access; following a stable
handle invokes the stable path. Measurements must distinguish that operation
cost from per-call opening, Candid and final reply costs. Future host caching
requires its own authority and invalidation proof; it is not assumed here.

Both paths use checked codecs. Generated field access selects decoding, while
stable record reads still copy their framed bytes. Arbitrary Rust heap persistence
is not implemented. Stable memory capacity is fetched once per exclusive backing
acquisition and updated after successful growth, avoiding a size syscall for every
read or write.

The fixed transient region uses segregated free bins with bitmap selection and
boundary tags for direct neighbor coalescing. Small physical allocations use exact
8-byte classes below 1 KiB; larger classes have eight bins per power of two.
A free extent at the end of the region stays outside the bins: common allocation
and release move that frontier directly. Interior holes retain bitmap lookup and
direct coalescing. Reallocation can shrink or grow in place before falling back
to allocate/copy/free. This replaces linear free-list scans without changing the startup memory profile.
Transient allocations may outlive a message; the allocator does not reset live
runtime objects between calls. The cdk-rsx host enforces its runtime drain boundary before
transient state is reconstructed; Section 12.4 describes that outer runtime.

Typed module and map conversions preserve their source storage. A change to
constructor defaults does not migrate old instances. Explicit arbitrary-resource
relocation between arenas remains future work, as does recovery of a graph from
stable bytes after intentionally discarding the retained image.

### 12.4 cdk-rsx: the wasm64 application runtime

The Store engine remains independent of async execution. Its application host
is now **cdk-rsx**, a local source fork of the modern IC Rust CDK. Six local crates
provide the API, system bindings, endpoint macros, executor, timers and management
helpers. The workspace defaults to `wasm64-unknown-unknown`; native targets exist
for testing. There is no wasm32 implementation or switch, old CDK storage module,
stable serialization helper, legacy executor adapter or alternate host crate.
Raw stable-memory access belongs to the Store backend, not the application SDK.
Build checks reject dependencies that reintroduce the competing runtime/storage
crates. The pinned build profile uses the workspace-local nightly-2026-10-15 compiler,
edition 2024 and resolver 3, with Rust 1.99 as the declared language/library
minimum. The default compiler profile enables deterministic SIMD128; relaxed
SIMD, threads and user multi-memory are rejected. The native `cdk-rsx-wasm` tool uses wasmparser and
wasm-encoder to validate complete instruction bodies against an explicit IC
feature profile before and after startup transformation. It checks exact system
import/entrypoint signatures, protected memory ranges and metadata uniqueness.
Native tools do not inherit the canister's linker flags.

System principal reads use bounded stack buffers. Larger system-copy results use
the bindings' uninitialized-buffer APIs and publish the Vec length only after
the complete copy. This removes redundant initialization at that audited
boundary; ordinary Store reads still use initialized slices. Fixed-width codecs
use array chunks, without persisting Rust container layouts or native pointers.

Typed `#[cdk_rsx::query]` and `#[cdk_rsx::update]` methods use bounded Candid
argument/reply handling. `root::with` and `with_store` delimit synchronous Store
access; application code returns owned data before an `await` and reacquires
access afterward. The advanced lease API remains available. The call layer
rejects scheduling an IC call while that lease is held. This is a call-boundary
check, not a compiler proof about arbitrary user-written Future implementations.
The controlled compiler also enables and denies `must_not_suspend` for advanced
Store leases. Its incomplete nested-type propagation supplements scoped access
and the runtime guard; it is not a complete effect system. `root::read` supplies
an immutable service view, rejecting mutation through its access capability.

Native-only descriptors derive Candid from endpoint and constructor types using
the selected revision's Cargo features. The final Wasm validator compares method
names and modes with exports, and embeds the generated interface as metadata.
No interface-query export is added. Transport DTO definitions must not vary by
architecture; custom encoders/manual replies remain responsible for their declared
wire contract.
The timer runtime's exact private self-call export is checked separately: it
requires the global-timer hook, uses an eight-byte internal request and rejects
external callers. It is excluded from public Candid. Other reserved SDK method
names, modes or public declarations are rejected during artifact validation.

Future, callback and timer allocations live in the transient allocator. They
survive ordinary message boundaries, including suspension, until completion or
cleanup. Rebuilding this allocator while the old binary still owns callbacks
would invalidate those allocations. Therefore the root marker generates a
pre-upgrade guard that requires zero outstanding CDK call callbacks and an idle
executor. Canceling a future does not erase its outstanding callback obligation.
The executor also accounts for timer dispatch contexts. This check occurs at
upgrade, not on every ordinary Store open. Callback scheduling maintains a
constant-size counter; no global scan of stored application data is introduced.

Deployment stops/drains the canister before replacement. A direct upgrade with
in-flight runtime work is rejected and leaves the old executable intact. The
management helper's `InstallMode::Upgrade` always requests retained memory and
runs the guard; it does not expose flags to skip that guard or replace memory.
A controller using raw management calls remains responsible for following this
contract. After quiescence, IC installation atomically replaces the executable,
rebuilds transient state, checks/converts the root and resumes service. DTS can
slice root conversion without exposing a partially converted graph.

An optional `runtime = || { ... }` root argument runs synchronous setup returning
`()` after fresh initialization and after root conversion, with Store released.
A named function may also supply this expression.
Applications reconstruct timer registrations there, using durable schedule data
from the root when required. Registrations and ordinary Rust futures are not
persistent roots. Timer cleanup releases executor contexts, and cancellation
cannot resurrect a deleted timer or retain a dead context that blocks upgrades.

The [fork report](../../research/cdk-rsx-fork.md) records provenance, intentional
removals and qualification. The memory format is unchanged by the fork. This is
a prototype runtime with focused IC recovery tests, not a claim that every CDK
API, timer/cancellation combination or production workload has been qualified.

## 13. Developer experience

The actor declares its selected root once with `#[cdk_rsx::root]`.
The macro generates initialization, a pre-upgrade drain guard, post-upgrade and allocator integration.
Root V1 declares `actor_memory!(Memory)`; a successor declares
`actor_memory!(Memory, from v1::Memory => upgrade)`. Fresh installation constructs
the selected current root directly. An upgrade checks the saved predecessor
contract and runs the typed conversion to completion inside the generated
`canister_post_upgrade`. Shop has no public migration-maintenance phase.

```rust,ignore
// root/mod.rs
#[cdk_rsx::root(bindings = crate::scores::Scores,
    bind = |_, saved| Ok(crate::scores::Scores::bind(saved.players)))]
pub mod memory;
// Scores owns the Map handle and its operations; root only attaches and binds it.
```

The selected root version owns its constructor and converter. Application
methods declare typed IC endpoints and use synchronous root access:

```rust,ignore
#[cdk_rsx::update(guard = cdk_rsx::guards::controller)]
fn put(player: u64, score: u32) {
    root::with(|app| app.put(player, score));
}
```

All four application canisters use this authoring pattern. Their endpoints have
no manual Candid encoding, raw Wasm exports, Store reopening or target `cfg`
wrappers. The SDK macros generate the IC-only compilation boundary. Native tests
exercise ordinary domain functions and validate macro declarations; actual wasm64
builds and PocketIC validate endpoint bodies and their transport behavior.

Applications with several modules select `bindings = Root, bind = Root::bind` in
the root marker. Root contains only service attachments and startup wiring, with
no handwritten business methods. Simple apps may bind a single domain service
directly, as Quickstart does with Scores.
`Bindings` generates dependency accessors with visibility matching their fields.
An explicit private `Memory<Mem::State>` field becomes direct scoped `self.memory`
access and opts into a generated `bind(memory, dependencies...)` constructor in
field order. Ordinary value dependencies use `#[binding(value)]`; shared services
use `Rc`. Without a typed memory field, roots keep explicit constructor wiring.
The initializer validates the installed root, constructs this graph once and
reconstructs it after upgrade. Domain code implements read methods under
`A: Access` and writes under `A: MutAccess`. No user-maintained global registry,
manual memory slots or per-method root reconstruction is required.

The shared controller guard runs before Candid decoding, inside the proper
execution context. Domain errors propagated through the SDK accessor trap the
message. World bounds result counts and cursor inputs. Compile-fail checks cover
incorrect binding signatures, private handles, query mutation and escaping views;
real canister tests check authorization, query write rejection and upgrades.

Shop demonstrates root V1 → V2, nested inventory conversion, changed stock Cells,
adopted descriptions/settings and a new stable pricing module. Quickstart,
workflow and world demonstrate same-contract executable replacement. Every
example has its own Cargo crate, Candid interface, root folder and tests.
Generated hooks hide persistence lifecycle code; typed Candid endpoints and
business authorization remain explicit. cdk-rsx supplies the outer async runtime.

Native/PocketIC tests own old-image construction, assertions, forced failures
and time-slicing probes. The qualification-only memory-demo also uses raw named
roots to test lower-level engine behavior; those are not ordinary actor roots.
These are representative storage applications, not finished Takt/Reactor/Rechain
ports. Macros provide codecs, collision checks, bounds, depth and root identities.
Generated selected-field decoding is implemented. Constant-offset access and
specialized startup/compiler optimizations remain possible without changing the
application root model.

## 14. Measurements and their interpretation

### 14.1 Compiler SIMD qualification

The current profile enables SIMD128 after a matched PocketIC 16.0.0 experiment
with the pinned compiler. Four artifacts compare scalar/SIMD compilation and
retained/stable Map placement. Each runs the same 256 inserts and four
1,000-operation traces in three fresh canisters. Instruction counts repeat
exactly; independent value checks verify results. Enabled artifacts are identical
to the corresponding default-profile memory fixtures.

Relative to scalar compilation, SIMD reduces sampled instructions by 5.25–5.29%
for hot reads, 3.79–3.84% for varied reads, 0.83–0.90% for replacements and
0.76–0.81% for insertion. This measures the entire compiled module, including
standard-library vectorization. It is not an isolated vectorized search algorithm
or a latency/cycles guarantee. No hand-written SIMD collection implementation is
implied. See the [methodology](../benchmarks/simd.md) and
[frozen measurements](../benchmarks/results/ic-modern-simd.json).

### 14.2 Historical format-5 IC evidence

The format-5 source/artifact-pinned [IC report](../../research/artifacts/2026-10-16-store-implementation/ic-before.json)
recorded kernel opening at **241,416 instructions**, unchanged across sampled populations
and retirement backlogs. With 1,024 nested children, a complete nested lookup
costs **1,443,076 instructions** with zero, 1,024 or 8,192 pending retirements,
after a keep-memory upgrade and after reclamation. These fixed costs establish
that opening and lookup do not scan unrelated state; they do not establish that
metadata access is free. The fixture creates its controlled backlog through raw
owner transactions because ordinary module updates amortize cleanup.

The actor installation probe measures **4,107,351,867 instructions over three
rounds**, with a queued update waiting until V2 is active. A late failure restores
both arenas byte-for-byte and the old executable. This is migration correctness
and isolation evidence, not an application-throughput benchmark. See Section 15
and the [verification record](../docs/verification.md) for scope and reproduction.

Those IC [samples and proof flags](../../research/artifacts/2026-10-16-store-implementation/ic-before.json) use controlled
wasm64 binaries and record their artifact/source fingerprints. Matched placement
samples use the same hybrid kernel and vary only the scores map's arena; root
and common metadata remain retained. Nested-state samples separately measure
kernel opening, module binding and a complete lookup before/after backlog growth
and an actual binary upgrade. Counter intervals exclude reply/post-return work
and do not represent complete replicated-message cycle cost. Sparse high-address
markers qualify address width and persistence, not fully populated memory.

### 14.3 Historical native format-4 measurements

The native results below describe the earlier source-pinned format-4 snapshot.
Format 5 adds automatic rooted lifetimes and stronger catalog contracts, so
these older numerical costs do not measure the current implementation.

The preserved [scaling report](../benchmarks/results/scaling/README.md) measures the
format-4 kernel at independently varied live-resource count, retirement backlog,
child population and conversion cardinality. Each workload completes correctness
assertions before its results are published. Source/build/run manifests and an
executable hash identify the measured code. Native requested bytes include
metadata and undo-journal reads; they are not IC page faults, physical reads or
instruction counts. Single elapsed-time samples are diagnostic, not statistical
latency claims.

Store opening takes 12 backing reads requesting 240 bytes, unchanged from zero
through 70,000 live or retired resources, including a separate retirement queue
for each owner. Of this, one read requests the 144-byte stable anchor. Root
binding plus reading its scalar record is measured separately: 171 reads / 2,900
bytes at 64 through 70,000 filler resources. The root is deliberately created
last. This demonstrates direct access rather than a scan over intervening state;
it does not claim that root decoding or every complete lookup is free.

Attaching a typed stable child beneath a live parent's map requests 9,196 bytes
in this trace, unchanged with 0, 64, 1,024 or 8,192 descendants, and reads no stable
payload. Repeated scalar edits that retain that child's unchanged handle likewise
have constant costs. The unranked attachment fixture exercises shallow parent
ancestry; arbitrary broad unranked ancestry remains subject to the exact fallback
budget.

The fresh-view point-lookup trace reopens the kernel and root for every key, then
follows a Map value to an independently allocated Cell. At 70,000 Cells it
requests about 7,720 bytes and 268 backing reads per key. Reusing one immutable
view for the 256-key batch reduces these to about 4,308 bytes and 78 reads. These
figures expose remaining local metadata and decoding costs even after global
startup scans are removed. Cells alternate retained/stable placement. A separate
16-map interleaved trace verifies that retained-only lookups make no stable calls
after opening and verifies the stable reads against an independent value oracle.

A disposal request has the same 1,616 requested read bytes with zero through
8,192 descendants. Physical reclamation remains proportional to the graph: the
8,192-child fixture takes 3,074 turns at eight work units per turn. Its worst
measured whole turn requests 215,770 read bytes and writes 18,426 bytes. Work
units include bounded retention-index and allocator work; they are not IC
instruction allowances.

Dynamic conversion is measured with aliased child modules, further child modules
and opposite-tier nested maps. The 1,024-unique-child fixture takes 384 copying
turns and 6,144 charged items; no turn exceeds the configured 16-item allowance.
All aliases resolve to one replacement, every value and placement is checked,
and final live resources return to baseline. Metadata/allocator traffic is much
larger than charged encoded-item bytes. These are bounded-work and correctness
measurements, not proof that arbitrary application converters fit one IC message.

The focused [hybrid routing report](../benchmarks/results/hybrid/README.md)
separately measures four 4,096-operation Map traces through already recovered
handles. Retained lookup and replacement make zero stable backing calls after
open. Stable operations read their payload arena and shared retained metadata.
This report excludes per-operation root decoding and is not interchangeable with
the fresh-view scaling trace.

### 14.4 Earlier locality experiments

The earlier 32-workload native matrix, 20-case locality matrix and their
[combined report](../benchmarks/results/REPORT.md) are historical snapshots.
Their exact-byte assertions established the value of separating key/index
regions from payloads; locality changed with access pattern and small scalar
costs could regress. They are not measurements of formats 4 or 5 or their newer
conversion engine. No universal speedup over Motoko, stable structures or another memory
library is claimed. [Verification](../docs/verification.md) records the final
executed qualification, while [status](../docs/status.md) keeps the remaining
limits explicit.

## 15. Qualification and remaining work

Independent reviews covered identity checks, module-name collision handling,
group ownership/coalescing/reclamation, Map slab lifetimes, runtime startup and
measurement attribution. Findings produced regression fixes for foreign group
aliasing, writable allocator controls, zero-byte leaf borrowing, and excessive
tiny-map reservations.

The actor installation probe observed 4,108,047,781 instructions across three IC
rounds. A queued update executed only against the finished V2 root; a late trap
restored both arenas byte-for-byte and the old executable. Four ordinary canisters
separately qualify generated lifecycle hooks. The finite installation budget and
unqualified checkpoint-restart/full-capacity cases remain explicit limits.

The cdk-rsx fixture additionally qualifies cross-subnet await/callback delivery,
Store access during suspension, 64 callback-trap recoveries with live future
allocations, dual-arena callback rollback, in-flight upgrade rejection, observed
stop/drain, keep-memory replacement and timer reconstruction. Source review and
native regressions cover timer context release and cancellation restoration.
These focused cases do not qualify every cancellation or timer combination.

Tests cover nested references through splits/deletes, aborted identity reuse,
warmed-cache foreign handles, more than 255 instances/groups, bounded retirement,
named migration, schema mismatch, source-name/startup-order changes, and real IC
upgrades. See the [verification record](../docs/verification.md) for final counts
and commands.

The delivered boundary is deliberate:

- Compiled contracts, ranked typed references, direct descriptor locations and
  fixed-anchor opening remove global scans from ordinary calls. Opaque unranked
  graph rewiring retains a bounded exact ancestry fallback.
- Typed plans support dynamically discovered Map/ModuleRef/Cell children, tracked
  new resources and NodeStore conversion, with persistent alias preservation.
  Queue/History/RTree-specific conversion and changed keys still need custom
  low-level migration code. Each root/entry constructor remains bounded authored
  work; arbitrary Rust continuations are not persisted.
- Rooted resources automatically retire after their final persisted pin. Bounded
  reclamation handles descendants while preserving surviving aliases. There is no tracing GC, cyclic resource ownership or automatic ownership
  inference from a copied handle. Logical NodeId cycles live inside an explicitly
  owned store and require an application node-deletion policy.
- The IC provides whole-execution cross-arena rollback. Local returned errors across independent
  stores and automatic identity-preserving live relocation are not implemented.
- Generated fixed-object fields use explicit offsets and narrow reference-free
  writes. Variable-layout records still scan framing; reference-bearing setters
  still perform whole-record accounting. No native Rust ABI or arbitrary heap persistence,
  native-file power-loss recovery or comprehensive corrupted-image validator is claimed.
- The controlled wasm64 profile requires keep-memory upgrades and the generated
  cdk-rsx drain guard. Ordinary futures are transient; persistent application
  workflows must save their own state in Store. Full-capacity and exhaustive
  cancellation/runtime recovery remain separate qualification obligations.
- Measured byte traffic and instruction samples do not establish universal
  speedups or complete replicated-message cost.

Format 7 integrates generated object layouts for Cell and module fields and a
compact private representation for the complete sequence engine. Root ownership,
opaque attachments, mixed backing and explicit composed upgrades remain the
application model. Public identities retain generation and owner checks; a
trusted collection may traverse its own private links after resource admission.
This changes where internal checks occur without giving application code an
unchecked object-access interface.

The current allocator remains the reusable buddy allocator with 96-byte block
headers. Compact sequence links do not constitute a new slab allocator. Private
slabs, denser allocation authority, fixed prefixes for variable records and
Map node policy independent of buddy geometry remain opportunities. Future
changes must preserve useful key/value separation and measure first-access
locality as well as repeated-operation overhead.

The [experimental decision](../../research/2026-10-16-next-store-experiments.md)
and [mo:fast optimization reference](../../research/2026-10-16-mo-fast-optimization-reference.md)
explain why compiled representation and direct range access were chosen before
marginal publication or host-lifetime patches. A compiler plugin or general
collector is not required for this implementation. Performance results belong in
dated benchmark reports and research, separate from this paper. Qualification of
earlier format-6 artifacts remains historical evidence. Rebuilt format-7 Wasm
has passed the low-level IC suite, including generated field mutation rollback,
mixed backing, composed root conversion, DTS isolation, high addresses and
allocator reuse. The [current qualification record](../../research/artifacts/2026-10-16-typed-rooted-production/qualification.md)
identifies exact artifacts and application/runtime checks; changed formats are
never qualified solely by old results.

The [Rust/Wasm modernization record](../../research/rust-wasm-modernization.md)
tracks the current compiler/edition baseline, typed final-Wasm validation,
Candid generation, root attribute, immutable access and buffer/SIMD qualification.
Its implementation and measurement evidence distinguish adopted changes from
remaining experimental opportunities.

## Source and implementation notes

The earlier detailed investigations remain applicable as evidence, with their
recorded revisions and limits:

- [Motoko implementation findings](research/README.md) and the frozen
  [port requirements](needed.md).
- [IC execution and page behavior](research/ic-execution.md).
- [Motoko actor-body upgrades and EOP checks](../../research/motoko-actor-upgrades.md),
  [atomic IC upgrade execution](../../research/ic-atomic-upgrade-execution.md),
  and [root-as-actor-body direction](../../research/root-as-actor-body.md).
- [Hybrid-memory routing and lifecycle findings](../research/hybrid-memory.md).
- [Scalability and build-time contract findings](../research/scalability-and-build-contracts.md).
- [Wasm64 integration findings](../research/wasm64.md).
- [Current Rust, Wasm and IC modernization opportunities](../../research/rust-wasm-modernization.md).
- [Canister lifecycle and Candid host findings](../research/canister-lifecycle.md).
- [Automatic identity and upgrade findings](../research/automatic-identity-upgrades.md).
- [Structural schemas and memory revisions](../research/structural-schemas.md).
- [Versioned memory-convention findings](../research/versioned-memory-conventions.md).
- [Map locality findings](../research/map-locality.md).
- [Storage format](../docs/storage-format.md), [allocation groups](../docs/allocation-groups.md)
  and [backend contracts](../docs/backends.md).
- [Store implementation](../crates/cdk-rsx-store/src/storage.rs),
  [Map implementation](../crates/cdk-rsx-store/src/collections/map.rs),
  [module catalog and migrations](../crates/cdk-rsx-store/src/module.rs) and
  [typed upgrade engine](../crates/cdk-rsx-store/src/module/upgrade.rs).
