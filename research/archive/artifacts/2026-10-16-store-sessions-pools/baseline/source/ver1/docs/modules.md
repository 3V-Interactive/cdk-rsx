# Modules, root contracts and explicit upgrades

This document describes trusted low-level module and migration APIs. Ordinary
applications use startup-bound opaque services; see [conventions](../../convention.md).

The actor declares its selected root once with `#[cdk_rsx::root]`.
The macro generates initialization, a pre-upgrade drain guard, post-upgrade and allocator integration.
Root V1 declares `actor_memory!(Memory)`; a successor declares
`actor_memory!(Memory, from v1::Memory => upgrade)`. Fresh installation constructs
the selected current root directly. An upgrade checks the saved predecessor
contract and runs the typed conversion to completion inside the generated
`canister_post_upgrade`. Shop has no public migration-maintenance phase.

```rust,ignore
// root/mod.rs
#[cdk_rsx::root]
pub mod memory;
```

`Codec::CONTRACT` is a 32-byte, domain-separated SHA-256 identity computed
during compilation. Derives and typed collection handles recursively incorporate
names, bounds, reference depth and child contracts; `ModuleRef` includes its
child revision. The 104-byte root catalog stores this identity beside compact
`SCHEMA` and explicit revision. Binding compares compiled constants with saved
bytes; no runtime schema hashing or object-graph scan occurs. This is a strong
digest, not mathematical collision freedom or proof of handwritten codec
correctness. Custom codecs, raw resource IDs and fixed library layouts remain
trusted declarations. Custom composites must propagate their child contracts.
Per-object framing and migration alias checks still use compact `u64 SCHEMA`.

The lower-level APIs below also support explicitly staged migration and raw
stores with named roots. Those policies are separate from the normal actor path.


`Module<Root>` attaches a persistent root to the kernel catalog. The preferred
application composition uses one attached actor root containing child
`ModuleRef` handles or inline memory records, `Cell`/`Map` handles and scalars
under that root's kernel owner.
Logical child modules do not each need a `Module`, catalog key or instance name.
Their constructors and operations receive the caller's existing transaction.

`Persistent` derives structural codecs and reference visitors. A complete memory
boundary also derives `MemoryContract` in its `memory/vN.rs`; this infers its
revision and validates its complete contract during compilation. Neither derive
registers state. `Module::create` attaches one fixed default root in the supplied
kernel, and `Module::open` reopens that attachment after validating its stored
revision and structural schema. No type-family string or numeric slot is needed.

