# Application memory organization and goals

We use what we learned from Motoko and its best practices to build a better Rust
Store. The goals are composable owner-private memory, explicit safe upgrades,
concise application code and native speed. Source-level contracts and generated
lifecycle code should carry static verification; normal calls should touch only
their working state.

One root owns a tree of module memories. Each owner has `memory/mod.rs` selecting
its `vN.rs` contract. A contract separates owner-private Data from opaque
Children attachments. Parent modules compose ownership and upgrades, without
editing child state. The root contains construction and dependency wiring;
business operations belong to modules.

## Engines and the memory boundary

An **engine** supplies a data representation, allocation and access/persistence
rules. **Nyxus**, the persistent heap engine, uses native retained values and
collections. **Hylix**, the stable engine, uses encoded records and offset-backed
collections over IC stable memory. Both engines are implemented. RRT targets
Nyxus for its primary execution state. RRts runs that demanding workload through
Hylix to improve its implementation. Large business tables and archives are
intended Hylix uses; RRts is an optimization vehicle for that engine.

The engine choice belongs to each `Memory` declaration and its
complete Data record. The [memory macro](../../../../../ver1/crates/cdk-rsx-store-derive/src/lib.rs)
defaults to Nyxus native Data; `memory(..., hylix)` selects `hylix::Record<Data>`.
This is not a restriction to one
engine per Rust module or service: one owner can declare multiple private memory
markers, attach their memories through typed `ChildSlot`/`ChildMap` fields, and
access both engines in the same actor Scope. An attached Hylix provider supplies
the shared stable context; choosing a Hylix child does not change its parent's
engine. Services keep each memory's owner key and binding private.
Such a composite module can itself attach beneath any parent, at any depth:
`root → game → economy → {active: Nyxus memory, archive: Hylix memory}`.
Only the ownership path must reach the actor root; mixed engines introduce no
special root-attachment rule.

This is the intended granularity. A service can combine fast active state and
large stable tables through separate attached memories, keeping each part's
ownership, access and upgrade contract explicit. Per-collection engine selectors
inside one Data record are unnecessary for that composition and are not a
required feature. Field projections operate within their memory's chosen engine.

## Ownership, services and upgrades

Transient service dependencies form a different graph. Services bind to their
own memory identity once and can receive another service's public interface.
They do not know their root path. A service privately stores
`binding::Memory<OwnerMemory>`; the `service` attribute generates that binding,
borrowed view and projections from the actual dependency fields. Scoped views
reuse one actor frame and use ordinary native collection operations.
Read capabilities cannot write; guards cannot cross `await` or escape the frame.

Owning `ChildSlot`/`ChildMap` attachments and move-only Detached tickets express
create/move/remove. Service Rc and ModuleRef do not keep detached state alive.
There is one persistent owner per module; service sharing is unrestricted by
that tree. Ordinary native values use Rust ownership rather than per-entry Store
retain/release accounting.

Each owner converts only its own memory, delegates changed children, and moves
unchanged native collections without rebuilding their records. A compiled
physical/semantic catalog rejects an executable that cannot interpret the saved
image. A frozen `memory` declaration generates its private key and certificates;
the rooted catalog compiles all reachable owning module types. Generated root
hooks hide pre/post startup and can generate the APP teardown inventory from the
actual actor service. Extra transient roots and custom semantic inputs remain
explicit. Reducing boilerplate must preserve the underlying static proof.

Nyxus remains the primary workload engine. Hylix shares its module tree and
scoped services; a Hylix
module stores a tiny native record descriptor while its domain data uses stable
bytes. One actor frame reuses each accessed module's decoded value and publishes
each remaining dirty record once at finalization; collection row edits retain
their own publication on Drop. Stable bytes remain authoritative between frames.
Kernel directory/attachments are still retained. Stable collections and
RRts pass native behavior tests, actual IC lifecycle gates and the matched
Heavy16 workload. Their performance and explicit lifetime handling remain
experimental; the stable baseline is substantially slower than retained RRT.
The stable arena owns class-local allocation/reuse and bounded coherent byte
buffering. Its default cache holds 256 4-KiB segments; only clean bytes survive
committed frames, and losing the cache cannot lose committed state. Collections
choose their layouts, access spans and decoded working rows. Shared mutable
records use SharedCell's single allocation for the owner count and encoded
payload, with explicit sharing and guarded access. Reading into a buffer also
accesses and dirties heap memory. Avoiding redundant decoding and copies matters
alongside page placement; complete instructions and latency decide the policy.
The old encoded-object engine and derives
are removed rather than kept as a second authoring model. The public type is Store.
Independent Nyxus collections use its explicit allocator and complete ABI recipes;
the Store has no dependency on their algorithms.

See [conventions](../../convention.md) for current folder/API patterns,
[locality](automatic-locality.md) for placement, and [the whitepaper](kernel.md)
for implementation, qualification and remaining limits.
