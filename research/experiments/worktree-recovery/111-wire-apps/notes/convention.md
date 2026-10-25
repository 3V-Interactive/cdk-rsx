# Memory and application conventions

For the goals behind this structure, read
[application memory layout and goals](ver1/design/memory-layout-and-goals.md).

Use `cdk_rsx_store` for contracts, codecs, bindings and lifecycle machinery, and
`cdk_rsx_collections` for the standard data structures. A custom collection crate
can supply the same typed field/view pattern without changing root composition;
see the [independent collection example](ver1/examples/custom-collections/README.md).

Each canister is its own crate. Its persistent root and each stateful module own
`memory/v1.rs`, `memory/v2.rs`, and a `memory/mod.rs` selecting the current version.
The root owns the persistent graph. Keep `root/` limited to attachments, their
constructors/conversion composition and startup wiring. Business operations, child
directories and lifecycle probes belong in modules and their tests.
Transient services own behavior and receive
their memory handles and dependencies at startup.

The `memory/vN.rs` convention applies to persisted state. A transient service
with only callbacks, timer registrations, derived indexes or execution-local
accounting does not need an empty memory module. State that must survive an
upgrade still belongs to an attached, versioned memory owner. Rebuild transient
indexes from that state during startup, and document this boundary explicitly.
For example, Reactor's scheduler keeps transient driver references and callback
permits; Reactor's memory contract owns queued messages, while Takt's contract
owns workflow progress and deadlines. Saved scheduler settings are ordinary
values in a versioned contract, not a second persistent scheduler instance.

```text
src/
  lib.rs                        typed IC endpoints
  root/
    mod.rs                      root marker and startup composition
    memory/
      mod.rs                    pub use v2 as current
      v1.rs                     frozen root contract
      v2.rs                     new root, constructor and V1 conversion
  inventory/
    mod.rs                      Inventory service and its public operations
    memory/
      mod.rs                    pub use v2 as current
      v1.rs                     complete private state + opaque MemoryHandle
      v2.rs                     new state + child-owned conversion
  checkout/mod.rs               service receiving Rc<Inventory>; no memory needed
```

`checkout.rs` is equivalent when a stateless module needs only one file.
Frozen parent versions import exact child versions, never the changing `current`
alias. Ordinary implementation code imports `memory::current as Mem`. Each memory
version owns its complete stored types; do not import live domain structs into
frozen schemas. Transport DTOs can live in `api.rs` separately.

## Declare an opaque child memory

This abbreviated pattern follows [Shop Inventory](ver1/canisters/shop/src/inventory/memory/v2.rs):

```rust,ignore
// inventory/memory/v1.rs
use cdk_rsx_store::{Persistent, MemoryContract, Result, Storage, StoreWrite};
use cdk_rsx_collections::map::Map;
use cdk_rsx_store::module::ModuleRef;

#[derive(Persistent, MemoryContract)]
pub(in crate::inventory) struct InventoryRoot {
    pub(in crate::inventory) listings: Map<u64, Listing>,
}

#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {
    pub(in crate::inventory) inner: ModuleRef<InventoryRoot>,
}

pub fn new(tx: &mut impl StoreWrite, storage: Storage) -> Result<MemoryHandle> {
    Ok(MemoryHandle {
        inner: ModuleRef::new_in(tx, storage, |tx| Ok(InventoryRoot {
            listings: Map::new(tx)?,
        }))?,
    })
}
```

`MemoryContract` derives the revision from the enclosing `vN` module. `Persistent`
computes field/variant IDs and recursive contracts during compilation, detecting
ID collisions. Ordinary values such as `Listing` derive only `Persistent`.
No family strings, numeric tags, memory slots or runtime module registration are
needed. Different constructor calls create different identities.

Reusable libraries may parameterize their memory and service types. For example,
`Memory<Mem::State<Progress, Error>>` pairs with
`Mem::MemoryHandle<Progress, Error>` and derives a private
`StateView<A, Progress, Error>`. A generic service produces
`ServiceView<'a, A, Progress, Error>`. Type and const parameters preserve their
bounds and are included through the instantiated recursive contract. Module
version syntax is validated even for unused generic definitions; representation
validation happens when a concrete root or resource instantiates them. This adds
no runtime registry or erased payload representation.

