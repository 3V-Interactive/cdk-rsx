# Memory and module conventions

This guide describes Store and its two engines: Nyxus for persistent heap and
Hylix for stable memory. The former `Persistent`,
`MemoryContract`, `Bindings`, `actor_memory!` and encoded-object APIs were removed;
do not mix their historical examples with this implementation.

## Folder ownership

Every stateful owner has its own memory folder, including the actor root:

```text
src/
  root/
    mod.rs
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

A version declares owner-private `Data`, accounted `Children` when needed, and
one opaque marker:

```rust,ignore
#[cdk_rsx_store::memory(owner = crate::inventory)]
pub struct Memory;
```

The attribute generates `ModuleMemory`, the owner-private `KEY`, the actual cell
ABI and the version's source contract. Add `children = Children` for attachments,
`data = ()` for a root without fields, or `hylix` for a Hylix record. Nyxus is
the default engine. Each declaration selects one engine for its complete Data
record; a module may own several private memories using different engines.
The default source is the declaration file. Additional comparator, codec, drop
or configuration inputs belong in `sources` and `dependencies`; the attribute
does not prove arbitrary semantic equivalence or infer active cfg choices.
Identity defaults to module path plus marker name, including the version module.
Generic markers support type/const parameters and require nonempty explicit
semantic `dependencies`; their private key is `Memory::<T, N>::KEY`. This checks
that inputs were declared, not that an arbitrary dependency closure is complete.

Consumers use the selected marker; parent owners never import a child's Data to
edit it. Rust `pub(in crate::inventory)` makes records available within that
module subtree; a module is not a separate Cargo crate.

Nyxus data derives `cdk_rsx_engine_nyxus::NyxusData`, also reexported in
`cdk_rsx_collections::nyxus`. Owned dynamic fields use its retained types:

```rust,ignore
#[repr(C)]
#[derive(cdk_rsx_collections::nyxus::NyxusData)]
pub struct Data {
    pub(in crate::inventory) items: cdk_rsx_collections::nyxus::Map<u64, Item>,
    pub(in crate::inventory) name: cdk_rsx_collections::nyxus::String,
}
```

Ordinary std String/Vec/Box/Rc use transient Global allocation. Moving their
headers into retained Data does not make their buffers durable. Convert owned
input into admitted retained carriers before saving it. Collection encoding for
Wire messages is separate from native memory representation.

## Root and services

Root creates attachments and wires dependencies. Business methods belong in
modules. Declare a service beside its business methods:

```rust,ignore
use memory::current as Mem;
#[cdk_rsx::service(memory = Mem, view = InventoryView)]
pub struct Inventory;
```

This generates the private `binding::Memory<Mem::Memory>`, owner-local
`bind(reference)`, `view(access)` and `InventoryView`. Bind once from `ModuleRef`;
give other services its public interface or transient Rc. A composition service
lists its actual dependencies as fields marked `#[service]`; their generated
borrowed accessors reuse the caller's scope without cloning Rc or opening a frame.
An existing library service with an authored generic view can instead mark its
inherent impl with `#[cdk_rsx::service_view(view = View<'a, A, T>)]`. This emits
only the static Service bridge and preserves its constructors, fields and bounds.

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
    state = App,
    init = install,
    restore = reopen,
    arguments = InitArgs
)]
pub mod memory;
```

`App` declares its actual `Actor<Mem::Memory>` field with
`#[cdk_rsx::service(actor = actor)]`. The root generates APP storage, `save(app)`,
endpoint-facing `root::read/with` and its teardown inventory. Private install and
restore functions construct/open the actor and save the bound App. Domain
quiescence and shutdown use optional `check`/`shutdown` callbacks; extra registered
transient roots use `transients = [CACHE]`. Async applications must supply their
business/transport policy. Store-frame quiescence alone does not drain workflows.
Generated hooks handle SDK executor/timer teardown and the clean marker. The SDK
owns the default transient allocator; apps declare neither a global allocator
nor public pre/post hooks.

