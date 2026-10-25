# Applications built on Store

Each example is a separate canister crate, with its own Wire interface, domain
operations, versioned root and tests. Build and exercise all four with
`./tools/run-examples.sh`.
The build generates each app's `.wire.json` from typed Rust declarations and embeds it
as public `cdk-rsx:wire` Wasm metadata;
interface discovery needs no application method. All four apps declare typed
`#[query]` / `#[update]` functions directly in `src/lib.rs`; no raw exports,
manual Wire transport, manual Store reopening or architecture wrappers appear
in their endpoints.

Use existing Rust PocketIC or pic-js clients for application tests. The
[testing guide](testing.md) shows typed Wire calls with shared API records and
the public allocation/capacity diagnostics.

| App | Composition | Upgrade example |
| --- | --- | --- |
| [Quickstart](../canisters/quickstart/src/root/mod.rs) | Root owns a retained scores Map | Same-contract binary replacement |
| [Shop](../canisters/shop/src/root/mod.rs) | Root attaches Inventory, Branches, Settings and Pricing | Root V1 → V2 with nested map and Cell conversions |
| [Workflow](../canisters/workflow/src/root/mod.rs) | Root owns a stable workflow child with nested execution state | Same-contract binary replacement |
| [World](../canisters/world/src/root/mod.rs) | Opaque retained child owns entity Cells and a retained R-tree | Same-contract binary replacement |

## Mark the actor root

The root is selected explicitly, not inferred from a field or type name:

```rust,ignore
// root/mod.rs
#[cdk_rsx::root(bindings = crate::scores::Scores,
    bind = |_, saved| Ok(crate::scores::Scores::bind(saved.players)))]
pub mod memory;
```

This generates installation, a pre-upgrade drain guard, post-upgrade and allocator integration. The
initializer adapts Wire arguments to the version's constructor. Shop uses
`(args,): (crate::api::InitArgs,)`; transport types stay outside frozen contracts.

```rust,ignore
// root/memory/v1.rs
#[derive(Persistent, MemoryContract)]
pub struct Memory { pub(in crate::root) players: Map<u64, u32> }
cdk_rsx_store::actor_memory!(Memory);
pub fn new(tx: &mut impl StoreWrite) -> Result<Memory> {
    Ok(Memory { players: Map::new(tx)? })
}
```

`root/memory/mod.rs` selects `current`. A successor declares
`actor_memory!(Memory, from v1::Memory => upgrade)`. Root and child memory records
derive `Persistent, MemoryContract`; children export ordinary typed converters. They can be fields,
ModuleRefs or map values. Constructors create instances without registering
names or choosing numeric slots.

## Business operations

A Wire method borrows startup-bound services. Their direct memory identities
are independent of attachment paths in the root:

```rust,ignore
#[cdk_rsx::update(guard = cdk_rsx::guards::controller)]
fn put(player: u64, score: u32) {
    root::with(|app| app.put(player, score));
}
```

Quickstart enforces a 4,096-key admission bound. Each service method uses a typed
collection view and releases its short memory borrow before returning. Queries
use `root::read` and cannot invoke write view methods. Both scopes return owned
values and cannot escape into a future.

## Bind a domain API once

The root marker selects `bindings = Root, bind = Root::bind`. That function
constructs transient services from the installed memory and injects dependencies.
`Bindings` generates lightweight views of the same services for every execution.
Shop's Checkout receives the existing `Rc<Inventory>` and calls its public methods;
it does not access the Inventory record. Versioned child modules export opaque
memory handles, and each frozen parent pins the exact child version. Quickstart
uses a direct root-owned Map bound privately into its small Scores service.

The [compiled composition recipe](../tests/recipes/directory/mod.rs) combines a
directory of opaque children with one shared `Rc<Policy>` dependency. Its
[startup binding](../tests/recipes/root/mod.rs) constructs the policy once; each
dynamic child receives that same dependency. `Bindings` generates `bind` arguments
in field order. A `#[binding(value)] policy` field is read with `self.policy()`,
which returns a borrowed value; an ordinary injected service field instead
returns that service's scoped view. Both accessors are methods.

```rust,ignore
let handle = self.memory.children()?.get(&id)?.ok_or(Error::NotFound)?;
let counter = Counter::bind(handle, self.policy().clone());
let view = self.memory.service(&counter);
view.value()
```

Name a dynamic service when its borrowed view is used across statements. Its
construction reads no storage and does not retain persistent memory. The recipe's
[native harness](../crates/cdk-rsx-collections/tests/authoring_recipes.rs) uses the
existing Store `Actor` APIs; in a canister the root marker supplies lifecycle and
execution access as shown above.

```rust,ignore
#[cdk_rsx::update(guard = cdk_rsx::guards::controller)]
fn reserve(id: u64, count: u32) {
    root::with(|app| app.inventory().reserve(id, count));
}
```

All service calls in one update scope share the write frame. New children and
detached children can be attached before scope finalization. Transient service
references do not pin persistent storage; only saved references do. Descendant
reclamation continues in bounded work. See [conventions](../../convention.md).