A concrete module may store its own opaque `MemoryHandle` in a child collection,
or compose mutually recursive module types. Finite compile-time schema graphs
describe these types without adding author-written IDs or registries. The live
attachment graph must remain acyclic: recursive types use bounded dynamic cycle
checks, and moves, aliases and final detachment follow ordinary counted ownership.
Use [NodeStore](ver1/docs/nodes.md) when links should be non-owning and logical
cycles or explicit node deletion are part of the domain.

The transparent wrapper forwards the exact handle encoding, contract, bounds and
reference traversal. It adds no framing. Its private field is accessible only
inside Inventory. Parents may store, copy, move or omit the handle; ordinary
parent code cannot read or mutate Inventory's record. Do not add `Deref`, a raw
handle getter, or public arbitrary edit callbacks to the service.

To also store that opaque handle as a native collection value, give the wrapper
`#[repr(C)]` and derive `Retained` alongside `Clone, Copy, Persistent`. Its private
`ModuleRef` supplies the complete child contract and owning edge; this does not
expose child fields or change the parent/service boundary. The child's own fields
may still mix native retained and encoded stable collections.

`inner` is Rust's opaque-handle boundary, not a nullable memory shell. There is no
extra allocation or cleanup operation for the wrapper. To detach a child, remove
its saved handle from the parent collection or clear an optional parent field.
The Store retires it when no persistent attachment remains at scope finalization.

This is Rust module encapsulation, not a sandbox against code deliberately using
trusted raw Store APIs or unsafe Rust. Constructors, codecs and custom collection
implementations are trusted infrastructure. `Bound::create` explicitly supplies
such construction access; application operations should otherwise use typed
collection views and public service methods.

## Construct the persistent root

The root is another versioned module. Its complete `Memory` derives
`Persistent, MemoryContract` and declares `actor_memory!(Memory)` for installation.
For example:

```rust,ignore
// root/memory/v1.rs
use crate::inventory::memory::v1 as inventory;
use crate::settings::memory::v1 as settings;

#[derive(Persistent, MemoryContract)]
pub struct Memory {
    pub(in crate::root) inventory: inventory::MemoryHandle,
    pub(in crate::root) settings: settings::MemoryHandle,
}
cdk_rsx_store::actor_memory!(Memory);

pub fn new(
    tx: &mut impl StoreWrite,
    name: BoundedString<64>,
    banner: BoundedString<80>,
) -> Result<Memory> {
    Ok(Memory {
        inventory: inventory::new(tx, Storage::Retained)?,
        settings: settings::new(tx, Storage::Stable, name, banner)?,
    })
}
```

See the complete
[Shop root](ver1/canisters/shop/src/root/memory/v1.rs). Child modules may also own
other child handles, and maps may store many handles of the same child type.
Both retained and stable allocations belong to one Store. A child's constructor
selects placement; later construction through that child's bound memory restores
its saved placement. Existing resources retain their own placement.

## Choose a collection representation

For direct retained data, put `retained::Map<Id, Entity>`,
`retained::HashMap<Id, Entity>` or `retained::Vec<Entity>` in the module memory.
`Entity` can use `#[repr(C)] #[derive(Clone, Copy, Retained)]`; it needs no codec.
Native slots can include typed owning collection or child-module handles.
For records with Option, enums or bounded dynamic fields, derive `Native` and
use `retained::Cell<T>`; keep hot metadata separate from immutable large payloads.
These remain ordinary fields in the same module memory, under the same root.
For encoded stable data, use
`stable::Map<Id, Event>` (or stable HashMap/Deque); `Event` uses `Persistent`.
Both constructors are `new(tx)` and select their own backing, so one module can
mix them without changing its opaque handle or service wiring.

Encoded collections on retained backing are deprecated. New application work
uses native retained collections or encoded stable collections. Native variable-size values and owning child handles have passed a dedicated
[actual IC lifecycle qualification](rrt/research/qualification/native-safety-ic.json).
Application throughput qualification is separate; missing operations must not be
worked around by choosing encoded retained collections.
After existing consumers are converted, the encoded-on-retained construction
path and its placement options will be removed entirely, without compatibility
support. A native collection is a different representation, not an encoded
collection with its storage flag changed. Earlier native measurements do not
qualify the newer owning-value implementation.
Normal field access stays `self.memory.entities()?.get(&id)`. For many operations
in one synchronous loop, native `with_reader`/`with_writer` callbacks reuse one
admission. End them before another service call or an await.

