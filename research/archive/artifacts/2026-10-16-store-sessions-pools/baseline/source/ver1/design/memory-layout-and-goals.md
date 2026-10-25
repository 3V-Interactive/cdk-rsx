# Application memory layout and goals

This document records the application structure we want cdk-rsx to make natural:
one persistent actor root, modules that own their memory, transient services that
receive that memory, and short scopes for using those services. It describes code
organization and ownership. Physical placement and allocator behavior belong in
[automatic-locality.md](automatic-locality.md); the complete machinery is specified
in [kernel.md](kernel.md). [convention.md](../../convention.md) is the authoring guide.

## What we want to achieve

We want to use what we have learned from Motoko and its best practices to build
an even better memory store in Rust. Rust's type system, ownership model, code
generation and control over data layout give us opportunities to improve
performance, safety, upgrades and developer experience. Familiar patterns are
starting points: we should refine or replace them when a better design serves
these goals.

The current application model constructs memory, attaches it beneath one root,
passes it to module instances and shares those instances through public APIs.
Modules should work without knowing where their memory is attached. The structure
should remain understandable when modules are nested, shared, created dynamically
or upgraded.

The goals are:

- **Clear ownership.** A module owns its state and operations. A parent attaches
  its memory and composes upgrades; ordinary parent code cannot edit child state.
- **Concise declarations.** The meaningful type appears in the field type:
  `memory: Memory<Mem::SettingsRoot>`. Binding and scope plumbing are generated.
- **Direct module access.** Business methods operate on their own memory without
  a Store argument, a path through Root, or forwarding closures on every ancestor.
- **Composable behavior.** Services can receive other services and call their
  public methods. Persistent ownership does not dictate the dependency graph.
- **Explicit, local upgrades.** Each owner defines its complete versioned record
  and conversion. One root conversion composes the work and publishes the result.
- **Lean execution.** Source-determined checks happen during the build. Generated
  memory binding and scoped views add no storage reads or heap allocations; operations do work
  proportional to the state they access, without scanning unrelated modules.
- **Room to improve.** Macros, code generation and SDK/compiler integration are
  available tools. This is an unreleased prototype: remove superseded APIs instead
  of maintaining compatibility with abandoned designs.

## The folder layout

Each canister is its own Cargo package. Modules inside it have Rust privacy
boundaries; they do not need to be separate crates. A representative layout is:

```text
shop/
  Cargo.toml
  src/
    lib.rs                      typed canister endpoints
    api.rs                      transport values, where useful
    root/
      mod.rs                    root marker and startup dependency wiring
      memory/
        mod.rs                  selects the current root version
        v1.rs                   root attachments and constructor
        v2.rs                   next root and its conversion from V1
    settings/
      mod.rs                    Settings and its public operations
      memory/
        mod.rs                  selects the current Settings version
        v1.rs                   complete Settings state and opaque handle
    inventory/
      mod.rs                    Inventory and its public operations
      memory/
        mod.rs
        v1.rs
        v2.rs                   changed inventory state and V1 conversion
    branches/
      mod.rs                    creates, moves and removes child inventories
      memory/
        mod.rs
        v1.rs                   map of opaque Inventory handles
        v2.rs                   conversion of that directory's child memories
    checkout.rs                 behavior with an injected Inventory service
```

Add a new memory version when a deployed contract needs conversion. A successor
imports its predecessor and owns the conversion in `v2.rs`; there is no parallel
application `upgrade/` hierarchy. Ordinary code imports `memory::current as Mem`.
Frozen parent contracts import exact child versions. Changing one child does not
require every unrelated module to advance its own version.

`MemoryContract` derives the boundary revision from its `vN` module. `Persistent`
derives field identities and recursive contracts during the build. Ordinary app
declarations need no repeated family strings, numeric field tags or memory slots.

Root remains declarative: attachments, their construction/conversion, and startup
wiring. Business methods and dynamic child management belong in the owning module.
Fixture data and lifetime probes belong in tests. Constructors normally create
empty domain state plus actual application configuration.

## Two graphs, three kinds of value

Persistent ownership and transient dependencies are separate:

```text
Saved ownership graph                 Startup service graph

actor root                            Root
  inventory handle                      Inventory instance <--- Checkout
  settings handle                       Settings instance
  branches handle                       Branches instance
    inventories[id] -> child handle       binds a child Inventory when needed
```

Several saved references may share the same child, so ownership is a graph,
not necessarily a tree. Sharing a service instance through `Rc` is a different
relationship: it shares behavior and access to an identity, not a persistent pin.

