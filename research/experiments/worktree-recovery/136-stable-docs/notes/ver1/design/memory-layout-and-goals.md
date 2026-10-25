# Application memory organization and goals

We use what we learned from Motoko and its best practices to build a better Rust
Store. The goals are composable owner-private memory, explicit safe upgrades,
concise application code and native speed. Source-level contracts and generated
lifecycle code should carry static verification; normal calls should touch only
their working state.

One root owns a tree of module memories. Each owner has `memory/mod.rs` selecting
its `vN.rs` contract. A contract separates ordinary retained Data from opaque
Children attachments. Parent modules compose ownership and upgrades, without
editing child state. The root contains construction and dependency wiring;
business operations belong to modules.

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

Native retained storage remains the qualified workload implementation. The new
stable fixed-record adapter shares its module tree and scoped services; a stable
module stores a tiny native record descriptor while its domain data uses stable
bytes. One actor frame reuses each accessed module's decoded value and publishes
each remaining dirty record once at finalization; collection row edits retain
their own publication on Drop. Stable bytes remain authoritative between frames.
Kernel directory/attachments are still retained. Stable collections and
RRts pass native behavior tests, actual IC lifecycle gates and the matched
Heavy16 workload. Their performance and explicit lifetime handling remain
experimental; the stable baseline is substantially slower than retained RRT.
The stable arena stays simple: allocation/reuse and byte access belong to it;
collection-specific layouts, chunk sizes and buffering belong to collections.
Reading into a buffer also accesses and dirties heap memory. Avoiding redundant
decoding and copies matters alongside page placement; a universal arena cache is
not part of the selected design.
The old encoded-object engine and derives
are removed rather than kept as a second authoring model. The public type is Store.
Independent collections use Memory's retained allocator and complete ABI recipes;
the Store has no dependency on their algorithms.

See [conventions](../../convention.md) for current folder/API patterns,
[locality](automatic-locality.md) for placement, and [the whitepaper](kernel.md)
for implementation, qualification and remaining limits.