The [direct retained guide](ver1/docs/retained.md) explains eligible types,
segments, lifetime and changed-layout upgrades. Unchanged handles are adopted;
changed ordered Map values can use `cx.rebuild_retained_map(...)` through
`retained::UpgradeRetained`. The successor owns that conversion just as it owns
ordinary child upgrades. Root remains attachments and wiring only.
For encoded stable maps, `stable::UpgradeStable` provides
`rebuild_stable_map[_with]` and `rebuild_stable_hash_map[_with]`, preserving the
typed stable handle through the ordinary bounded conversion engine.

## Bind services once after installation or upgrade

The root marker lives on `pub mod memory;` in `root/mod.rs`. Its `bind` function
receives the installed root handle and an owned-record borrow, and constructs
transient services after the persistent graph is ready:

```rust,ignore
#[cdk_rsx::root(bindings = Root, bind = Root::bind)]
pub mod memory;

#[derive(cdk_rsx_store::Bindings)]
pub struct Root {
    pub inventory: Rc<Inventory>,
    pub checkout: Checkout,
}
impl Root {
    fn bind(_: Module<Mem::Memory>, saved: &Mem::Memory) -> Result<Self> {
        let inventory = Rc::new(Inventory::bind(saved.inventory));
        Ok(Self {
            checkout: Checkout::bind(inventory.clone()),
            inventory,
        })
    }
}
```

Root exposes only generated service accessors; it has no handwritten `RootView`
business methods or forwarding helpers. Declare a stateful service like this:

```rust,ignore
use cdk_rsx_store::binding::Memory;

#[derive(cdk_rsx_store::Bindings)]
pub struct Inventory {
    memory: Memory<Mem::InventoryRoot>,
}
```

`Bindings` generates `Inventory::bind(memory: Mem::MemoryHandle)` and an
owner-private generated memory view in `InventoryView`. The record type appears
in the ordinary field type. Do not write a constructor just to unwrap
`memory.inner`: generated code unwraps the opaque attachment inside its owner's
module and stores the identity in the transient `Memory<T>` wrapper. Neither
construction nor creating a scoped view reads storage or holds a borrow guard.

Each memory module pairs its complete state type with `MemoryHandle`. For
`Memory<Mem::InventoryRoot>`, the derive uses `Mem::MemoryHandle`; Rust verifies
that its `inner` is a `ModuleRef<Mem::InventoryRoot>`. Write a qualified concrete
state path and the wrapper as `Memory<...>` or `cdk_rsx_store::binding::Memory<...>`.
Use a module alias such as `Mem`, not aliases hiding the wrapper or the state
module: procedural derives inspect syntax, not Rust's resolved type aliases.
The crate-root `cdk_rsx_store::Memory` name is the low-level backend trait;
application services import the typed wrapper from `binding::Memory`.

For a service with dependencies, the generated constructor takes every field in
declaration order, including `Rc` services and `#[binding(value)]` configuration.
One private `Memory<T>` field opts into this constructor. Plain `Bindings` without it
leaves construction to the application, so Root keeps its dependency wiring.
The memory field must be private; expose operations through service methods.
`Memory<T>` is transient and has no persistent codec; parent attachments continue
to use the child's opaque `MemoryHandle`.

`Inventory::bind` stores its own memory identity, not a parent/root reference.
Checkout receives the existing `Rc<Inventory>`. It can call Inventory's public
operations without knowing where Inventory's memory is attached. `Bindings`
generates lightweight `RootView`, `InventoryView`, etc.; borrowing these views
does not rebuild services or clone their dependency graph. Dependency visibility
is preserved in generated accessors. `#[binding(value)]` exposes a borrowed transient
configuration/dependency value instead of another bound view.

The optional `init = |tx, (args,): (InitArgs,)| ...` adapts a synchronous Wire
argument tuple into the selected constructor. The optional `runtime = || {...}`
restores timer registrations after binding. Both run only at installation or
upgrade, not on each method. Without `bindings` the generated API lends the
root's typed memory view directly; the application examples use services.

## Write ordinary operations

```rust,ignore
#[cdk_rsx::update(guard = cdk_rsx::guards::controller)]
fn purchase(id: u64, quantity: u32) -> u64 {
    root::with(|app| app.checkout().purchase(id, quantity))
}

#[cdk_rsx::query]
fn listing(id: u64) -> Option<api::Listing> {
    root::read(|app| Ok(app.inventory().listing(id)?.map(api::Listing::from)))
}
```