The shared guard runs before argument decoding. Domain errors propagate with
`?` inside the closure; the SDK traps and rolls back failed storage operations.
Queries return owned API values. World converts its spatial records and cursors
in `api.rs`, keeping transport mapping out of the collection implementation.

The SDK macros own IC-only compilation. Native tests exercise ordinary domain
functions; endpoint bodies are checked by wasm64 compilation and PocketIC. An
optional synchronous `runtime = || { ... }` closure in the root marker restores
transient registrations after installation, as the async fixture demonstrates.
Native tests use `root::create/open` and `Actor::read/update`. Put root lifecycle
composition tests under `root/tests.rs`, as [Shop does](../canisters/shop/src/root/tests.rs);
the generated lifecycle implementation module is private to root. Business and
child ownership tests stay under their owning module.

## Root V2 composes child upgrades

Shop's V2 conversion lives in [root/memory/v2.rs](../canisters/shop/src/root/memory/v2.rs):

```rust,ignore
cdk_rsx_store::actor_memory!(Memory, from v1::Memory => upgrade);
fn upgrade(cx: &mut UpgradeContext<'_>, old: &v1::Memory) -> Result<Memory> {
    Ok(Memory {
        inventory: inventory::upgrade(cx, old.inventory)?,
        branches: branches::upgrade(cx, old.branches)?,
        settings: old.settings,
        pricing: cx.create_in(Storage::Stable, |tx| pricing::new(tx, Storage::Stable))?,
    })
}
```

Branches V2 converts its directory and delegates child conversion to Inventory;
root never traverses that map. Inventory V2 rebuilds its listing map and converts stock Cells, preserving
unchanged Blob handles. The library preserves shared aliases and owns traversal,
publication and old-graph cleanup. Converters are deterministic and bounded;
the internal engine may replay declarations while traversing nested structures.

The compiled recipe's [Directory V1](../tests/recipes/directory/memory/v1.rs) pins
Counter V1 and [Directory V2](../tests/recipes/directory/memory/v2.rs) pins V2.
Directory converts only its own child map with
`cx.rebuild_map_with(old.children, counter::upgrade)`; the
[Counter converter](../tests/recipes/counter/memory/v2.rs) reads only Counter's
frozen source fields. This rule applies at every nested level: converters do not
read parent, sibling or unrelated memory/services or depend on sibling conversion
order. Startup dependency injection happens after conversion. The
[composition test](../tests/recipes/root/tests.rs) checks conversion, shared child
aliases and injected admission policy without exposing either child's record.

The generated hook finishes the entire conversion during installation. IC time
slicing can suspend it across rounds; queued replicated calls wait for completion.
Errors trap the whole installation and preserve the old executable and memory.
There is no public migration loop, source-file manifest or maintenance status.
Fresh V2 installs call V2's constructor. Same-version upgrades open the saved
root. The finite whole-install instruction and memory limits still apply.

## What persists

All ordinary actor memory is attached to its designated root. One kernel routes
retained and stable resources, records their references and rejects independent
owners. Omitted old fields become reclaimable when the old root is released;
shared children survive through adopted references. This is counted graph
ownership, not a general tracing collector for the native Rust heap.

The host uses a controlled wasm64 startup profile. Both arenas require paired
keep-memory upgrades: stable payloads depend on retained kernel metadata.
The separate `async-probe` fixture qualifies cdk-rsx callbacks, cleanup, timer
restoration and the upgrade drain gate. Ordinary apps use the same runtime.

[Memory conventions](memory-conventions.md) explains frozen source ownership;
[verification](verification.md) separates ordinary app tests from IC time-slicing
and rollback fixtures.

## Typed interfaces and compiler diagnostics

[`tools/build-app.py`](../tools/build-app.py) generates an app-specific native
descriptor runner from the selected Cargo library and root module.
`root::wire_interface()` describes that package's public typed endpoints, rejecting
duplicate method names. Raw controlled methods emit a separate inventory;
private raw constructors have no public constructor declaration. The build uses
the same revision features for host metadata and Wasm, and checks final
names/modes against the public service/raw inventory union. DTOs must have
target-independent definitions; manual replies must honor their declared Wire types and limits. Public typed
endpoints use one codec; explicit raw methods own other protocols. See the
[Wire guide](wire.md) for public payloads and internal frames.
The [build guide](../BUILDING.md) documents independent manifests, revision
features, isolated outputs and the prepared Wasm/KEEP workflow. The ordinary
example build wrapper uses the same app builder.
The separate-workspace [counter fixture](../tests/fixtures/standalone-app/README.md)
exercises package/library name differences and feature-selected interfaces.
The [recursive Folder fixture](../tests/fixtures/recursive-folders/README.md)
shows nested opaque modules, moves, shared documents and composed V1-to-V2
conversion. These fixtures have their own [qualification](verification.md),
separate from the four ordinary example apps.

The controlled nightly build denies `must_not_suspend`, catching common advanced
Store leases across await. Scoped `root::read`/`root::with` remains the normal API;
the lint is not a complete effect system and the runtime call guard remains.
