# What RSX adds to Rust stable structures

Read-only architecture review, 18 October 2026. RSX source reviewed at
`b8e099dcc9deb293cc38ff6d81f216e5cccb9bea`. This report changes no SDK code and
introduces no new performance measurements. Runtime and Candid work happening
concurrently is outside this source boundary.

RSX is useful when a canister needs independently owned module memory, many
dynamic module instances, shared persistent objects and explicit composed
upgrades. It supplies the graph and lifecycle machinery connecting those pieces.
For a canister with a few independent stable maps and a deliberately simple
schema, released `ic-cdk` plus `ic-stable-structures` is already a capable, simpler
choice. RSX is an unreleased persistence/runtime design with a larger trust and
qualification burden.

The difference is not that stable-structures lacks persistence, checks or upgrade
support. Its collections already operate directly in stable memory and reopen
without serializing all entries. RSX adds one root-owned graph, recursive
representation contracts, scoped module access, counted ownership and a shared
upgrade engine. Direct retained collections are a separate additional capability;
their presence does not establish heap-speed application calls.

## The comparison being made

The upstream reference is the repository's pinned **ic-cdk 0.20.3 and
ic-stable-structures 0.7.2**, not an unspecified old release. See the
[fixture manifest](../../../bench/four-way/upstream/Cargo.toml),
[lockfile](../../../bench/four-way/upstream/Cargo.lock#L296) and
[source provenance receipt](../../../bench/four-way/upstream/evidence/provenance.json).
The stable-structures crate checksum is
`8ee3372ddc0cf2a747fc26ce2d075a240ed6bfab151e63bc70109e8967f7ce6f`;
its packaged source identifies upstream commit
`72b02ab65b6c6fbf53fbabf752732d2726539377`.

The inspected local upstream sources are under
`ver1/.cargo-home/registry/src/index.crates.io-1949cf8c6b5b557f/ic-stable-structures-0.7.2/`.
The MemoryManager, BTreeMap and Storable file hashes were checked against that
receipt. Official documentation was consulted on the review date; source-specific
claims below concern 0.7.2 even if a current documentation page later changes.

| Concern | ic-cdk + stable-structures 0.7.2 | RSX at the reviewed revision |
| --- | --- | --- |
| Persistent storage | Independent stable structures supplied with nonoverlapping `Memory` instances | One Store namespace owns resources in retained and stable arenas |
| Memory composition | Application assigns virtual memories or designs a shared keyed representation | A typed actor root contains opaque child handles; children may contain more children |
| Module privacy | Ordinary Rust privacy and application APIs | Ordinary Rust privacy, plus generated scoped bindings following a prescribed memory/service split |
| Compatibility checks | Structure/allocator format versions, bounds checks and application-chosen decoding | Physical format guards, recursive root representation contract, memory revisions and per-access identity/layout checks |
| Schema evolution | Compatible `Storable` decoding, application migrations and supported library-format transitions | Exact compiled predecessor and successor, typed child conversions, alias bookkeeping and cutover |
| Object lifetime | Application decides what stored IDs/records mean and when to remove them | Persisted references retain resources; final detachment schedules retirement and bounded reclamation |
| Direct retained data | Ordinary heap values are transient under the normal replace-memory lifecycle | Restricted pointer-free `retained::Map`, `HashMap` and `Vec` survive the checked KEEP lifecycle |
| Upgrade scale | Unchanged structures reopen in place; changed application data needs an appropriate migration strategy | Unchanged handles are reused; generated changed-root upgrades currently finish within one finite installation |

These are default facilities, not impossibility results. An application can build
opaque services, dependency injection, schema fingerprints, object IDs and a
migration protocol on stable-structures. RSX packages those decisions into one
coherent persistence model.

## What 255 MemoryIds actually mean

The standard MemoryManager offers IDs **0 through 254**. Each selects a virtual
memory whose buckets are allocated as it grows. They are not 255 equal physical
partitions, and merely obtaining all IDs does not reserve 255 shares of the
canister's maximum storage. The official
[MemoryManager chapter](https://dfinity.github.io/stable-structures/concepts/memory-manager.html)
explains the virtual-memory interface; the pinned
[implementation](https://github.com/dfinity/stable-structures/blob/72b02ab65b6c6fbf53fbabf752732d2726539377/src/memory_manager.rs#L51)
defines its ID and bucket limits.

With the default 128-page buckets, each bucket is 8 MiB and the 32,768-bucket
table addresses 256 GiB of bucket payload in total. That is a limit of this
manager configuration, separate from the IC stable-memory capacity. Bucket size
is configurable. In 0.7.2, buckets assigned to an ID are not returned to the
manager when a collection becomes empty. A collection's own allocator can still
reuse its internal free space. The
[pinned manager's documented limitations](https://github.com/dfinity/stable-structures/blob/72b02ab65b6c6fbf53fbabf752732d2726539377/src/memory_manager.rs#L129)
make this distinction explicit.

The ID count is not a universal 255-object or 255-business-module ceiling.
Applications can put many logical objects in one map, use composite keys, inject
`VirtualMemory` into encapsulated services, or implement another allocation
scheme. A Log also needs more than one supplied memory, so one ID does not
necessarily equal one structure. The coordination burden is that the chosen
assignments and interpretations must remain consistent across the application
and its upgrades.

RSX removes that particular global slot assignment from application code.
Repeated constructors produce distinct durable identities. A map of child
handles can own many child module instances without reserving a MemoryId for
each. Count, allocation and metadata capacity are still finite; replacing the
ID table does not produce unlimited storage.

## One persistent graph; services are a separate graph

The actor has one persistent root. A module's complete state lives in its own
`memory/vN.rs`. Its parent stores an opaque, exact-version `MemoryHandle`, not
the child's mutable record. The child can own collections, cells, blobs and
other child handles. Attachments can be static fields or entries in dynamic
collections. Persistent sharing makes this an acyclic ownership graph rather
than necessarily a tree.

The implementation separates that graph from transient services. A service
stores a private `binding::Memory<Mem::State>` identity and its ordinary Rust
dependencies. Root binding constructs those services once after installation or
conversion. An `Rc<Inventory>` injected into Checkout supplies behavior; it is
not another saved root and does not retain Inventory's persistent memory.
[Bindings and Actor](../../../ver1/crates/cdk-rsx-store/src/binding.rs#L134) implement
this split. [ModuleRef](../../../ver1/crates/cdk-rsx-store/src/module/reference.rs#L7)
implements separately allocated child memory.

These are excerpts from the actual Shop canister:

```rust
// inventory/mod.rs
#[derive(Bindings)]
pub struct Inventory {
    memory: Memory<Mem::InventoryRoot>,
}

// root/mod.rs, inside Root::bind
let inventory = Rc::new(Inventory::bind(saved.inventory));
Ok(Self {
    checkout: Checkout::bind(inventory.clone()),
    inventory,
    branches: Branches::bind(saved.branches),
    settings: Settings::bind(saved.settings),
    #[cfg(feature = "revision-two")]
    pricing: Pricing::bind(saved.pricing),
    #[cfg(not(feature = "revision-two"))]
    pricing: Pricing::fixed(),
})

// lib.rs
#[update(guard = cdk_rsx::guards::controller)]
fn purchase(id: u64, quantity: u32) -> u64 {
    root::with(|app| app.checkout().purchase(id, quantity))
}
```

These are excerpts, not a new standalone application template. The exact
[root wiring](../../../ver1/canisters/shop/src/root/mod.rs#L30),
[Inventory service](../../../ver1/canisters/shop/src/inventory/mod.rs#L12),
[Checkout implementation](../../../ver1/canisters/shop/src/checkout.rs#L1) and
[endpoint](../../../ver1/canisters/shop/src/lib.rs#L113) show the complete code.
Checkout invokes Inventory's public methods without knowing its attachment path
or accepting a Store argument. Root remains responsible for attachments and
startup wiring; business methods belong to services.

The child's wrapper field and state fields use owner-module visibility such as
`pub(in crate::inventory)`. Ordinary parent or sibling Rust code can pass the
handle, but cannot unwrap it or access the private record through that wrapper.
This is useful compile-time encapsulation. It is not isolation from malicious
code in the same Wasm: raw Store APIs, custom codecs and unsafe collection
implementations are trusted infrastructure. Nested children share the actor's
allocation `OwnerId`; RSX does not give every business module a separate runtime
security principal. A developer can also weaken privacy by exposing an inner
handle, broad mutable callback or overly broad field visibility.

## Identity, representation and version are different things

A `ResourceId` identifies a particular allocated resource using the Store
namespace, descriptor slot and serial. A handle remains the same identity when
moved from one saved attachment to another. Copying it aliases the resource;
constructing another instance allocates another identity. Identity is not
derived from `root.inventory`, a Rust type name or the order in which services
are bound. See [identity.rs](../../../ver1/crates/cdk-rsx-store/src/identity.rs) and
[ModuleRef construction](../../../ver1/crates/cdk-rsx-store/src/module/reference.rs#L40).

A representation contract describes how a type and its referenced contents are
stored. Derived encoded records use field/variant names, child representations,
bounds and object-layout information. Reordering encoded record declarations
does not itself reorder their canonical stored fields; renaming a field changes
its structural contract. Direct retained records additionally depend on native
field offsets and geometry, so their reordering can change the ABI.

A memory revision records the declared semantic version. `MemoryContract`
derives it from the terminal `vN` module. Source paths and type names otherwise
do not identify instances. Advancing a revision does not perform a conversion;
the author supplies that conversion. Semantic changes with identical bytes
still need version review. Frozen parents import exact child versions rather
than a moving `current` alias.

The root catalog saves a compact schema, a 32-byte recursive object contract and
the root memory revision. A `ModuleRef<Child>` incorporates the child's revision
and representation graph into its own contract, so a declared child's change
propagates through parents to the root. Collection handles incorporate their
key/value contracts and private layouts. Retained handles incorporate element
ABIs and collection geometry. The machinery is visible in
[Catalog::check](../../../ver1/crates/cdk-rsx-store/src/module.rs#L106),
[ModuleRef's contract](../../../ver1/crates/cdk-rsx-store/src/module/reference.rs#L241),
[compile-time contract graphs](../../../ver1/crates/cdk-rsx-store/src/codec/graph.rs#L1)
and [retained Map's contract](../../../ver1/crates/cdk-rsx-collections/src/retained/map.rs#L103).

This summarizes the **declared type graph**, including types of children that
may occur in collections. It does not discover dynamic plugin schemas, visit
every instance, hash all saved data or prove that custom code describes its
bytes truthfully. A representation signature does not inspect implementations
of `Ord`, equality, hashing, business rules or converters. Those can change
meaning while leaving the signature unchanged.

## What is checked, and when

| Boundary | Current checks and their limits |
| --- | --- |
| Build time | Derives compute recursive contracts and layouts, reject local field/variant ID collisions, validate memory revision syntax and codec/profile bounds, and type-check declared converters. `Retained` requires supported fields and explicit `repr(C)`. The build cannot inspect a deployed image or establish future domain semantics. |
| Before retained startup | The transformed Wasm checks the fixed bootstrap anchor and saved platform geometry/format before resetting runtime memory. This is a physical ABI check, not a compiler or application-code hash. |
| Store opening | Magic/Store format, identity, paired stable anchor and arena bounds are checked. Saved resource directories and retirement work remain lazy. |
| Root installation/opening | The saved root must match the selected current contract or the declared predecessor. Unknown contracts, absent roots and pending jobs are rejected rather than treated as fresh installations. |
| Ordinary access | Capabilities restrict query/update authority; identity, owner, liveness, incarnation, kind/schema and relevant extents are checked or reused within their valid admission scope. Mutation revisions invalidate cached facts. Private collection links rely on trusted invariants after admission. |
| Conversion | The engine checks the saved phase, source/target contracts, generation and recorded declarations/aliases; adapters validate their structural results. The high-level driver does not prove application semantic correctness. |

Sources: [derive implementation](../../../ver1/crates/cdk-rsx-store-derive/src/lib.rs#L119),
[MemoryContract derive](../../../ver1/crates/cdk-rsx-store-derive/src/memory_contract.rs),
[bootstrap guard](../../../ver1/crates/cdk-rsx-wasm/src/lib.rs#L493),
[Store::open](../../../ver1/crates/cdk-rsx-store/src/storage.rs#L1332),
[root opening/access](../../../ver1/crates/cdk-rsx-store/src/module.rs#L288) and
[typed upgrade steps](../../../ver1/crates/cdk-rsx-store/src/module/upgrade.rs#L177).

The recursive contract covers both stable and retained children because both
belong to the same typed root. **It does not scan 500 GiB to validate them.**
Store opening reads fixed control information; root opening checks its saved
contract and decodes the root record containing handles. A child's actual bytes
are admitted when accessed. This is deliberately not a comprehensive
corrupted-image validator.

There is one startup qualification to the no-scan statement:
[`open_actor`](../../../ver1/crates/cdk-rsx-store/src/module/actor.rs#L76) drains pending
retirement work. An unchanged upgrade with a large cleanup backlog can therefore
do substantial reclamation even though contract validation itself does not walk
the data. Authored constructors and binding functions must also remain bounded;
their names do not guarantee constant work.

## Unchanged data and a changed root take different paths

When the Store/platform formats and the selected root contract are unchanged,
the new binary reopens the existing graph. It does not deserialize every map
entry into the Rust heap, recreate every child or rebuild unchanged indexes.
Normal binding restores transient services from saved handles.

When the root changes, V2 names its exact frozen source:

```rust
cdk_rsx_store::actor_memory!(Memory, from v1::Memory => upgrade);
```

Shop V2's [root converter](../../../ver1/canisters/shop/src/root/memory/v2.rs#L34)
delegates changed Branches and Inventory handles, copies the unchanged Settings
handle and constructs Pricing. The
[Inventory converter](../../../ver1/canisters/shop/src/inventory/memory/v2.rs#L41)
rebuilds its listing map and changed Stock cells while adopting each unchanged
description Blob. The [Branches converter](../../../ver1/canisters/shop/src/branches/memory/v2.rs#L29)
traverses its own directory and calls Inventory's public converter for each child.
This is actual composed conversion, rather than global slot reassignment.

Each converter is required to read its own frozen source and delegate children
through their opaque APIs. It must not use a sibling's converted state or make
the result depend on sibling conversion order. Rust privacy protects records;
the remaining conversion-locality rule is an authoring convention, not dynamic
read-set enforcement. Converters must be deterministic and free of calls,
clocks and uncontrolled global mutation because declaration replay is part of
the traversal engine.

The shared alias table ensures repeated conversions of one source identity
reuse the matching target; contradictory conversion declarations are rejected.
Changed resources can acquire new target identities. Unchanged adopted handles
keep their original identities, and aliases to a converted source converge on
the recorded target. The engine preserves source placement in the ordinary
module and collection helpers. Changing a constructor's default placement does
not move existing data. General identity-preserving relocation between arenas
is not implemented.

Fresh V2 installation constructs V2 directly. The normal lifecycle accepts its
current root or its exact compiled predecessor, rather than rebuilding a chain
of historical installations. The macro checks that the target revision advances;
the repository's release convention determines which predecessor was actually
deployed. See [actor_memory! and upgrade_actor](../../../ver1/crates/cdk-rsx-store/src/module/actor.rs#L18).

## What the migration driver can and cannot finish

The generated actor lifecycle calls `upgrade_actor` during `post_upgrade`.
That function loops the typed migration engine until completion and drains
reclamation before returning. Internal steps group at most 128 items and
64 KiB of logical encoding work; the first item can exceed that byte allowance
to allow progress. These are cooperative grouping bounds, not a bound on every
instruction, temporary allocation or stable page a converter may touch.

The IC can time-slice installation across rounds while retaining one atomic
upgrade boundary. A trapping pre/post-upgrade restores the previous executable
and application state; execution charges and some system bookkeeping are not
an application rollback guarantee. RSX relies on the IC boundary instead of
keeping its own undo journal.
The authoritative [IC canister-interface specification](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/#canister-upgrades)
defines those semantics. Internal write scopes are not new IC messages and do
not reset the installation allowance. Replicated calls cannot observe a partial
installed target. The repository's
[IC execution review](../../archive/background/ic-atomic-upgrade-execution.md#which-calls-can-run-while-an-upgrade-is-paused)
identifies queries of the previous committed snapshot as a source-derived
inference from replica revision `60344996b38c27481445fb45b8f4372cb2673768`, rather
than a newly measured concurrent-query guarantee.

The [published limits](https://docs.internetcomputer.org/references/resource-limits/#memory-limits)
currently give 300 billion instructions per installation/upgrade, 8 GiB of
stable-memory reads and 8 GiB written per upgrade, 6 GiB Wasm memory for wasm64
and 500 GiB stable capacity. Available subnet capacity and canister settings
also matter. A huge source-plus-target rewrite can exceed these limits even
when its small batches are correct. Direct retained conversions need capacity
for source and target in their smaller arena as well. Capacity is not evidence
that a full-capacity conversion has been qualified.

The low-level Store **does** expose staged APIs: `Migration::begin`, `step`,
`validate_step`, `activate`, `abort`, `cleanup_step` and persisted progress.
`UpgradePlan` supplies typed collection traversal above it. Staged jobs save a
PlanId plus source/target contracts; the host must keep converter/configuration
meaning consistent with that ID. The Store cannot verify that an arbitrary
binary's code matches a claimed PlanId.
[migration.rs](../../../ver1/crates/cdk-rsx-store/src/module/migration.rs#L1104) and
[upgrade.rs](../../../ver1/crates/cdk-rsx-store/src/module/upgrade.rs#L109) are the actual APIs.

Those APIs are not an automatic large-upgrade fallback in the generated SDK
actor lifecycle. A canister adopting staged application migration still needs
an intentional release protocol: source/target availability across calls,
endpoint gating, eligibility/drain rules, scheduling, resumability and final
service rebinding. Raw maintenance access must not mutate the frozen source.
This remains a material product-design and qualification obligation for data
that cannot be rewritten within one installation.

Bulk helpers reduce work rather than removing it. The encoded key-preserving
Map adapter streams its source through a collection-owned sorted target writer;
the direct retained Map adapter batches 64 entries and inserts through a retained
writer. Neither turns arbitrary conversion into constant-time work. Current
convenience helpers do not cover every collection or changed-key reindexing:
[`UpgradeRetained`](../../../ver1/crates/cdk-rsx-collections/src/retained/upgrade.rs#L11)
currently supplies retained Map value conversion, while
[`UpgradeCollections`](../../../ver1/crates/cdk-rsx-collections/src/upgrade.rs#L27)
and custom `CollectionConversion` adapters cover their declared cases. Custom
semantic validation belongs in authored conversion/low-level validation.

## Root ownership, aliases, removal and Rust drop

Saved references own resources. Encoded records and collection entries report
their resource-reference occurrences; Store maintains retaining edges and
inbound multiplicity. In the ordinary root-owned APIs:

- Saving a handle creates or preserves a persisted pin. A second saved occurrence
  aliases the same resource and adds another pin.
- Removing an attachment releases its occurrence. Final detachment schedules the
  resource for retirement when the write scope finalizes.
- Removing a parent eventually releases its outgoing pins. A descendant shared
  by a surviving parent remains live.
- A copied local handle, service object or `Rc` is transient. It neither creates
  a persistent pin nor prevents retirement, and Rust `drop` does not erase data.

Create/use/attach and remove/move/reattach sequences must stay within one
`root::with` scope. Deferral lets a handle temporarily have no saved attachment
without destroying it before the move completes. Separate root scopes are
separate finalization boundaries even within one message. Never let a scoped
view cross `await`.

Retirement and physical reclamation are distinct. Scope finalization checks
touched disposal candidates; bounded reclamation later releases edges and
returns allocations to Store's reusable pools. Ordinary actor updates perform
a small reclamation prepass; `root::reclaim(budget)` supplies explicit progress.
A parent's removal does not promise immediate revocation of every previously
captured descendant handle. Reclaimed space is reusable within the Store;
neither retained nor stable physical memory is thereby shrunk at the IC.
See [edge accounting](../../../ver1/crates/cdk-rsx-store/src/storage/graph.rs#L183),
[finalization/reclamation](../../../ver1/crates/cdk-rsx-store/src/storage.rs#L3413) and
[Actor::update/reclaim](../../../ver1/crates/cdk-rsx-store/src/binding.rs#L218).

Owning cycles are rejected. Static reference-depth proofs avoid graph traversal
for ranked cases; recursive/unranked rewiring uses bounded exact cycle checks.
This is reference-counted ownership with an acyclic-graph rule, not tracing GC.
Logical NodeStore links can form cycles because they are non-owning IDs; authors
still need a node-deletion policy.

## Retained, stable and the runtime upgrade boundary

RSX currently has both encoded collections, which can use retained or stable
placement, and distinct direct retained collections. The latter operate through
native loads/stores on restricted `Retained` values. The unsafe trait requires
fixed-size, pointer-free, reference-free, all-bit-valid values without Drop or
interior mutability. The derive supports explicit `repr(C)` records of supported
scalars/arrays/nested records and fingerprints field names, offsets, sizes,
alignments and nested ABIs. It excludes ordinary Rust containers, pointers,
owning resource handles, bool and enums. Its padding-aware writer avoids copying
uninitialized struct padding. These are
[implemented requirements](../../../ver1/crates/cdk-rsx-store/src/retained.rs#L47),
not blanket permission to cast arbitrary saved bytes to arbitrary Rust types.

Retained direct elements cannot themselves own child ModuleRefs. Their
collection handle is still an ordinary graph-owned persistent field. Encoded
collections remain the route for reference-containing values. This is one
logical Store and root with different collection datapaths, rather than two
independent persistence systems.

The IC's [management interface](https://docs.internetcomputer.org/references/ic-interface-spec/management-canister/#ic-method-install_code)
can preserve main Wasm memory with `wasm_memory_persistence = opt keep`; the
ordinary Rust replace-memory pattern does not use that retention. RSX requires
KEEP for the **whole hybrid graph**, including stable-heavy applications:
resource descriptors, allocator metadata and root information remain retained.
Stable payload bytes alone cannot reconstruct it after discarding main memory.

RSX's [checked platform profile](../../../ver1/crates/cdk-rsx-platform/src/profile.rs#L8)
reserves the first 2 MiB for stack/statics, 2–16 MiB for the transient allocator,
and the remaining main memory for the controlled retained arena. The final
artifact transform guards the fixed bootstrap first, then clears/reinitializes
the runtime zone and replays static data. Store format validation precedes
allocator adoption, and root contract validation precedes typed root access.
Semantic interpretation changes not captured by layout constants require an
explicit library/platform format bump. There is no arbitrary compiler-code
compatibility proof or physical anchor-relocation protocol.

Services, futures, timers and ordinary Rust heap allocations do not become
durable just because bytes in main memory are retained. Generated lifecycle
hooks require drained tracked callbacks and an idle executor before replacement,
then rebuild services and explicitly restore runtime registrations. The
[pre-upgrade guard](../../../ver1/crates/cdk-rsx/src/wasm.rs#L145) enforces the supported
SDK runtime boundary; developers must not hide live work in untracked callbacks
or bypass it. The transient allocator survives ordinary message boundaries and
resets only during binary startup. Its fixed 14 MiB region is a concrete
application limit, separate from the durable arena and the platform's 6 GiB
main-memory limit.

## What upstream already checks and supports

Stable-structures 0.7.2 has meaningful representation checks. MemoryManager
loads its magic and layout version. BTreeMap checks its header version, and its
allocator and node formats have their own versions. `Storable::to_bytes_checked`
and `into_bytes_checked` enforce declared fixed/max byte bounds; Cell detects
unsupported cell versions. Reading values invokes the chosen `from_bytes`
implementation. The
[pinned BTreeMap](https://github.com/dfinity/stable-structures/blob/72b02ab65b6c6fbf53fbabf752732d2726539377/src/btreemap.rs#L396),
[Storable](https://github.com/dfinity/stable-structures/blob/72b02ab65b6c6fbf53fbabf752732d2726539377/src/storable.rs#L13)
and [Cell source](https://github.com/dfinity/stable-structures/blob/72b02ab65b6c6fbf53fbabf752732d2726539377/src/cell.rs#L174)
show the exact behavior. In that release Cell's incompatible version is reported
through a panic containing its `InitError` description.

These checks are not an application-root recursive schema signature.
`Storable` declares bytes and bounds, with no required type fingerprint or
resource-reference visitor. Reopening the same MemoryId with a different type
having compatible bounds need not detect its application-level mismatch before
a decoder or operation encounters it. Authors must preserve their byte formats,
key ordering and memory assignment, or explicitly migrate them. Some `init`
methods create a fresh structure when magic is absent; choosing a wrong memory
is not generally converted into a safe application migration. RSX's existing
root-open path instead rejects absence/mismatch.

Upstream also has real schema-evolution support. Its official
[schema-upgrades chapter](https://dfinity.github.io/stable-structures/schema-upgrades.html)
shows a developer-chosen CBOR representation evolving with defaults and optional
fields. Compatible decoding can avoid an eager full rewrite. Separately,
BTreeMap's `load_helper` explicitly supports its internal V1-to-V2 library
layout transition. Neither should be described as absent migration support.

For incompatible application changes, a developer can retain old/new value
decoders, migrate records into another structure with saved progress, or design
a lazy versioned representation. Such protocols are application work; the
examined public API does not provide RSX's general typed root/descendant
conversion, persistent alias mapping and automatic object retirement as one
framework. Conversely, RSX's stricter exact contracts intentionally require an
explicit successor conversion for changes that an upstream tolerant decoder
might handle lazily.

## Costs, responsibilities and documentation reconciliation

RSX incurs shared descriptor/identity checks, reference accounting, revisions,
scope management and reclamation. Stable access still copies through the IC
system API. Encoded fields may decode/repack; direct retained collections still
pay admission and mutation publication and only support restricted element
types. Moving checks to compilation and reusing scoped proofs reduces work;
it does not remove these responsibilities. A single shared allocator/graph also
increases the consequences of a bug in trusted Store infrastructure compared
with deliberately isolated structure memories.

No historical benchmark establishes present universal superiority over heap
collections or upstream stable-structures. Performance comparisons must pin the
actual SDK/compiler/target, workload and final Wasm. In particular, operation
body counters omit argument decoding, scope entry, reply construction and other
runtime memory touches. RSX's benchmark fixtures distinguish wasm64 RSX from
the pinned upstream release's wasm32 stable backend. This report makes an
architecture case, not a new speed claim.

The guarantees depend on developers keeping frozen contracts honest, declaring
semantic revisions, preserving comparator/hash meaning or rebuilding indexes,
bounding admission/results/converter work, maintaining private module APIs and
using supplied scoped mutation paths. Custom codecs must truthfully encode,
decode and visit references; custom retained implementations must satisfy their
unsafe ABI contract. Authored converters must preserve domain invariants.
Financial/workflow correctness, authorization, retry semantics and external
effects are not proved by a memory signature. Expected business rejections
should be validated before persistent writes. IC traps roll back the whole
execution; a returned `Err` caught by native code is not an undo transaction.

The current whitepaper's sections 4.4, 11.4 and 12.3 substantially match the
reviewed implementation: exact recursive contracts, a synchronous generated
installation driver, distinct direct retained storage and KEEP startup guards.
Three qualifications should accompany its broad descriptions:

1. Its no-content-scan opening statement applies to compatibility validation.
   `open_actor` additionally drains pending retirement work; it does not promise
   an unchanged upgrade of constant total cost.
2. Its general conversion framework is extensible, but convenience adapters are
   collection-specific. Direct retained Map conversion exists; equivalent
   built-in retained HashMap/Vec converters are not present in the reviewed
   `UpgradeRetained` trait. The generic staged API is not a generated actor
   lifecycle fallback.
3. The comment on
   [`ModuleRef::retire`](../../../ver1/crates/cdk-rsx-store/src/module/reference.rs#L155)
   says application policy must explicitly retire discarded descendants. That
   wording is incomplete for root-owned resources. Low-level resources without
   disposal intent can require an explicit descendant policy; ordinary
   root-owned creation sets deferred disposal intent, which retirement preserves
   and bounded reclamation propagates. It should not be read as requiring manual
   recursive cleanup after ordinary attachment removal. The distinction is
   visible in `create_resource`, `retire_with_policy`, `request_disposal` and
   `reclaim_units`.

The practical reason to choose RSX is that a module can own a versioned memory
graph, be instantiated and moved without global memory-slot coordination, expose
ordinary service methods, and participate in a checked root upgrade with
shared lifecycle bookkeeping. Choose stable-structures when independent
collections plus application-managed schemas and lifecycle are sufficient.
For either choice, a large incompatible migration needs an explicit, tested
operational plan; neither a schema signature nor the IC's storage capacity makes
that rewrite free or unbounded.
