# Module memory and transient instances

Implementation update: this design is now implemented in `ver1` through
`binding::Actor`, `Bindings`, typed access views and transparent opaque handles.
All four apps and both RSX benchmark canisters use it. The proposal discussion
below records the rationale; the current contract is in
[convention.md](../../archive/docs/convention.md) and [the whitepaper](../../archive/docs/ver1/design/kernel.md).


Research date: 16 October 2026. This is a design investigation, not an implemented
API or a benchmark claim. The Motoko application and its neighboring libraries
were inspected read-only. Only this repository contains changes from this work.

The intended rule is simple: **the root determines persistent reachability;
passing a typed memory binding determines what a module instance can access.**
A module must not know whether its memory is a root field, a grandchild, or a
value in a parent's collection. Its dependencies on other module instances are
a separate, transient graph.

## What the Motoko application actually does

In `/srv/shared/dvf/ntn_pylon/src/pylon.mo`, the persistent actor begins at line
36. Actor fields hold memory shells; `transient let` declarations construct
instances with those shells and other instances. Examples include Chrono at
lines 49–50, Ledgers at 57–65, Core at 67–99, Swap at 101–105 and Exchange at
122–123. The aggregate VectorModules instance then receives existing module
instances at lines 149–163; Sys receives that aggregate at 166–172.

`src/modules/exchange/exchange.mo:37–44` accepts `xmem`, `core` and `swap`, and
binds `let mem = MU.access(xmem)`. Exchange does not accept the actor or a path
through its memory. At lines 303 onward it calls public Core and Swap methods;
line 368 calls `swap.Intent.commitPlan(plan)`. Memory attachment and behavioral
dependency injection are independent.

This also works for genuinely nested, dynamically created instances. In
`/srv/shared/dvf/devefi/src/ledgers/lib.mo:141–149`, Ledgers binds its own memory
and creates transient vectors of ledger and virtual-ledger instances. At
566–599 it creates a child's memory and instance, creates a virtual sibling
using that instance, stores their memories in `mem.ledgers`, and stores their
instances in the transient vectors. At 637–651 it reconstructs those instances
from persisted rows during initialization. The row owns both memory shells in
`ledgers/memory/v7.mo:16–28`. This concrete example uses a vector; Exchange's
Map of node records is a different pattern, not evidence of a Map of instances.

Dependencies can be narrow interfaces. Pylon passes `sys.delete` to PoolAdmin
as a function at `pylon.mo:423`; `pool_admin.mo:36–43` accepts it alongside Core
and Swap. Virtual Ledger's `ExpectedLedger` interface supports either ledger
implementation (`devefi/src/ledgers/virtual.mo:63`). There are callback back
edges too: Core installs callbacks on Ledgers (`core.mo:831`) and Virtual
installs callbacks on its underlying ledger (`virtual.mo:334`). A Rust design
must handle these ordinary calls without holding a whole-application mutable
borrow through them.

Do not copy every historical property of this application. Core and Sys share
the same memory, and Core exposes some mutable node state. Those are not an
argument for weakening current module API boundaries. Its historical chains of
memory conversions are also separate from the prototype's release conventions.

The Muck skill was consulted. The installed Muck executable cannot start because
its ELF interpreter names a missing Nix-store path. Findings above come from
direct source inspection, not a successful Muck analysis.

## What RSX implements today

The low-level storage identity is already suitable:

- [`ModuleRef<R>`](../../../ver1/crates/cdk-rsx-store/src/module/reference.rs) is a
  copyable typed resource identity. Persisting it in a record, Cell or Map
  retains the child. Its `read`, `get` and `update` do not require a parent path.
- A caller with the actor's owner-scoped `StoreRead` or `StoreWrite` can access
  that child directly. Its saved placement determines whether new allocations
  use retained or stable memory.
- Copying a handle into a transient Rust object does not add a persistent
  retaining edge. Root reachability still controls persistent lifetime.

The application facade does not use those capabilities properly. Shop's
[`Inventory`](../../../ver1/canisters/shop/src/inventory/mod.rs) stores `&Root`.
[`Root`](../../../ver1/canisters/shop/src/root/mod.rs) supplies `read_inventory` and
`update_inventory` closures that decode the root and then the child. The root
update compares before/after encodings even when only a descendant changes.
It avoids writing an unchanged root, but still performs unnecessary access.