| Form | Purpose | Lifetime |
|---|---|---|
| `Mem::MemoryHandle` | Opaque attachment stored in a parent field or collection | Persistent while attached beneath the actor root |
| `Memory<Mem::State>` | A service's typed memory identity | Transient; rebuilt from a saved handle at binding |
| Generated `SettingsView<'_, A>` | Access to that service inside a read/write scope | Cannot escape the access scope |

`Memory<T>` comes from `cdk_rsx_store::binding`; it is not the crate-root backend
trait also named `Memory`. The service wrapper has no persistent codec. Saved
parents continue to use the child's version-specific opaque handle.

## A module owns its memory

The complete state lives in the owner's memory version. For example, Settings
has a private record and an opaque public attachment:

```rust,ignore
// settings/memory/v1.rs — imports omitted
#[derive(Persistent, MemoryContract)]
pub(in crate::settings) struct SettingsRoot {
    pub(in crate::settings) name: BoundedString<64>,
    pub(in crate::settings) banner: BoundedString<80>,
}

#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {
    pub(in crate::settings) inner: ModuleRef<SettingsRoot>,
}
```

`pub(in crate::settings)` allows the Settings module and its descendants to use
the record. Root and sibling modules cannot access it. Plain private visibility
inside `memory::v1` would also exclude Settings' implementation in `settings/mod.rs`.
Both the struct and its fields need the intended visibility.

The transparent `inner` wrapper enforces this Rust boundary. It adds no stored
framing and is not a nullable Motoko memory shell. Parents can store, move or omit
the handle; they call Settings methods to change Settings data. Raw Store/codec
and constructor interfaces remain trusted infrastructure, not a sandbox against
unsafe or deliberately bypassing code in the same canister.

## Bind services, then lend scoped access

The service declaration states its memory type directly:

```rust,ignore
// settings/mod.rs
pub mod memory;
use cdk_rsx_store::binding::{Access, Memory, MutAccess};
use cdk_rsx_store::{Bindings, Result};
use cdk_rsx_store::codec::BoundedString;
use memory::current as Mem;

#[derive(Bindings)]
pub struct Settings {
    memory: Memory<Mem::SettingsRoot>,
}

impl<A: Access> SettingsView<'_, A> {
    pub fn banner(&self) -> Result<String> {
        Ok(self.memory.banner()?.into_string())
    }
}

impl<A: MutAccess> SettingsView<'_, A> {
    pub fn set_banner(&self, banner: &str) -> Result<()> {
        let banner = BoundedString::new(banner)?;
        self.memory.set_banner(banner)
    }
}
```

`Bindings` generates `Settings::bind(memory: Mem::MemoryHandle)`. It pairs the
qualified state path with the companion `MemoryHandle` in that same memory
module. Rust checks that the wrapped record is the declared type. No handwritten
unwrap constructor or memory-type attribute is needed. Write the explicit
`Memory<Mem::State>` shape; the derive does not resolve arbitrary aliases hiding it.

The startup service holds the identity. Its generated view receives a private
generated memory view with the current scope's capability. Binding and creating
the view do not decode state or hold a storage borrow. Generated methods such as
`self.memory.banner()?` and `self.memory.listings()?.get(&id)` access the
selected value or collection capability. Generated `set_banner(value)` replaces
that field without an application-authored edit closure. For a fully fixed object
layout, getters access the exact compiled byte range in either backing. Fixed
reference-free setters update only that slot and its resource revision. The
Store caches validated object identity and offsets within the access scope;
it does not retain Rust references into memory that may grow.

Small bounded strings/bytes reserve their declared capacity up to 256 bytes.
If any record field lacks a fixed representation, the whole record uses bounded
canonical encoding: projections scan its framing and stable memory copies that
record. Reference-bearing setters also use whole-record accounting, preserving
every attachment count. These are current implementation limits, not application
API differences. The extensible `MemoryField` trait lets new structures provide
their own scoped projection. Full-record `get` and `edit` remain for intentional
snapshot and mutation work. A returned record is an owned snapshot; editing or
dropping it does not save changes automatically.

After installation or conversion, root wiring constructs the ordinary service
graph once. For example, Root can share one `Rc<Inventory>` with Checkout while
also exposing Inventory directly. Dynamic children bind on demand; startup need
not visit every child in a large map. A module can move to another attachment
without its service methods learning a new path through the parent graph.

## One scope can use several modules

An endpoint can call several public service methods directly:

```rust,ignore
#[cdk_rsx::update(guard = cdk_rsx::guards::controller)]
fn update_shop_text(banner: String, currency: String) {
    root::with(|app| {
        app.settings().set_banner(&banner)?;
        app.pricing().set_currency(&currency)
    });
}
```