Service view implementations use `A: Access` for reads and `A: MutAccess` for
writes. The private `self.memory` field supplies scoped memory access:

```rust,ignore
impl<A: MutAccess> InventoryView<'_, A> {
    pub fn set_featured(&self, id: u64, featured: bool) -> Result<()> {
        self.memory.listings()?.edit(&id, |listing| {
            listing.featured = featured;
            Ok(())
        })?.ok_or(Error::NotFound)
    }
}
```

`MemoryContract` generates owner-visible field getters and `set_<field>` methods.
Collection getters return scoped collection views; scalar/record getters return
owned values. For example, a Settings service can replace a bounded banner with
`self.memory.set_banner(BoundedString::new(banner)?)`. Setters require `MutAccess`
and preserve the field's visibility; they do not expose child state to parents.

The build computes offsets for fixed fields, including fixed fields in records
that also contain variable data. A getter checks the installed object
identity/layout and exposes only its field range: retained memory lends those
bytes, while stable memory copies them. A cold stable read of a fixed object may
combine its allocation header and a bounded prefix ending at the field into one
private copy. A fixed field setter writes its slot and publishes the resource
revision. When that field contains durable
references, the setter compares its old and new reference multiplicities,
retains new edges before publication and releases removed edges afterward.
References in other fields remain counted. Reading a collection field obtains
its current handle, so replacement is visible immediately.

Small bounded strings/bytes (bounds up to 256 bytes) have fixed slots containing
a length and reserved data. A mixed record has a fixed prefix containing its
fixed fields and descriptors for variable fields, followed by packed canonical
variable data in the same allocation. A scalar beside a large description
therefore remains directly accessible. Variable-field getters and setters still
use full-object decoding/repacking; replacing a longer value can grow the
allocation while preserving the module identity. Use Blob or collection handles
when large payloads need independent identity or mutation. `get()` and `edit()`
remain available for intentional whole-record work. A custom collection supplies
`binding::MemoryField` to join this authoring model; there is no closed list of
recognized collection names. The physical representation is an explicit Store
ABI. Encoded objects use their codec layout; direct retained elements use an
explicit `repr(C)` layout covered by the compiled native ABI contract.

For explicit bounded cleanup, call generated `root::reclaim(budget)` from an
update endpoint outside `root::with`. It returns `work_units` and `pending` after
the maintenance scope finalizes; continue in later calls while `pending` is true.
Budget zero reports status. Native hosts use `actor.reclaim(&mut store, budget)`.
Do not put owner-wide cleanup forwarding methods on business modules. The
low-level in-scope `reclaim_step` count is not a completion result.

Ordered maps expose fallible Rust iterators and separate allocated pages:

```rust,ignore
let listings = self.memory.listings()?;
let page = listings.iter_from(Bound::Included(&start))?
    .take(25)
    .collect::<Result<Vec<_>>>()?;
let keys = listings.keys_rev()?.take(10).collect::<Result<Vec<_>>>()?;
```

`range(lower, upper)` is lazy; `read_page(lower, upper, limit)` allocates a bounded
page. Streams implement `Iterator<Item = Result<T>>` and expose `try_next()` for
`Result<Option<T>>` loops. They support ordinary `take`, `map` and `try_fold`;
after the first error or exhaustion they remain finished. `keys()` and an entry
cursor's `try_next_key()` advance without requesting payload bytes. An entry cursor may
prefetch up to 4 KiB from its current leaf into an owned buffer; `get` and
`read_page` retain exact selected-value reads. Cursor steps release their
short Store borrow before returning, so unrelated services may run between
update steps. Update cursors check the map revision before using cached data;
mutation of the same map invalidates them. Query cursors reuse admission because
their immutable scope excludes Store mutation. Neither form is a persistent
snapshot. The cursor cannot escape the root scope or cross `await`. For pagination,
carry an owned last key and seek with `Bound::Excluded(&last)` in a fresh scope.
That starts a new traversal of the current map, with no snapshot guarantee.
Deque, HistoryRing, AppendLog and NodeStore expose the same fallible iterator
pattern while preserving their own position/ID semantics. See the
[collection guide](ver1/docs/collections.md) for operations and bounded bulk work.

The module addresses its own memory identity directly. There are no Root
`read_inventory`/`update_inventory` forwarding closures and no Store arguments
in public business methods. Collections can be cached in startup services when
their identity will remain fixed for that service lifetime; rebuild the binding
when replacing such a collection. Reading a field from module memory each time
instead observes collection replacement immediately.