The generated [`root` accessors](../../../ver1/crates/cdk-rsx-macros/src/root.rs)
reopen the Store, open the root and reconstruct the facade on every `read` or
`with` call. Initialization and upgrade discard their returned root binding;
the optional runtime-restoration hook receives no binding. Thus the existing
facade mechanism is not yet a persistent-lifetime-independent instance graph
constructed at startup.

Direct child access must preserve guarantees currently supplied by
[`Module::update`](../../../ver1/crates/cdk-rsx-store/src/module.rs): actor generation,
frozen state, correct Store and allocation owner, and bounded cleanup scheduling.
Simply replacing it with an unchecked `store.write(owner, ...)` helper would
omit some of those guarantees. Generation/phase checks can live at a shared
execution boundary without decoding all ancestors for every child operation.

Inline records require care. World's actor root embeds `World::Root` by value
in [`root/memory/v1.rs`](../../../ver1/canisters/world/src/root/memory/v1.rs). Copying
that decoded record is a snapshot, not a binding for its scalar fields. An
independently mutable module should have a `ModuleRef` identity. Inline fields
can remain value records, or later gain explicit generated field projections;
copying them must never silently look like persistent mutation.

## Recommended architecture

There are three different things, with separate lifetimes:

| Thing | Purpose | Lifetime |
| --- | --- | --- |
| Persistent memory graph | Data ownership, placement, schema and upgrades | Across calls and declared upgrades |
| Bound module/dependency graph | Typed memory identities, configuration and public service dependencies | Rebuilt after successful installation/upgrade |
| Execution access | Read or write authority, borrowed Store access and operation caches | One synchronous execution segment |

The binding graph contains identities and dependencies, not a cached mutable
copy of the persistent records, a saved `&mut Store`, or pointers into movable
serialized values. Constructor code receives each module's own memory binding.
Only composition code extracts those bindings from the root and wires services.

Illustrative authoring surface, not existing Rust APIs:

```rust
fn bind(mem: RootBindings) -> AppBindings {
    let inventory = Inventory::bind(mem.inventory);
    let orders = Orders::bind(mem.orders, inventory.clone());
    AppBindings { inventory, orders }
}
```

`Inventory` knows its own current memory contract. `Orders` knows its own
contract and Inventory's public interface. Neither imports the actor root type
or implements a route back through its parent. Cloning an instance reference
shares behavior and identity; it neither clones the stored map nor creates a
new persistent root. Callback back edges should use weak references or explicit
runtime handles where ordinary strong `Rc` references would form cycles.

For a collection-held child, the parent looks up the `ModuleRef`, then binds an
instance to that identity. The child's subsequent operations do not redo the
parent lookup. Moving the same identity to a different attachment does not
change the child's API. Huge dynamic collections should bind instances on
demand or in a bounded cache, rather than materializing the entire graph at
startup. Static top-level dependencies can be bound once.

### Execution access without Store arguments in business methods

Retain one SDK-owned Store lease for a synchronous execution segment. Supply
short, scoped access to its owner-bound read/write frame to all participating
services. A service-to-service call must not reopen the Store or hold an
exclusive Store borrow from the preceding storage operation.

The recommended static interface is a read-capable or write-capable view of
the already bound application, for example `App<ReadAccess<'call>>` and
`App<WriteAccess<'call>>`. Dependencies inherit the same capability. Mutating
methods exist only for write-capable views; querying one then fails at compile
time. Only the SDK can construct execution capabilities. A scoped lifetime
boundary, such as a higher-ranked callback, prevents views from escaping the
session. The type names are provisional. These views are lightweight references
to the cached bindings, not full reconstruction of all module instances.

Endpoint/module macros can hide mechanical view construction and execution
plumbing. Domain methods can then call `self.inventory.reserve(id, count)` and
operate on `self.memory` without receiving a `Store` argument. The implementation
still needs an access context; it is supplied by the SDK and carried by the
typed view. A globally available write-enabled singleton would lose this static
query boundary and is not an equivalent design.

This can be built with ordinary Rust types, scoped interior mutability and
proc-macro generation. A compiler or Wasm transform is not required just to
separate the two graphs. Arbitrary source effect inference is not assumed:
method access bounds or declarations must give the generator and Rust compiler
enough information to check read/write usage. Trusted low-level host APIs remain
outside the ordinary generated capability boundary.

### Short storage operations, ordinary nested calls

An access provider may use interior mutability, but borrowing a
`RefCell<Store>` for an entire business method would fail on normal nested
module calls. The borrow belongs to a storage primitive or explicit batch.
Release it before invoking another module, an arbitrary dependency callback,
or an await. A constrained edit callback is a separate case described below.
Holding the SDK's outer host lease is different: that lease can cover all
synchronous module calls, which share the same frame.

