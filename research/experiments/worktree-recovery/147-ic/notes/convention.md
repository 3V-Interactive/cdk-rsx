# Memory and module conventions

This guide describes the selected native Store. The former `Persistent`,
`MemoryContract`, `Bindings`, `actor_memory!` and encoded-object APIs were removed;
do not mix their historical examples with this implementation.

## Folder ownership

Every stateful owner has its own memory folder, including the actor root:

```text
src/
  root/
    mod.rs
    admission.rs
    memory/{mod.rs,v1.rs,v2.rs}
  inventory/
    mod.rs
    memory/{mod.rs,v1.rs,v2.rs}
  branches/
    mod.rs
    memory/{mod.rs,v1.rs}
```

`memory/mod.rs` selects the current version and exposes only the owner's intended
construction/conversion surface. V2 imports frozen V1 when it demonstrates a
supported upgrade. We are designing an unreleased prototype: do not create
migrations or compatibility readers for abandoned SDK formats.

Frozen parent Children pin exact child `vN` markers and semantic contracts.
Keep `current` aliases for active service consumers; changing a selector must not
silently retarget a frozen predecessor's types.

A complete version declares owner-private `Data`, accounted `Children`, its
`ModuleMemory` marker, private `MemoryKey`, semantic contract and physical ABI.
Consumers use the selected marker; parent owners never import a child's Data to
edit it. Rust `pub(in crate::inventory)` makes records available within that
module subtree; a module is not a separate Cargo crate.

Native data derives `cdk_rsx_memory::RetainedData` (also reexported by Collections).
Owned dynamic fields use retained types, for example:

```rust,ignore
#[repr(C)]
#[derive(cdk_rsx_collections::RetainedData)]
pub struct Data {
    pub(in crate::inventory) items: cdk_rsx_collections::Map<u64, Item>,
    pub(in crate::inventory) name: cdk_rsx_collections::String,
}
```

Ordinary std String/Vec/Box/Rc use transient Global allocation. Moving their
headers into retained Data does not make their buffers durable. Convert owned
input into admitted retained carriers before saving it. Collection encoding for
Wire messages is separate from native memory representation.

## Root and services

Root creates attachments and wires dependencies. Business methods belong in
modules. A service privately stores `binding::Memory<Mem::Memory>` and lends a
`MemoryView` through its view method. Bind once from `ModuleRef` and the owner's
private key; give other services its public interface or transient Rc.

The service can operate on its own memory wherever it is attached. Public
business methods do not take a Store argument or traverse parent/root forwarding
closures. One outer `Actor::read` or `Actor::with` supplies the frame shared by all
service calls in that execution scope.

```rust,ignore
impl<A: Access> InventoryView<'_, A> {
    pub fn price(&self, id: u64) -> Result<Option<u64>> {
        Ok(self.memory.read()?.items.get(&id).map(|item| item.price))
    }
}
impl InventoryView<'_, Scope<'_>> {
    pub fn set_price(&self, id: u64, price: u64) -> Result<()> {
        if let Some(item) = self.memory.write()?.items.get_mut(&id) {
            item.price = price;
        }
        Ok(())
    }
}
```

The concrete SDK examples show exact lifetimes and imports. Guarded access uses
ordinary container operations; it has no per-element codec or Store revision
publication. Release mutable data guards before callbacks or another service
that may access the same memory. Read scopes cannot write. Neither scopes, views
nor borrowed values may escape or cross `await`; carry owned DTOs and reacquire a
fresh scope in the continuation.

## Children and moves

Declare static attachments using `ChildSlot<ChildMemory>` and dynamic attachments
using `ChildMap<Key,ChildMemory>` inside `module_children!`. They are owning
containers, separate from owner Data. A parent can create, attach, move or remove
a child without reading its fields. `ModuleRef` and service Rc are nonowning.

Creation and taking an attachment return move-only `Detached` tickets. Attach
within the same write scope to retain the child; an unconsumed ticket retires it
at scope finalization. Keep a take/use/reattach sequence in one scope. There is
one persistent owner per module, even if many transient services use it.

## Checked startup

Mark the root memory module:

```rust,ignore
#[cdk_rsx::root(
    init = install,
    restore = reopen,
    check = drained,
    shutdown = clear,
    arguments = InitArgs
)]
pub mod memory;
```

These private functions construct/open the actor, check application quiescence,
clear registered transient services and restore them. Generated hooks handle SDK
executor/timer teardown and the clean marker. The SDK owns the default transient
allocator; apps do not declare a global allocator or handwritten public pre/post
hooks.

