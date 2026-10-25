# Applications built on Store

Each example is a separate canister crate, with its own Candid interface, domain
operations, versioned root and tests. Build and exercise all four with
`./tools/run-examples.sh`.
The build generates each app's `.did` from typed Rust declarations and embeds it
as public `candid:service` Wasm metadata;
interface discovery needs no application method. All four apps declare typed
`#[query]` / `#[update]` functions directly in `src/lib.rs`; no raw exports,
manual Candid transport, manual Store reopening or architecture wrappers appear
in their endpoints.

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
initializer adapts Candid arguments to the version's constructor. Shop uses
`(args,): (crate::api::InitArgs,)`; transport types stay outside frozen contracts.

```rust,ignore
// root/memory/v1.rs
#[derive(Persistent, MemoryContract)]
pub struct Memory { pub players: Map<u64, u32> }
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

A Candid method borrows startup-bound services. Their direct memory identities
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
it does not access the Inventory record. Every child exports an opaque memory
handle, and each frozen parent pins the exact child version.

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

`cdk-rsx-candid` consumes native-only endpoint and root-constructor descriptors.
`root::candid()` describes precisely that package's compiled endpoints, rejecting
duplicate method names. The build uses the same revision features for host
metadata and Wasm and checks final method names/modes against the generated
service. DTOs must have target-independent definitions; custom codecs/manual
replies must honor their declared Candid types.

The controlled nightly build denies `must_not_suspend`, catching common advanced
Store leases across await. Scoped `root::read`/`root::with` remains the normal API;
the lint is not a complete effect system and the runtime call guard remains.