Keep frame metadata caches and deferred ownership work across those short
borrows. An initial implementation can put the unique `&mut Write` from one
outer `Store::write` in a session-local `RefCell`; each primitive temporarily
borrows that frame. Update reads must use that same Write's read interface:
an independent cached Read assumes immutability and would become stale. Queries
can use an immutable Read frame. Do not turn every scalar accessor into a new
Store open or a complete top-level `Store::write` scope. Existing collection
internals can continue to take explicit Store capabilities and batch their
work. This is an API/runtime refactor; a thin wrapper that repeatedly opens the
current API is insufficient.

A loaded record is an owned snapshot. If A reads it, calls B, and later writes
the snapshot back, B may have changed the same record. The preferred generated
accessors operate on fields or collection entries. Bounded edits must exclude
nested service access: an ordinary capturing Rust closure does not enforce this
at build time. Initially, retaining the exclusive frame borrow through the edit
can reject reentrant access safely; static exclusion requires a restricted
callback interface that cannot capture execution views, or additional compiler
tooling. Explicit snapshot replacement needs revision checking or another
documented conflict rule. Do not expose a fake persistent `&mut T`, keep it alive
through arbitrary calls and write it back later. Stable memory does not provide
ordinary Rust references to decoded records.

Small field operations need not require a new allocation per field. Generated
projections, codec layout support and independently allocated hot Cells can be
evaluated separately. First remove ancestor access and define sound mutation
semantics; then measure field/entry access against the same workloads.

### Lifecycle and lifetime rules

- Finish the root's construction/conversion before binding its transient
  services. Rebuild them after upgrade; do not preserve old service objects or
  old-type bindings. Keep current install/DTS and callback-drain rules.
- Binding an existing memory does not attach or retain it. Constructors and
  parent collections still publish persistent edges. Parent-owned replacement
  and disposal remain responsible for their graph changes.
- Check actual resource identity/incarnation and actor execution generation at
  their appropriate boundaries. Build-time contracts cannot prove that a
  dynamically deleted instance is still live.
- Removing one persistent edge is not necessarily disposal: another edge may
  retain the same object. Replacing a parent's child handle does not retarget
  previously bound instances. Define explicit service invalidation for logical
  deletion; do not claim resource generation checks detect every detach while
  a resource remains active or awaits disposal.
- A single shared frame must preserve the current safe interval for creating a
  child and returning it for attachment, or moving it between attachments.
  New resources and final-reference removals enter Write's pending-disposal set;
  every `Store::write` return currently finalizes that set. Thus separate write
  scopes per method would retire a newly returned unattached child or a child
  being moved. Finalize at the shared synchronous boundary, not when one short
  borrow ends. Existing remove/reattach coverage is in
  [`storage_scaling.rs`](../../../ver1/crates/cdk-rsx-store/tests/storage_scaling.rs).
- Separate a domain rejection from a storage failure. Ordinary business errors
  do not automatically roll back preceding successful work; storage failures
  trap and the IC rolls back the execution. This proposal introduces no journal.
- Release all memory borrows and execution views before await; reacquire access
  on continuation using stable identities. The current
  [`Call::perform`](../../../ver1/crates/cdk-rsx/src/call.rs) additionally requires
  the Store lease to be released before sending the request, including oneway
  calls. Preserve that boundary: finish the synchronous memory session before
  dispatch. Do not wrap an entire arbitrary async future poll in a Store lease
  or change the async executor to hide this issue.

## Work needed before calling this implemented

1. Add a supported direct module binding with actor identity/generation and
   placement checks, separate from its parent path.
2. Make lifecycle code construct and retain the transient dependency graph after
   installation/conversion; create typed execution views at entrypoints.
3. Add short-lived bound collection/Cell operations and a coherent shared frame,
   preserving cache reuse, deferred disposal and query restrictions.
4. Replace Shop's root forwarding closures and parent-bound Inventory. Add an
   actual dependency-injection example, including a child in a collection and
   a public method call from another service. Update other examples coherently.
5. Verify nested calls, shared dependencies, callback back edges, stale handle
   use, inline record semantics, detach/reattach, upgrade rebinding, query compile
   failures, trapping rollback and absence of access guards across await.
6. Measure the new access path separately from Map algorithm changes. Fewer
   ancestor decodes should remove work, but no performance multiplier is claimed.

Three read-only agents reviewed the Motoko composition, current RSX binding and
the Rust access design. The observations and proposal above keep implementation
facts separate. No Store, canister or whitepaper behavior was changed by this
investigation.