Collection operations release their short Store borrow before returning. Calling
another service between operations is fine. Do not call bound memory operations
inside a mutation callback such as `edit`, `upsert`, `retain` or `filter_map`:
it holds the exclusive execution borrow to prevent stale snapshot writeback.
Pure edit rejection leaves the stored value unchanged. Scoped read-helper
callbacks run between short reads; they may call other services but changing
their source collection invalidates continued traversal.
A `create` callback may use the supplied raw writer for nested constructors, but
must not reenter another bound operation. `get()` returns an owned snapshot;
mutating or dropping that snapshot does not automatically save it.

Copying a collection handle aliases its identity. Explicit `copied` or transform
methods allocate new structures; attach their returned handles before the same
root write scope ends. Nested child handles retain shared identities. Whole
constructors and transforms process their complete input; use bounded clear/retain
passes and finite iterator inputs for application-sized work. These helpers add
neither a persistent guard nor a local transaction layer.

Enforce domain count/size limits and expected business rejections before writes.
A persistence failure traps immediately. The generated accessor also traps a
propagated `Err`; IC rollback restores the whole execution across both arenas.
Store has no undo journal. Native `Actor::update` returns domain errors normally;
it does not undo earlier successful writes. Native recovery tests supply their
own IC-like snapshot boundary.

Queries cannot invoke view methods requiring `MutAccess`: this fails compilation.
The SDK additionally rejects acquiring a write scope from query execution,
including guards and query task cleanup. Views cannot escape their access closure
or be returned inside a future. End the scope before `await`; carry owned data
through the call and acquire a fresh scope in the callback. Ordinary service
instances, Rust heap values, futures and timers are transient.

## Attach, move and remove children

All service operations within **one `root::with` closure** share one write frame,
its caches and deferred disposal candidates. A module may create a child, use
it before attachment, return its opaque handle and attach it later in that scope.
A parent may remove a handle from one field/map entry and reattach it elsewhere
within the scope. [Branches](ver1/canisters/shop/src/branches/mod.rs) owns the map of child
attachments and its operations. Its [tests](ver1/canisters/shop/src/branches/tests.rs)
exercise use before attachment and movement; ordinary creation leaves an empty
inventory. The root attaches only the Branches memory handle.

When the scope ends, candidates with no remaining persistent reference retire.
A local handle or an `Rc` to a service does not pin persistent data. Multiple
saved references keep a shared child alive until the last reference disappears.
Physical descendant reclamation is bounded and may finish in later updates; do
not assume immediate revocation of every captured descendant handle. There is no
manual recursive free and no general Rust heap garbage collector.

Separate `root::with` closures are separate finalization boundaries, even within
one IC message. Keep a create/move/attach sequence together. Do not use a nested
root scope when one service calls another; inject the other service and call its
view. Dynamic children bind on demand without scanning all children at startup.

## Upgrade root V1 to V2

Each successor owns its conversion from the frozen predecessor. The parent pins
exact child versions and delegates through each child's opaque API:

```rust,ignore
// root/memory/v2.rs
cdk_rsx_store::actor_memory!(Memory, from super::v1::Memory => upgrade);
fn upgrade(cx: &mut UpgradeContext<'_>, old: &super::v1::Memory) -> Result<Memory> {
    Ok(Memory {
        inventory: inventory_v2::upgrade(cx, old.inventory)?,
        settings: old.settings,
        // Additional target fields are initialized here.
    })
}

// inventory/memory/v2.rs
pub fn upgrade(cx: &mut UpgradeContext<'_>, old: v1::MemoryHandle) -> Result<MemoryHandle> {
    Ok(MemoryHandle { inner: cx.upgrade_module(old.inner, upgrade_state)? })
}
```

### Each module upgrades its own memory

A converter reads only its own frozen source record, values and collections.
It must not read an ancestor, sibling or unrelated module's memory, call those
modules' services or selectors, or depend on their already-converted state.
Sibling conversion order must not carry application information.

When its own state contains child memory handles, the parent adopts unchanged
handles or passes each changed handle to that child's public upgrade function.
It may traverse its own child directory to do this, but must not inspect child
records itself. Each child follows the same rule for its descendants, at every
depth. The actor root follows this rule too: it converts its own attachments and
fields and delegates child conversion.