In a canister, `canister_init` creates this attachment after formatting fresh
backing memory. Ordinary methods and `canister_post_upgrade` reopen it without
formatting. The name `root` in Rust source and fields such as `shop_name` are not
lookup keys. See the [actual canister entrypoints](../canisters/shop/src/lib.rs)
and [lifecycle walkthrough](examples.md#mark-the-actor-root).

## Child modules and storage placement

`ModuleRef<R>` is a typed, durable child handle, not another catalog attachment.
It stores the child's bounded memory record in its own resource, checking both
`R::VERSION` and its structural schema. It can appear in root fields, map values
or other records; copying it preserves an alias and persisting that alias creates
a counted retention edge.

```rust,ignore
let settings = ModuleRef::new_in(tx, Storage::Stable, |tx| Settings::new(tx))?;
settings.update(tx, |tx, memory| {
    memory.banner = BoundedString::new("Winter market")?;
    Ok(())
})?;
```

`new` inherits the current allocation scope; `new_in` explicitly chooses
`Storage::Retained` or `Storage::Stable`. The constructor's allocations inherit
that scope unless a nested constructor overrides it. `read` decodes the child
through an existing immutable store; `update` joins the parent's transaction
and scopes new allocations to the child's saved placement. It restores the
parent scope afterward. `get` returns a detached record: changing that value
alone does not persist changes. `resource()` and `storage(read)` support explicit
lifecycle and placement inspection.

`Module::create_in` chooses the outer root's placement. Opening reads saved
placement; source defaults never relocate existing resources. An inline child
record shares its containing allocation, while its collection handles can point
to resources in either arena. Independent placement of the child record itself
requires `ModuleRef` or another allocated wrapper. Resources in the same kernel
share reference accounting, IC execution rollback and bounded reclamation across
both arenas. Different owners and independent stores remain isolated.

`cx.upgrade_module(old_handle, child_converter)` builds a versioned replacement
child through the root migration context. It preserves the child's storage,
replays its declaration during resumable work and schedules the old child record
for retirement at cutover. `cx.rebuild_map` likewise preserves its source map's
storage. Adopted descendants remain pinned; omitted descendants retire when
their final pins disappear. No automatic relocation occurs. ModuleRef's codec includes the child revision as well as
its structural schema, so a semantic-only child revision also changes the typed
handle contract. The parent still explicitly pins the successor and composes its
conversion; there is no automatic migration.

The API also supports deliberately separate attached roots; kernel tests and the
IC backend qualification fixture exercise that option. Use
`create_named(store, "warehouse-west", initializer)` and
`open_named(store, "warehouse-west")` for explicit additional attachments.
Labels share one namespace per kernel, independent of the stored Rust type.
Thus two different types cannot each create a separate root with the same label.
Ordinary child instances in one actor root need no labels or catalog entries.
The empty label selects the default attachment; nonempty labels are case-sensitive
UTF-8 strings of at most 256 bytes. Keep an attachment's label stable across upgrades.

The kernel derives an internal owner key from the framed attachment label. The
hash is only a lookup index: the catalog persists and compares the complete label
on create/open binding. A hash collision returns
`InvalidInput("module identity hash collision")`, never another root. It fails
safely rather than attempting a collision-resolution chain. Bindings then read a
fixed 104-byte catalog header on hot operations; labels are not rescanned for each
lookup/update. Resource handles additionally carry the kernel namespace, so using
a binding with another kernel returns `WrongStore` before running its callback.
This is automatic identity, not 255 partition slots; resource-directory capacity
remains an independent implementation limit. Choose retained/stable placement
inside that kernel with `create_in` or `ModuleRef::new_in`; handles can connect
its two arenas.

Each logical module places its stored types and constructor in `memory/vN.rs` and
selects the current namespace in `memory/mod.rs`. The root has the same structure
inside its own `root/` directory. Ordinary code binds that root version:

```rust,ignore
use self::root::memory::current as Mem;
use cdk_rsx_store::module::Module;

let scores = Module::create(&mut store, |tx| Mem::new(tx))?;
scores.update(&mut store, |tx, root| root.players.put(tx, 42, 100))?;
let scores = Module::<Mem::Memory>::open(&store)?;
```

The complete
[quickstart](../canisters/quickstart/src/lib.rs) defines this
`Memory` root with `players: Map<u64, u32>`. A successor file owns its complete
representation and bounded conversion from its exact predecessor. The attached
root's successor declares its predecessor and converter through `actor_memory!`;
the generated hook drives bounded internal steps to completion during installation. See [versioned memory contracts](memory-conventions.md).
Changing the current alias does not change saved bytes or run a migration. Frozen
parent contracts import exact child versions, never a child's current alias.
Changing a child codec changes enclosing parent/typed-handle codecs; affected
parents need explicit conversions even when unchanged large handles are adopted.
A semantic-only inline child revision does not change that structural
fingerprint; `ModuleRef` does incorporate the child revision. In either case, pin
the exact successor in a new parent contract and advance the actor root's revision
explicitly. The library cannot infer meaning from a file or field path.

Creation is explicit and returns `AlreadyExists` if the selected attachment
already has a root, even when the new type differs; it never reruns the initializer.
Opening an absent attachment returns `NotFound`; a stored revision or fingerprint
that differs from the requested contract returns `SchemaMismatch`. Neither operation silently initializes replacement
state. A root binding captures its generation. Cutover or completed abort makes
old bindings stale, requiring an explicit reopen.

The root is a bounded, decoded snapshot, normally a small set of collection
handles and scalar configuration. `read` gives read authority and a borrowed root
snapshot; these borrows cannot escape the closure. Handles may be copied and
retained, but all accesses still require an authorized owner store. `update`
gives the trusted owning component a write capability, writes the resulting root
explicitly when its bounded encoding changes, and commits child writes and root
changes atomically. Child-only updates do not rewrite the module root. There is no
writeback from `Drop`.

A module is a memory boundary, not a business transaction dispatcher. A reducer
integration should keep `update` behind its private Rechain apply hook and expose
read-only selectors. This library does not implement Rechain dispatch or replace
IC async machinery. Raw `Store::write` and `StoreWrite` are trusted
maintenance interfaces; code holding them can bypass module-level freezing.
Do not expose those capabilities through application APIs.

## Typed upgrade plans

A destination version supplies a typed function that constructs its new memory
record. It can delegate to changed children and retain unchanged handles:

```rust,ignore
fn upgrade(cx: &mut UpgradeContext<'_>, old: &v1::Memory) -> Result<Memory> {
    Ok(Memory {
        inventory: inventory::upgrade(cx, old.inventory)?,
        branches: branches::upgrade(cx, old.branches)?,
        settings: old.settings,
        pricing: cx.create_in(Storage::Stable, |tx| pricing::new(tx, Storage::Stable))?,
    })
}
```

The inventory child declares its changed map in its own V2 file:

```rust,ignore
Ok(InventoryRoot {
    listings: cx.rebuild_map_with(old.listings, |cx, listing| {
        Ok(Listing {
            name: listing.name,
            control: cx.convert_cell(listing.control, |_, stock| {
                Ok(Stock {
                    price: stock.price,
                    available: stock.available,
                    reserved: 0,
                })
            })?,
            description: listing.description,
            featured: false,
        })
    })?,
})
```

`rebuild_map` returns the new typed handle immediately for a simple pure value
mapper. `rebuild_map_with` also supplies a context that can convert Cells, create
new resources and upgrade nested modules/maps while preserving keys. The author writes no traversal cursor,
phase dispatcher, activation loop or separate full-map validation pass.
The root and child functions receive the same `UpgradeContext`. `cx.read()` is
read-only. `cx.create`/`create_in` supply a restricted constructor store whose
writes are limited to resources born in that invocation; they start no nested
transaction. Returned resources must include every live birth through the
returned value's reference graph. Saved return bytes/identities are reused when
the converter replays, so constructors do not run again.

Define `UpgradePlan<Source, Target>` with a build-time source manifest:

```rust,ignore
fn plan() -> UpgradePlan<v1::Memory, Memory> {
    cdk_rsx_store::upgrade_plan!(v1::Memory => Memory, upgrade, sources = [
        "src/root/memory/v1.rs",
        "src/root/memory/v2.rs",
        "src/child/memory/v1.rs",
        "src/child/memory/v2.rs",
    ])
}
```

Paths are relative to the invoking crate's `Cargo.toml`. List the converter,
helpers and frozen contracts that determine behavior; add relevant configuration
files or `revision = "..."` for behavior not captured by those files. The macro
computes a SHA-256 identity during compilation and emits its bytes, without
runtime hashing or embedding those source files in the executable. The digest
also includes normalized source-type, target-type and converter-expression tokens.
Ordered file contents matter; file paths locate dependencies but are not directly
hashed. Source edits, including
comments, change the identity. Rust's dependency tracking rebuilds the plan when
a listed file changes. This explicit manifest does not infer transitive behavior
or prove the converter pure. A saved job must resume with its original plan and
behavior. Source/target memory revisions and structural schemas are checked
separately. A source-file move may require updated macro tokens or source content
and therefore change a plan identity even while codec and attachment identities
remain unchanged.

There are two execution modes:

```rust,ignore
// Small enough for one transaction: convert and publish together.
let (current, cleanup) = plan().apply(&previous, &mut store, budget)?;

// Larger: persist a target and resume bounded library-owned work.
let job = plan().begin(&previous, &mut store)?;
let progress = job.step(&mut store, budget)?;
// After reopening the store:
let job = plan().open(&store)?;
let progress = job.step(&mut store, budget)?;
```

`apply` invokes the converter once and completes every declared map plus root
activation in one write scope. Budget exhaustion or mutation failure traps; the
IC (or native test host) restores the previous graph. Store supplies no local
returned-error rollback. On success `current` is active; `cleanup` retires old
resources in later bounded `step` calls.

`begin` freezes ordinary writes through the whole source root, including unchanged
children. Persistent map frames save their key, active target value, child
operation chain and task cursor. Copying turns replay the bounded root converter
and only the active ancestor entry path to reconstruct callbacks. Completed entry
contexts are freed and never replayed. Descendant work completes before the
containing entry is published. No Rust stack, closure or continuation is saved.

A persistent source-to-target map preserves aliases across all entries and
reopening. Shared Map, ModuleRef and Cell sources convert once; the first converter
supplies their replacement. Later uses must request the same source/target kind
and schemas and reuse that replacement. Do not give aliases of one source
semantically different conversion functions. `rebuild_nodes` and
`rebuild_nodes_with` preserve a NodeStore's namespace while changing its node
values, so retained logical NodeIds can keep identifying the same nodes.

The driver handles activation and cleanup; target methods can run during cleanup.
`abort` cleans target births before the unchanged source becomes writable again.
`open_named` resumes an explicitly named catalog-root job.

Current bounds and responsibilities:

- There is no global 128-declaration table. The root and each entry converter
  must still perform bounded deterministic work that fits one invocation.
- Continuation key bounds of at most 512 encoded bytes are enforced at build time.
- `create`/`create_in` may allocate typed new modules, collections and values;
  `convert_cell` changes a Cell's representation while preserving placement and
  replacement aliases. Constructors are bounded application code, not resumable
  user continuations.
- New/rebuilt targets must be reachable from the returned root/entry through the
  newly declared graph. Existing adopted child graphs are not fully scanned.
- Cleanup requests disposal of the obsolete root and converted resources. Omitted
  children are handled through its bounded cascade; shared/adopted descendants
  stay live while pinned. Explicit `cx.discard` is for detached resources not
  reachable from that old root. No native-heap GC is involved.
- Structural replay/cardinality/encoding checks do not prove converter semantics,
  business eligibility or freedom from external effects. Custom key changes,
  collection traversal or domain validation use the low-level engine.

The work budget charges maximum encoded key, old-value and new-value sizes before
payload reads. It is cooperative accounting, not an IC instruction meter. Root
composition itself must fit one bounded call in either mode. Host eligibility,
physical callback drain and business dispatch remain outside this library.
See [the concrete shop example](examples.md) and
[authoring research](../research/upgrade-authoring.md).

## Low-level migration engine

`Migration<SourceRoot, TargetRoot>` remains available for custom collection
conversion, changed key orders and explicit semantic validation. It underlies
`UpgradePlan`; it is not an alternative historical format. Source and target
are complete `MemoryContract` boundaries of the selected attachment. The target
revision must be strictly greater than the source revision; both revisions must
be positive. Their structural fingerprints may be equal: a semantic-only change
still needs an explicit converter and root publication. A caller supplies
a 32-byte plan identity, normally generated by tooling, covering the exact
converter and configuration. The kernel checks the saved bytes and schemas;
it cannot prove the caller's fingerprint captures all behavior.

The phases are:

```text
Copying → Validating → Ready → Cleanup → Complete
    └──────────┴─────────┘
                ↓
             Aborting → Complete
```

1. `Migration::begin(&source, &mut store, plan, initializer)` checks the existing
   binding, creates the target root and persists the job in one transaction. It
   freezes this owner's ordinary `Module::update`. The host establishes domain
   and physical-handler eligibility before calling begin; the memory layer does
   not implement draining, call routing or scheduling. Keep the initializer
   bounded: normally it creates empty target collections and small root metadata.
2. `step(&mut store, WorkBudget::new(items, bytes), converter)` reads the frozen
   source root and the current target root. The converter receives a durable
   cursor of at most 1024 bytes and charges the budget **before** each bounded
   record or chunk. Target writes, resource tracking and cursor advancement are
   one transaction. `Step::Done` enters validation and resets the cursor.
3. `validate_step` exposes only a read capability for application records while
   persisting validation progress. It can compare records, totals, expected
   identities and indexes in bounded batches. Returning `Done` enters `Ready`.
   The application supplies the conservation rules; a matching count alone is
   not a general proof that a conversion preserved data.
4. `activate` publishes the target root and increments the binding generation
   with a fixed number of metadata/retention changes. It does not scan child
   resources. The old binding then fails with `StaleHandle`. The host establishes
   final dependency/domain eligibility before calling activate.
5. `cleanup_step(units)` processes a bounded retirement ledger and the allocator's
   reclamation queue. The target is writable during source cleanup. No private
   timers are installed: the host schedules these ordinary synchronous calls.

`Migration::open(&store, plan)` rebinds the default attachment's job after a
backing reopen or binary upgrade; `open_named(&store, label, plan)` selects an
explicitly named attachment. Wrong plans, source/target revisions and frozen
structural schemas fail without changing state. Other separately attached owners remain available throughout this process.
Children sharing the migrated actor root are covered by its write freeze.

`WorkBudget` is cooperative: it counts explicitly charged records and bytes. It
cannot preempt arbitrary computation or prove that custom codecs/converters are
cheap. The implementation does not claim instruction metering, an automatic
relocation graph or arbitrary converter sandboxing. The typed plan helper charges known bounded record encodings and persists the
source-order cursor after each batch. For changed key orders, iterate with the source's order;
reject transformed-key collisions or implement an explicit deterministic merge.

## Owning resources, adoption and abort

A job records every resource created through its `MigrationWrite` adapter. If an
persistent mutation fails, it traps; the enclosing IC execution restores target
contents, allocations, root, ledger and cursor. If the job is aborted before activation,
that ledger schedules only provisional target resources for retirement. The
source root remains authoritative. Completed abort increments its generation,
so hosts reopen a fresh source binding.

The converter must treat source resources as immutable. `MigrationWrite` remains
a trusted low-level owner capability, not a Rust effect system: possession of a
source handle plus raw write authority could mutate the source. Keep converters
private and reviewed. Do not hand their write authority to callbacks outside the
migration.

The migration policy explicitly disposes the obsolete root graph after cutover;
it does not infer ownership merely from a handle being copied:

- The old root receives `dispose_after_cutover` automatically. Bounded cascade
  cleanup reaches omitted descendants without an application-written walk.
- Adopt an unchanged collection by copying its handle into the target. Its new
  pin preserves identity and liveness. Disposal intent may be recorded, but the
  resource remains usable until its last alias is removed.
- For detached source resources, choose `dispose_after_cutover` to request deferred
  cascade disposal, or `retire_after_cutover` when only that resource should retire.
  These source intentions are ignored on abort.
- Explicit one-resource retirement waits while pinned and rotates its ledger
  intention. Deferred disposal records intent without blocking cleanup on adopted
  aliases. Neither forcibly invalidates a still-pinned resource.
- Low-level staging resources need explicit successful-conversion lifetime policy;
  mark them for cleanup or retire completed staging work directly. Abort already
  tracks provisional target births. The typed creation helper additionally rejects
  orphan live births before publication.

`MigrationPhase::Complete` means the job's retirement intentions were scheduled
and its module gate is clear. Physical bytes can remain on the owner's shared
reclamation queue. Continue bounded `Store::write(owner, |write|
write.reclaim_step(budget))` calls until they report no work. Storage is reused by
the allocator; the backing address space does not shrink.

A job's temporary ledger uses one small allocator block per tracked resource.
That deliberately simple representation provides bounded head/tail work and
safe retries, but is not a claim of optimal migration metadata density. Packing
entries is a future format/performance improvement.

## What the tests establish

`tests/modules.rs` covers explicit create/open, reconstruction, schema rejection,
independent owners, failed initializers and root-plus-child rollback. Structural
equality permits a renamed Rust root type to reopen the same attachment at the
same memory revision; distinct attachments are chosen by labels, not type names.
`tests/migration.rs` reopens between batches, checks frozen sources and wrong
plans, continues unrelated owner writes, activates without copying adopted
children, writes the target during source cleanup, and aborts after partial
conversion. It also checks cursor/budget rejection and partial-copy rollback.
These are native backing and transaction tests; actual IC deployment upgrade
qualification is a separate integration obligation. Tests additionally cover
more than 255 named attachments, forced label-hash collisions, oversize names
without initializer side effects, wrong-kernel bindings and named migration
reopen/activation. Application examples need no numeric owner assignments.

`tests/upgrade.rs` covers the typed helper: composed map conversion and reopen,
changed declarations and target records, source/target reference guards, abort,
bounded budgets, alias preservation, and atomic apply success/rollback. Macro
tests check source tracking and selected type/converter identity. These tests
qualify this helper's stated scope, not arbitrary semantic validation or
dynamic graph migration.

The example application's [root tests](../canisters/shop/src/root/tests.rs)
exercise its real V1/V2 converters and startup service graph. They own the historical data
fixtures, forced reopening, per-value/handle comparisons and complete cleanup
drains. Normal application code selects its current actor contract. The generated hook
completes conversion and cleanup; raw hosts can choose staged policies.