This illustrates Shop V2's service API. The existing Shop
[`add_to_main_and_branch`](../canisters/shop/src/lib.rs) endpoint demonstrates
two Inventory instances inserting in the same scope.

Queries use `root::read`; updates use `root::with`. All operations in that scope
share one execution frame and coherent access to both storage arenas. Queries
cannot call methods requiring `MutAccess`. Views cannot cross `await`; carry
owned values and acquire a fresh scope afterward. Pure `edit` callbacks hold
an exclusive borrow and must not reenter other scoped memory operations.

The IC supplies rollback when execution traps. Store has no journal or per-module
begin/commit protocol. The SDK traps errors propagated out of `root::with`;
catching an error and returning success is not an automatic rollback. Validate
ordinary business rejection before mutation where possible. Native tests that
need IC rollback behavior provide a test-host boundary explicitly.

## Attachments determine lifetime and upgrades

A module may create a child, bind it, use it and attach its opaque handle within
one `root::with` scope. It may take a saved child handle from one location and
reattach it elsewhere in that scope. Scope finalization retires candidates with
no remaining persistent references. Transient handles and service `Rc`s do not
keep them alive. Descendant physical reclamation is bounded and may finish in
later updates; removal does not promise immediate recursive deallocation.

Separate `root::with` calls have separate finalization boundaries, even within
one IC message. Keep creation/movement/attachment together. No general Rust heap
garbage collector, nullable inner shell or manual recursive wipe is required.

The root memory is the persistent counterpart of the Motoko actor body. A new
root version describes its target attachments, invokes changed children's
converters, retains unchanged handles and constructs new state. Children compose
further child conversions. The SDK hides pre/post-upgrade hooks and completes
the root conversion inside IC installation before ordinary updates resume.
Queries may observe the previous committed snapshot. IC time slicing can spread
installation across rounds within platform limits.
This is one installation boundary, not independently hot-upgraded modules.

Recursive value and object-layout contracts are generated at build time. The
installed root stores the object contract, checked at opening/upgrade boundaries.
This catches incompatible representations, including compiled field offsets; it cannot
infer semantic conversions or make an arbitrary handwritten converter correct.
Service objects and dependencies are reconstructed after conversion. Only state
attached beneath the persistent root belongs to the application's surviving graph.

## Performance goals and what remains open

The app structure should not force a collection algorithm or physical placement.
One Store supports retained wasm64 and stable memory; constructors choose module
placement while ordinary service APIs remain the same. Maps, cells, blobs, queues,
history and custom indexes such as R-trees use common memory machinery. Their
implementations control efficient representations and locality as described in
[automatic-locality.md](automatic-locality.md).

Our performance target is low instruction and metadata cost on real IC workloads,
eventually outperforming the useful mo:fast baselines. That is a goal, not a result
established by this authoring change. Binding avoids root traversal and service
reconstruction. Fixed-layout field access now avoids decoding neighboring fields;
variable records and reference-bearing replacement still have whole-record costs.
The common sequence engine also uses compact private links and unframed small
fixed slots while preserving indexed access and lifetime accounting. These changes
must be measured with the actual rooted applications and final IC artifacts;
this document does not claim a performance ratio. Broader fixed-prefix/variable-tail
layouts and private allocation pools remain future work. Further optimizations
must preserve privacy, replacement visibility and scope safety.

The current examples implement this organization. Build tests check private
handles, wrong state types, query mutation and escaping views. Native and PocketIC
tests cover shared services, nested upgrades, child movement and cross-module
rollback. Full Takt, Reactor and Rechain ports remain work to do.

Use these questions when reviewing future changes:

- Does Root stay limited to attachment/conversion composition and startup wiring?
- Can a module operate without knowing where its memory is attached?
- Can a parent compose children while only their public methods edit child state?
- Can two modules work within one scope without passing Store or forwarding
  through their ancestors?
- Are static errors rejected at build time, with runtime checks retained only
  for facts that depend on inputs or the actual saved state?
- Does startup avoid scanning dynamic child populations, and does normal access
  avoid unrelated state?
- Do examples remain concise and explicit about the types they use?

The intention is a small, understandable authoring model. Additional derives or
code generation are welcome when they remove repetition without hiding ownership,
upgrade boundaries or the cost of an operation.

## Scoped ordered traversal

Module methods can seek and consume a Map cursor through their generated memory
view without receiving a Store argument. Entry cursors decode values; key-only
steps avoid value reads. Each step releases its short borrow, allowing service
composition, while same-map mutation invalidates traversal. Cursors cannot leave
the root scope. Pagination carries an owned last key into a new scope and seeks
again; it does not preserve a historical snapshot.