The actor service's static certificate supplies its actual root memory type.
The root attribute compiles its complete catalog, including allocator/private
headers, Store directory, owning module closure and kernel/Collections policies.
The generated SDK root also includes `wire::WIRE_POLICY`. Libraries retaining
interpreted Wire bytes declare it in their own memory dependencies, so manual
root composition cannot lose that codec contract. The policy pins local codec
sources, qualified serializer versions and selected target/configuration at
build time; ordinary calls do not hash or revalidate those sources.
Consumer DTOs and custom serializer semantics still need explicit owner/peer
contracts; the core codec policy cannot discover those application inputs.
Custom interpretation dependencies use `policies = [digest, ...]`, or live with
their owner memory contract. Declare an accepted frozen predecessor with
`previous = [memory::v1::Memory]`. Its catalog is compiled with the same policy
set; changing those policies is not silently accepted. No ordinary application
`admission.rs` or second handwritten module-type list is needed.

Admission runs without allocation after fresh static replay and before any saved
native pointer is opened. Only the current catalog or exact declared predecessor
is accepted; unknown signatures never cause formatting. Generated wrappers
require admission before either callback and publish the target only after the
callback succeeds with App installed. Use the canonical builder: raw Cargo Wasm
lacks the startup guard.

## Hylix records

Hylix modules use the same root, opaque attachments, private keys and actor
frames. `#[cdk_rsx_store::memory(owner = crate::inventory, hylix)]` generates
the native `Record<Data>` marker and the Hylix module contract. Services select
the existing facade with `binding = cdk_rsx_store::hylix::binding` on the service
attribute.
Engine choice belongs to each Memory declaration and its complete Data record.
One service can own several private memories with different engines and attach
that composite beneath any parent module, at any depth. Children remain opaque and every
ownership path reaches the actor root. This is the intended composition boundary;
per-field engine selectors inside one record are unnecessary.
The [Hylix probe](../../../ver1/canisters/hylix-probe) demonstrates exact construction,
conversion and restoration. This adapter retains small kernel descriptors;
domain records and stable collections live behind stable64 offsets.

Hylix data derives `cdk_rsx_engine_hylix::Codec` and `HylixValue`. Use fixed scalar
fields and `cdk_rsx_collections::hylix` carriers. One actor frame decodes each
accessed module record once. Guards borrow that transient current value under
the existing whole-module borrow. Successful frame finalization publishes each
remaining dirty record once into the coherent arena buffers, then flushes dirty
segment spans. Read-only frames do not publish. Collection row `Edit` guards
still publish on Drop into arena buffers. The decoded module workspace is
discarded at frame end; only bounded clean byte segments may remain cached.
Stable bytes own every committed record. Never interpret guard references as
stable-memory pointers or hold them across await.
Named-struct `Codec` derives also expose `Data::FIELDS` typed field spans with
the original field visibility. `memory.field(Data::FIELDS.metrics).write()`
borrows that field of the current frame value, while holding the same whole
module borrow. Chain `field(...)` for a nested record or compose tokens with
`then(...)`. Both encoded and current native offsets are emitted by the exact
codec derive. Enums do not expose unconditional field spans. A projected writer
still requires explicit retirement/transfer when replacing an owning field;
it does not infer whether a collection's descriptor changed. Record retirement
and conversion consume and invalidate the current buffered value before freeing
the record allocation. Forgotten module or collection writers reject before
final publication. Returned errors retain ordinary write-scope finalization;
the IC supplies trap rollback, with no local undo journal.

Ownership transfers are explicit in this experimental API. Insert consumes an
owner; remove/pop returns it. Move it into another durable owner or call
`hylix::retire`; use `hylix::replace` to dispose a displaced field. Ordinary
Drop is inert and does not reclaim stable allocations. Shared owners have no
ordinary Clone: a cloneable `SharedSnapshot` cannot be persisted, while `share()`
creates an additional counted owner. Raw Codec operations are trusted storage
infrastructure, never a decoder for client-supplied persistent handles.