The root's private admission module declares the complete compiled catalog:
allocator/private headers, Store directory, every module cell, selected semantic
versions and all three canonical policy hashes (`ALLOCATOR_POLICY`,
`COLLECTIONS_POLICY`, `MODULE_POLICY`). Opaque child IDs do not automatically tell
reflection which concrete cells exist. Follow a current example rather than
copying an old experiment's private-path source hashes.

Admission runs without allocation after fresh static replay and before any saved
native pointer is opened. Accept only the current catalog or the exact supported
predecessor; never silently format on an unknown signature. Publish the target
catalog after successful construction/conversion/binding. Use the canonical
builder: raw Cargo Wasm lacks the startup guard.

## Experimental stable records

Stable modules use the same root, opaque attachments, private keys and actor
frames. Their native `ModuleMemory::Data` is
`cdk_rsx_store::stable::Record<StableData>`; their stable contract also implements
`stable::ModuleMemory`. Services bind through `stable::binding::Memory`.
The [stable probe](ver1/canisters/stable-probe/) demonstrates exact construction,
conversion and restoration. This adapter retains small kernel descriptors;
domain records and stable collections live behind stable64 offsets.

Stable data derives `cdk_rsx_stable::Codec` and `StableValue`. Use fixed scalar
fields and `cdk_rsx_collections::stable` carriers. Decoded read guards are
transient snapshots; edit guards publish their fixed record on Drop. Never
interpret their references as stable-memory pointers or hold them across await.

Ownership transfers are explicit in this experimental API. Insert consumes an
owner; remove/pop returns it. Move it into another durable owner or call
`stable::retire`; use `stable::replace` to dispose a displaced field. Ordinary
Drop is inert and does not reclaim stable allocations. Shared owners have no
ordinary Clone: a cloneable `SharedSnapshot` cannot be persisted, while `share()`
creates an additional counted owner. Raw Codec operations are trusted storage
infrastructure, never a decoder for client-supplied persistent handles.

Do not hash only the native descriptor layout: include `STABLE_POLICY`, stable
collection interpretation policy and each complete owner-local codec contract
in root admission. Opening the stable arena checks its expected fixed contract;
normal calls must not rescan records. The stable probe and RRts pass actual IC
rollback, drained KEEP and matched workload gates. Stable authoring and
performance remain experimental; see the [qualification report](research/experiments/2026-10-20-stable-runtime/README.md).

## Owner-local upgrades

Each successor version owns conversion from its supported predecessor. Root
conversion handles root fields and delegates children to their owner's converter.
Each converter reads only its own source Data/collections and passes opaque
children onward. It must not read ancestor, sibling or unrelated state, services
or selectors, or depend on sibling conversion order. This applies at every depth.

`Upgrade::convert` consumes source Data and lends child-conversion access. Move
unchanged native collections into the successor without rebuilding them. Transform
changed values explicitly; rebuild indexes when their ordering/hash semantics
change. Do not infer semantic compatibility from equal physical layouts.

Conversion is synchronous and deterministic, without calls, clocks or unrelated
global writes. The IC supplies rollback and installation time slicing under total
limits; no queued update sees an intermediate root. The default lifecycle requires
all logical and transport work to drain before upgrade. Native RRT has an explicit
opt-in boundary for unchanged local Ready/Waiting/Joining work: a complete declared
source contract accompanies the graph identity, all physical calls and addressed
transport drain, every registered pending engine validates, and restoration checks
the saved state before arming timers. Uncertain tasks and external waits are
excluded even with physical count zero. The dedicated
[upgrade review](research/experiments/2026-10-20-store-next/ic-upgrades.md) records
qualification; applications and RRts do not opt in automatically. Timed-out tasks
with live remote handlers are not drained. Compiler admission remains pinned.

Register every transient root needed for old-code teardown. Arbitrary Rust
statics, futures and pointers do not survive as valid application objects merely
because KEEP preserves bytes. Rebuild services after conversion.

## Build and qualification

Use the pinned compiler from `source ver1/tools/env.sh`, locked offline metadata,
checksum freshness and the source-built standard library. `ver1/tools/build-app.py`
builds fresh typed Wire descriptors and prepares checked wasm64 artifacts.
`rrt/tools` contains the RRT builder and actual IC lifecycle/workload checks.

Native tests cover domain logic, ownership and compile-time rejection. Changed
startup/layout code also needs actual wasm64 install, KEEP and trap rollback
checks. Benchmark performance on matched whole executions, including page charges
and drained maintenance, rather than transferring old results to a new artifact.

Stable authoring remains experimental; pending-work upgrades and automatic
catalog generation are unfinished. Consult [status](ver1/docs/status.md) before choosing an application
pattern, and [the whitepaper](ver1/design/kernel.md) for the safety model.