Shared `UpgradeContext` identity, alias and allocation bookkeeping belongs to the
SDK; it does not authorize application reads across module boundaries. Opaque
handles preserve record privacy. The remaining conversion-locality requirement
is an authoring convention, not an extra runtime tracking or validation layer.

Import `cdk_rsx_collections::UpgradeCollections` in a converter that uses the
standard collection helpers. Inside `upgrade_state`, use
`cx.rebuild_map`/`rebuild_map_with` to convert values,
`cx.convert_cell` for changed cells and `cx.create`/`create_in` for new descendants.
Copy unchanged handles. Omit removed fields. The engine preserves matching
aliases, placement and adopted payload identity, then reclaims obsolete state.
See [Inventory V2](ver1/canisters/shop/src/inventory/memory/v2.rs) and
[Root V2](ver1/canisters/shop/src/root/memory/v2.rs) for the complete conversion.

Keep conversion deterministic, bounded and free of calls, clocks, randomness
and global mutation: declarations can replay while the engine traverses nested
work. Tracked constructors run once and may mutate only their own new resources.
Fresh V2 installs call V2's constructor directly. `memory/mod.rs` selects V2;
normal apps need no `revision-two` feature. Examples use it only to build both
executables for upgrade qualification.

Changed names, types, bounds, codec/object-layout behavior or meanings require
version review. The saved root identity includes the compiled object layout and
recursive representation contracts, not only the canonical value encoding.
Encoded structural field reordering is stable; direct retained `repr(C)` field
reordering can change the native ABI and requires conversion. A changed key ordering may require an
index rebuild even if encoded bytes match. Child contract changes propagate to
parent contracts: advance affected versions and compose conversion explicitly.
Opaque wrappers do not hide those changes. Arbitrary collection conversion is
not inferred; specialized indexes may require an explicit lower-level plan.
The physical native collection contract includes its element ABI and segment/node
geometry. Semantic `Ord`, equality or hash changes still need explicit review and
reindexing; a native layout signature does not inspect function behavior.

## Installation and validation

The generated lifecycle code records one actor root and its recursive contract.
An upgrade accepts the current contract or the exact compiled predecessor. An
unexpected saved signature is rejected. It never silently reformats missing or
incompatible state, discovers hot plugins or executes a historical chain.
Physical platform and Store format guards run before their memory is adopted.
The fixed bootstrap guard precedes runtime reset and Rust startup; Store's
explicit allocator format precedes allocator metadata and typed-root access.
Library representation changes must update their explicit format version where
compiled layout facts alone do not describe the new interpretation.
Conversion and cleanup finish synchronously within IC installation. IC time
slicing may suspend execution across rounds, but queued updates cannot observe
partial conversion. Queries may observe the previous snapshot. Failure restores
the previous executable and both arenas. Total instruction, memory and per-item
limits still apply; time slicing does not make upgrades unbounded.

The complete graph requires `wasm_memory_persistence = keep`, including when most
payloads are stable: its root and allocation metadata are retained. SDK management
types select this mode. Stop/drain callbacks and async tasks before upgrade;
generated hooks enforce quiescence. Transient services are rebuilt from the
activated root after conversion, before ordinary business calls resume.

Use the pinned compiler and checked final wasm64 artifact. The SDK and bundled
builders support only `wasm64-unknown-unknown`; there is no target-selection
option. KEEP checks the saved platform geometry and memory contracts before
opening the retained graph.

Run the checks:

```sh
source ver1/tools/env.sh
cargo test --manifest-path ver1/Cargo.toml --workspace --all-features
python3 ver1/tools/check-codec-contracts.py
python3 ver1/tools/check-wasm-contracts.py
bash ver1/tools/run-examples.sh
```

Native tests use generated `root::create/open` and `Actor::read/update`. PocketIC
checks the actual endpoints, bindings, upgrades and rollback. The SDK generates
Wire JSON from typed endpoints and embeds it in Wasm metadata. No application
pre/post hooks, raw exports or architecture cfgs are needed.

Examples: [Quickstart](ver1/canisters/quickstart/README.md),
[Shop](ver1/canisters/shop/README.md), [World](ver1/canisters/world/README.md),
[Workflow](ver1/canisters/workflow/README.md). `memory-demo` and the native benchmark
crate are low-level kernel qualification tools, not ordinary application templates.

This is an unreleased prototype. Remove superseded APIs instead of preserving
legacy adapters. Frozen versions remain only for an intentional supported
upgrade or a current schema dependency.