## Follow-up: opaque child memory handles

The parent should own an attachment without gaining the child's mutation API.
Use a public handle type with private contents, defined within the child module's
visibility boundary. Rust checks field privacy during compilation; public
structs can have private fields, and restricted visibility can grant the child
implementation and its memory versions access without exposing them to the
parent application. See the
[Rust Reference on visibility](https://doc.rust-lang.org/reference/visibility-and-privacy.html).

Schematic shape inside the child module:

```rust
pub struct MemoryHandle {
    inner: ModuleRef<State>,
}

struct State {
    // Child-owned maps, cells and other state.
}
```

Export construction, binding and version conversion. Do not export a raw
`inner`, `Deref<Target = ModuleRef<State>>`, arbitrary edit callback or mutable
field accessor on the opaque handle. The parent can persist, pass, replace or
remove the handle; domain changes use public methods of the bound child
instance. The private state must be defined in the child's visibility boundary,
not as a private item in the actor root (which Rust descendants can access).

For versioned memory, export exact-version handle contracts such as
`inventory::memory::v1::MemoryHandle` and `v2::MemoryHandle`. The child exports
`v2::upgrade(cx, previous_handle)` and privately calls the existing
`UpgradeContext::upgrade_module` on its underlying ModuleRef. The parent
composes that function without opening the child's state. Frozen parent
versions must pin the exact child handle version; a wrapper whose internal
type follows a live `memory::current` alias would silently change old contracts.

The private state still derives `Persistent, MemoryContract`. A containing
opaque handle can implement `Codec`/derive `Persistent`; the complete recursive
schema fingerprint still includes the child. Opacity hides field access, not
the compile-time contract used for upgrades. Today's Persistent derive supports
named-field wrappers, but not tuple structs or transparent codec forwarding.
A normal derived single-field wrapper adds record framing. A generated
transparent handle codec can avoid that extra encoding while preserving child
contract and reference visiting; `repr(transparent)` alone would not change the
serialized codec.

Privacy must be paired with the proposed capability surface. Today a parent
with broad same-owner StoreWrite access can use public Codec::visit_references
to discover resource IDs, then access low-level metadata and blocks. A private
newtype alone does not remove those capabilities. Ordinary bound services
should receive only their own typed memory access, opaque child attachments and
other services' public interfaces. Raw Store capabilities belong to trusted SDK,
codec and collection implementation code. Sealing a trait or using `impl Trait`
alone would not repair an exposed raw write capability.

Persistent attachment and local Rust ownership remain distinct:

1. Creating child memory makes it available for binding and publication during
   the shared synchronous execution scope.
2. Saving its opaque handle in a parent record or collection adds a persistent
   retaining occurrence. Merely constructing or cloning a transient instance
   does not do so.
3. Removing/replacing that saved occurrence detaches it. Dropping a local handle
   or editing a detached snapshot does not modify the persistent graph.
4. Moving it to another attachment before shared-scope finalization preserves
   it. This is why each service method must not create a separate write scope.
5. If no persistent retaining occurrences remain at finalization, the module
   is retired and its storage/descendants are reclaimed in bounded work.
   Another persistent alias keeps it alive. Omitting Rust Clone/Copy alone
   does not enforce unique persistent ownership; codecs can reconstruct aliases.

Current evidence: `create_resource` enables automatic disposal for resources
under an installed owner root; graph release defers zero-reference disposal;
`Store::write` finalizes the touched set. See
[`storage.rs`](../../../ver1/crates/cdk-rsx-store/src/storage.rs),
[`graph.rs`](../../../ver1/crates/cdk-rsx-store/src/storage/graph.rs), and the
remove/reattach test in
[`storage_scaling.rs`](../../../ver1/crates/cdk-rsx-store/tests/storage_scaling.rs).
The boundary is currently a Store write scope, not automatically an entire IC
message. The implemented shared service execution frame provides that boundary.

Do not promise immediate byte reclamation of a whole detached subtree. Its
outgoing references are released incrementally; descendants may remain active
until that work reaches them. Immediate revocation of every previously bound
descendant instance would require an additional lifetime policy. At minimum,
retired/reused module identities reject access and transient instance references
must not prevent eventual cleanup. A trap still restores the IC execution's
previous graph, including attachments removed during the failed call.

This follow-up was checked by a further read-only agent. Opaque application
handles and their generated binding surface are now implemented and qualified;
see the implementation update at the beginning of this document.