`hylix::Cell<T>` owns a unique mutable record. For shared mutable state, use
`hylix::SharedCell<T>` rather than a shared wrapper around Cell.
It packs the counted owners and T's codec in one allocation; payload guards
still decode on access and edits publish on Drop. Use `share()` for a durable
edge and `snapshot()` for a borrowed view; final retirement rejects live guards.

`hylix::ownership::scope` provides branded temporary owners for construction,
remove/pop, field take/replace and explicit sharing. An unused `Owned` retires its
actual edge; insertion/field replacement transfers it. It cannot be encoded,
cloned or escape the lexical scope. A forgotten owner fails frame finalization,
letting the IC roll back rather than silently publishing a leak. This helper
does not infer ownership of arbitrary decoded snapshots or add durable metadata.

Named rows can derive `hylix::OwnedRecord` alongside `Codec` and `HylixValue`.
It generates nonpersistable `RowFields<'scope>`, `Row::split_owned` and
`Row::from_owned_fields`. V2 code destructures old field owners, moves unchanged
children, constructs added fields and lets discarded fields retire. Original
field visibility is preserved. The derive requires the zero-runtime fieldwise
ownership proof emitted by derived struct `HylixValue`; a custom aliasing
contract cannot acquire these safe transfers accidentally. See the
[named conversion test](../../../ver1/crates/cdk-rsx-collections/tests/hylix_named.rs).

For key/count-preserving map conversion, `hylix::transform::values` consumes
source rows in order, frees exhausted source nodes and writes balanced target
nodes once. Scratch is bounded by source/target tree spines, rather than map
size. Filtering/key changes use the general pop/insert transform and retain its
O(n log n) cost. Ordering changes require rebuilding. Temporary space still
depends on target value growth and allocation geometry; reuse is not a universal
constant-space guarantee for all migrations.

Do not hash only the native descriptor layout: include `HYLIX_POLICY`, stable
collection interpretation policy and each complete owner-local codec contract
in root admission. Opening the stable arena checks its expected fixed contract;
normal calls must not rescan records. The Hylix probe and RRts pass actual IC
rollback, drained KEEP and matched workload gates. Stable authoring and
performance remain experimental; see the [qualification report](../../experiments/2026-10-20-stable-runtime/README.md).

The arena supplies class-local slabs and a coherent bounded segment cache.
Defaults are 4-KiB segments, at most 256 cached segments (1 MiB of payload plus
metadata), with only clean entries retained across committed write frames.
Dirty resident keys are staged once in a bounded list; finalization visits that
list without scanning or writing clean cached segments.
Collections choose node/record geometry and decoded working rows.
`Storage::read_with` lends a pinned initialized segment slice for a range within
one segment; crossing ranges use transient scratch. Slices cannot escape.
`Storage` wrappers must forward `frame_begin`, `frame_finish` and `frame_discard`:
Store completes owner retirement and module publication before final dirty-span
flush. Ordinary returned errors still finalize; traps rely on IC rollback.
Queries may hit clean update buffers but discard all cache backing on exit,
without flushing. Provider/root teardown drops cache buffers before KEEP;
reopening must work from stable bytes alone. Buffering still pays heap/copy
charges and can flush gaps between sparse edits, so qualify complete executions.

The separate unsafe `Plain` native-record proof requires initialized,
padding-free, pointer-free bytes with a frozen physical/endianness contract.
It is not the Codec-backed RRts representation or a native stable Map API.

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
[upgrade review](../../experiments/2026-10-20-store-next/ic-upgrades.md) records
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

Hylix authoring remains experimental; pending-work upgrades remain unfinished.
Rooted catalogs compile the owning type closure rather than scanning saved
objects. Consult [status](ver1/docs/status.md) before choosing an application
pattern, and [the whitepaper](ver1/design/kernel.md) for the safety model.
