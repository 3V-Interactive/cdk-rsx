# Persistence, ownership and migration review

Date: 2 November 2026. Status: design research; no implemented Ashroot API or new performance qualification.

Update after integration review: all three engines are required. The [closed-ownership refinement](70-closed-ownership.md) supersedes this review's initial per-table retirement-fence proposal. The selected implementation uses a closed library-owned database memory, real Minima SlotArena payloads with an explicit retained directory/index hybrid, and checked source-to-target migration that can switch engines. SDK/runtime sources remain unchanged.

Reviewed harness `b2cb4b9fb01073a3cd55131362fc226355b65853` and SDK `d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b`. The neighboring Motoko Ashroot was inspected read-only as a behavioral reference. This document selects recommendations for the integration review; other lanes still own API, relation-graph and performance decisions.

## Recommended minimum

Use opaque engine-specific persistent carriers for Nyxus, Hylix and Minima, with the same pure validation and index-delta logic. Keep mutation authority and engine ownership explicit. Do not start with a universal user-implementable mutable-map trait, an observer around a public map, or a blanket requirement that rows implement `Clone`. Minima's own `Fixed` codec requires Clone for its decoded fixed values; that backend requirement must not spread to Nyxus/Hylix rows.

The first implementation can use existing ordered maps for primary rows and existing ordered maps/sets for indexes. A primary map `Map<PrimaryKey, Row>` avoids Ashroot's extra row-slot vector and PK-to-slot index. An ordered nonunique index stores `(IndexKey, PrimaryKey)`; a unique index maps `IndexKey` to `PrimaryKey`. A unique constraint must see the complete population: retention-limited and approximate indexes cannot enforce uniqueness or reverse references.

For Minima, use its actual mutable `SlotArena<Row: Fixed>` plus a retained `Map<PrimaryKey,(slot_index,generation)>` and retained ordered indexes. Reconstruct `SlotId` with the arena's collection identity; do not repeat that identity in every directory entry. Row payloads live in Minima stable blocks; the directory and ordered indexes remain Nyxus. This is a declared hybrid, not a new general stable B-tree or a frozen map rebuilt per write. SlotArena checks generation/liveness/owner, performs ordinary point get/set/allocate/remove, preserves stale-handle rejection on reuse, and retires rooted blocks on ordinary owning destruction. See [SlotArena](https://github.com/Neutrinomic/cdk-rsx/blob/d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b/ver1/crates/cdk-rsx-collections-minima/src/slot_arena.rs).

Minima operations borrow one provider-owned reusable `NodeBuffer` lazily through the operation context. Do not put 4 KiB in every ordinary-engine call frame or allocate a buffer per row. Decode a fixed row and release provider/workspace loans before passing it with the same context to a migration callback. A source Minima read and target Minima write then share one operation buffer without reentrant borrowing. Provider/root identity is validated on resource construction/binding and when borrowing externally shared storage. Mixed Hylix/Minima must use Minima as the sole physical stable authority and its Hylix virtual-image adapter; transient providers/workspaces are reconstructed after KEEP.

Prefer resource-free, fixed-size primary/index keys initially: integers, tuples and bounded inline byte/text values. Give their supported shapes an explicit reviewed trait, rather than assuming `Copy` alone proves a Hylix value has no owning edges. This restriction does not require rows to be fixed-size business values or cloneable. Rows may own nested Nyxus/Hylix collections. Extending keys to allocating strings is a separate ownership feature: projecting a stable owning `String` by decoding its handle does not create an additional owner suitable for a secondary index.

The public table contains private primary and index fields and does not implement `Deref`, `DerefMut`, mutable iteration, raw-entry access, raw field projection or `Clone`. There is no public constructor that adopts arbitrary unverified primary/index pairs. Read operations lend row data synchronously or return explicit DTOs; they never return an actual persistent row owner. Moving a complete table or converting its version uses dedicated lifecycle methods.

The minimum internal backend boundary needs only the following operations, implemented by the crate:

| Operation | Required behavior |
| --- | --- |
| Inspect row | Borrow/read one row for pure projection and validation; no mutation capability escapes. |
| Inspect index | Find conflicting PK, locate a reverse-reference range or test absence under that index's capability contract. |
| Insert/replace owner | Transfer one actual row owner; return or retire the displaced actual owner exactly once. |
| Remove owner | Transfer the actual row to the coordinator; a decoded snapshot is insufficient. |
| Apply index delta | Remove exact old projections and add exact new projections after preflight; inconsistency or storage failure traps. |
| Consume/rebuild | Move the actual primary/index owners during explicit owner-local conversion; do not reinterpret their declarations. |

A sealed internal trait may share algorithms if it remains readable. Separate Nyxus/Hylix entry points are preferable to a public trait with GATs for every guard and owner before there is evidence that the abstraction pays for itself.

## Existing SDK facts that constrain the design

The Store ownership tree and the table relation graph are different graphs. Store tracks module attachment ownership and private access. Data inside a module can contain recursive containers; table foreign keys are business identities and do not own another module attachment. Each Memory selects an engine for its complete Data record; a service may compose several private memories with different engines under any parent. See [engines](https://github.com/Neutrinomic/cdk-rsx/blob/d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b/docs/engines.md) and [kernel](https://github.com/Neutrinomic/cdk-rsx/blob/d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b/docs/kernel.md).

Nyxus containers instantiate native allocator-aware std containers, including `BTreeMap<K,V,Nyxus>`. `NyxusData` recursively excludes Global backing allocations, references, executable addresses, active guards and hidden module attachments. Its proof is separate from physical and semantic upgrade admission. The physical catalog includes private std leaf/internal nodes, Rc headers and allocator structures; the outer table descriptor is not the complete contract. Relevant sources are [Nyxus admission](https://github.com/Neutrinomic/cdk-rsx/blob/d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b/ver1/crates/cdk-rsx-engine-nyxus/src/data.rs), [native containers](https://github.com/Neutrinomic/cdk-rsx/blob/d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b/ver1/crates/cdk-rsx-collections/src/nyxus/collections.rs) and [physical graph construction](https://github.com/Neutrinomic/cdk-rsx/blob/d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b/ver1/crates/cdk-rsx-memory-abi/src/lib.rs).

Hylix's retained Store cell contains `Record<Data>`. Stable records contain fixed positional encodings and nested offset/generation descriptors. `Codec::decode` creates a transient snapshot and no durable ownership edge. `HylixValue::retire` recursively releases an actual owning edge; ordinary carrier Drop is inert. Actual Store `Record` destruction retires its complete Data. `Record::into_value` instead transfers actual Data to conversion and releases only the source record allocation. Sources: [Codec/HylixValue](https://github.com/Neutrinomic/cdk-rsx/blob/d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b/ver1/crates/cdk-rsx-engine-hylix/src/codec.rs), [Store Hylix record](https://github.com/Neutrinomic/cdk-rsx/blob/d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b/ver1/crates/cdk-rsx-store/src/hylix.rs).

Both engines depend on the IC rollback boundary. Returning an error does not roll back writes. The Hylix frame retires pending owners, publishes dirty module records, then flushes arena bytes; row edits publish through their own guards. Queries discard working buffers without flushing. No table wrapper should add a local rollback journal. Sources: [scope finalization](https://github.com/Neutrinomic/cdk-rsx/blob/d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b/ver1/crates/cdk-rsx-store/src/scope.rs), [Hylix frame handling](https://github.com/Neutrinomic/cdk-rsx/blob/d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b/ver1/crates/cdk-rsx-engine-hylix/src/context.rs), [working set](https://github.com/Neutrinomic/cdk-rsx/blob/d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b/ver1/crates/cdk-rsx-engine-hylix/src/working_set.rs).

## Row mutation and ownership

### Nyxus

Ordinary Rust moves can transfer row ownership. A read/preflight borrows the existing row, computes owned resource-free old/new key tuples, checks uniqueness and relations, and releases guards before participating-owner service calls. The commit reacquires the required write capability, performs exact index changes and row replacement/removal, and disposes the displaced owner through ordinary destruction.

A plan must be consumed in the same synchronous actor operation under a coordinator that prevents intervening participating writes. An exposed reusable plan with a lifetime alone is insufficient if reentrant services can change another participant. The plan should remain private, have no `Clone`/encoding, and not cross `await`. If the selected composition releases guards between preflight and commit, it must hold exclusive mutation authority or recheck the changing facts before the first mutation.

Keep the primary key outside replaceable row fields where practical: `replace(pk, row)` cannot change the map key. If the chosen API also embeds an ID inside the row, equality between it and the primary key is an explicit preflight invariant, not an assumed convention.

### Hylix

Do not implement replacement by cloning decoded rows, taking owning fields from a read snapshot, or exposing `get_mut`/`Edit<Row>`. Every one of those shortcuts either duplicates a stable owner or lets the caller bypass index/relation maintenance.

An implementable insert/whole-row replacement accepts `ownership::Owned<'scope, Row>` under the caller's `Owners` scope. Projection borrows that candidate. Expected rejection returns the rejection and that same `Owned` candidate to the caller; the table has not mutated. Commit transfers it through `Owners::insert`; the displaced actual row is another `Owned` that is explicitly consumed or retired. Deletion uses `Owners::remove` and retires the returned actual owner after completing derived-index changes. The current public ownership API already supplies these operations; no SDK change or unsafe raw adoption is needed. See [ownership implementation](https://github.com/Neutrinomic/cdk-rsx/blob/d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b/ver1/crates/cdk-rsx-collections/src/hylix/ownership.rs).

There are two different boundaries here. An owned candidate may have allocated new stable child resources before it reaches `try_insert`. The table can promise that its existing rows and indexes are unchanged on rejection; it cannot claim that the caller's earlier construction allocated nothing. A DTO-oriented convenience API can first validate input/projections/FKs, then construct the owned row during commit. Construction failure or mismatch with approved projections after mutation must trap. Do not hide candidate disposal in a generic `Err` destructor or describe caller-side construction as rollback.

Whole-row replacement can construct new child owners or explicitly share a counted child, but cannot recover an unchanged unique child from a snapshot. Efficient changes to existing noncloneable child owners need an owner-local command with two phases:

1. Purely inspect the old row and transient change input; compute and validate complete next projections and constraints.
2. After approval, remove the actual row into `Owned<Row>`, split its fields using `OwnedRecord`, build the target with moved unchanged fields, verify the committed key/constraint projection against the approved result, insert, and retire removed fields.

The consuming transform is trusted owner code with an explicit interpretation contract. It may not call external services or perform arbitrary reentrant database writes. A failure or projection disagreement after taking the old row traps. This should be a separate internal primitive, not a public callback receiving `&mut Row`, and may follow the whole-row API if it keeps the first implementation smaller.

Existing executable references demonstrate the needed mechanics:

- [Nested stable owners](https://github.com/Neutrinomic/cdk-rsx/blob/d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b/ver1/crates/cdk-rsx-collections/tests/hylix.rs), `nested_owners_move_without_copy_and_retirement_invalidates_snapshots`, uses `Map<u64,Queue<Cell<Blob>>>` and rejects stale reads after retirement.
- [Named conversion](https://github.com/Neutrinomic/cdk-rsx/blob/d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b/ver1/crates/cdk-rsx-collections/tests/hylix_named.rs) moves `Shared<Blob>`, retires removed fields, checks unchanged child identities and sharing counts, and tests caught partial conversion/forgotten-owner rejection.
- [Store conversion](https://github.com/Neutrinomic/cdk-rsx/blob/d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b/ver1/crates/cdk-rsx-store/tests/hylix.rs), `owner_local_conversion_moves_nested_handle_without_rebuilding_it`, consumes current buffered Data rather than publishing an obsolete source record first.

`OwnedRecord` is safe fieldwise transfer only with its required `FieldwiseValue` proof. There must be no public Ashroot `adopt(raw_row)` that turns arbitrary decoded Hylix data into an owner.

## Persistent representation and interpretation recipes

Persist only primary rows, index owners, necessary allocation/version fields and any explicitly selected integrity metadata. Schemas, projection functions, comparators, services, bindings, mutation plans and callback closures stay transient. A schema marker may use a data-free type parameter, but must not persist an executable pointer or runtime registry.

An opaque Nyxus table needs its own complete `NyxusData` recipe; a Hylix table needs fixed `Codec` and `HylixValue` implementations that forward ownership exactly once to every private field. Their recipes must cover table implementation/helpers, engine semantics, key/value representations and disposal. They must preserve the SDK's physical/logical graph distinction: a Hylix row codec is an interpreted payload, not a native retained allocation.

The owner schema contract must explicitly include:

- Primary identity and ID allocation rules, key comparison/equality, row version and relevant bounds.
- Each index's projection, comparator/order/equality, optional/multikey emission rules, normalization, uniqueness, backend and complete-retention requirements.
- Relationship targets and key mappings, reverse-index selection, null/delete/update policies, cycle policy and deterministic action order.
- Any command/conversion helper whose semantics affect persistent interpretation or construction, including active feature/configuration choices.
- The complete concrete backend and encoded key/row contracts where generic arguments are erased behind descriptors.

Use owner Memory `sources`/`dependencies` and explicit schema recipe constants. A marker's Rust type name or the fact that a projection implements a trait does not capture its function body. Review source closure before narrowing it: derives capture declarations, not arbitrary `Ord`, helper, projection or serializer bodies. Conversely, unused query helpers need not become storage policies solely because they exist. See [upgrade admission](https://github.com/Neutrinomic/cdk-rsx/blob/d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b/docs/upgrades.md), especially contract admission and kernel/allocator freeze boundaries.

Do not compute recursively expanded schema digests through recursive types. Give each recipe its own policy and let compiled typed-edge admission deduplicate the closure, following the SDK's existing pattern. Exact tested SDK/compiler/source/artifact identities remain evidence even where an implementation receives a qualified compatibility identity.

## Private owners, cross-module coordination and lifecycle

Each service keeps its tables and MemoryKey private. The coordinator receives explicit participant service capabilities, not arbitrary ancestor/sibling Data access. All participants belong to one Actor and one synchronous write frame. A table's reverse-index search is performed by that table's owner. Missing, stale or incompatible participant bindings must reject before mutation; an absent service must not be treated as an empty reverse index.

Service privacy alone does not cover retirement if applications hold individual table tickets or can replace app-owned Table fields. The selected design closes that gap structurally: a library-owned database Memory owns all table child slots/keys, and the application gets neither individual table tickets/ModuleRefs/keys nor mutable table Data. All strong table references are internal to that one database. Independent database instances cannot form unchecked cross-domain strong references.

The app may retire or move the opaque whole database; every referencing and referenced row then disappears together. Native destruction, Hylix actual-owner retirement and Minima rooted-block destruction work normally. Individual table clear/replacement/conversion remains a checked privileged library operation. Per-table nonempty Drop/retire fences are unnecessary and rejected under this stronger closure; they also complicated native teardown. This explicitly supersedes the initial fence proposal, rather than relying on destructor execution to repair an escaped Table value.

Checked row destruction must still be bounded under the selected relation-graph design; if one-message preflight/commit limits are exceeded, return a bound error before mutation. Whole-domain structural destruction is a lifecycle operation, not a claim that an arbitrary bounded business delete can finish in a small message. A future multi-message maintenance protocol needs durable states and admission rules and is not implicit in this design.

After conversion/restoration, rebuild transient service bindings and the coordinator from the admitted owner versions. Bindings do not keep detached memory alive; a stale predecessor binding cannot become a valid successor binding simply because its numeric slot is unchanged.

## Owner-local migration protocol

The SDK requires every converter to consume only its own memory and delegate children to their owners. It explicitly forbids consulting ancestors, siblings, unrelated services or sibling conversion order. A table-layer migration cannot weaken that rule to run a cross-module database scan from `convert_data`.

Use four migration cases:

| Change | Owner-local action |
| --- | --- |
| Same primary/row/index contracts | Move complete unchanged owners; reconstruct transient bindings after restore. |
| Same primary rows; changed/added/removed secondary index | Preserve actual primary map, rebuild changed indexes under target projection/order, retire superseded index owners. |
| Changed row representation or primary encoding | Consume actual old rows; convert/move owned fields; build target primary and all affected indexes. Detect duplicate output PK/unique keys and trap rather than overwrite/drop records. |
| Changed storage engine | Read each actual source row through its source backend, explicitly construct target backend input and rebuild target indexes through checked target writes; preserve source until target construction succeeds, then retire the actual old owner. Never reinterpret one backend's descriptor as another's. |
| Changed cross-owner identity/reference meaning | First perform an explicit coordinated old-program maintenance migration, or define a separate admitted staging protocol. Ordinary owner-local conversion alone cannot discover/repair cross-owner references. |

Unchanged foreign-key and primary identities can move through independently ordered owner conversions. A changed reverse index is still rebuilt locally from its owner's rows; interpretation validation should ensure it uses the agreed target relation contract. Do not validate all cross-owner referential integrity by reading siblings from inside converters. Restored coordinator binding may verify declared participant versions/contracts, but startup must not expose live mutation while an explicitly required validation/staging phase is incomplete.

For the generic engine-switch API, a mapper receives a borrowed source row and a target sink. It supplies an ordinary owned Nyxus/Minima value or an explicitly constructed scoped Hylix `Owned` value. No blanket Row Clone is needed. Stable source snapshots cannot be adopted; reconstruct unique stable children or explicitly share a counted child before later source retirement. Move-preserving specialized same-engine conversion may be added separately; the general borrowed-row mapper does not claim zero-copy field transfer. Target callbacks can reuse the operation context after a source provider read has ended.

For a local index rebuild, create empty target indexes, project every actual retained row using the target schema and populate the target structures. A Hylix read snapshot may supply pure resource-free projected keys, but must not be inserted as an owning row. Finish/drop its guard before index writes. Preserve unchanged row/child identities. Compare logical primary population and each rebuilt index population; optional and multikey emission counts need their own oracle rather than assuming one entry per row. A changed uniqueness constraint can fail; trap the conversion and keep the predecessor installed.

Hylix can use `transform::values` when keys/order/count remain unchanged and rows need conversion. It progressively frees source nodes and builds balanced target nodes with bounded tree-spine scratch. `transform::map` supports key changes/filtering, but its default duplicate behavior retires the displaced owner: Ashroot must preflight or explicitly detect duplicate target primary/unique keys and trap instead. Silent filtering/overwriting is not an integrity-preserving schema migration. See [transform](https://github.com/Neutrinomic/cdk-rsx/blob/d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b/ver1/crates/cdk-rsx-collections/src/hylix/transform.rs).

If only index interpretation changed, scanning the retained primary is preferable to rebuilding that primary. Do not run per-row live FK cascades merely to replace derived indexes. Keep old index owners until they can be safely retired, or consume them explicitly under a tested space bound. Neither engine promises constant peak memory when old and target indexes coexist. Report source/target populations, temporary allocations and stable/main-memory growth rather than inferring them from final sizes.

Freeze v1 and v2 schema/projection/helper contracts in their owner `memory/vN.rs` and associated source dependencies. Compile the exact predecessor catalog and its converter. A target root `previous` declaration admits only exact supported sources, under the same admitted kernel/allocator/compiler class and target memory profile. A new owner version is not a generic migration path for different SDK internals or wasm32/wasm64 images.

The Motoko reference independently illustrates useful migration principles: parent-first writes, explicit two-phase handlers for relation cycles, no silent integrity bypass and preserving ID allocator high-water state even when live tail rows were deleted. Its planner orders callbacks but does not bound work. These are behavioral lessons, not a requirement to copy its schema generator or public raw migration surface.

## Qualification plan

Native tests establish the model and ownership contracts first; actual target lifecycle tests establish KEEP and rollback. Every actual run needs a fresh artifact/result directory, pinned environment and exact harness/SDK identities.

1. Compile-fail checks reject mutable primary/index/row escape, table cloning, Hylix snapshot adoption, borrowed plan escape, unsupported key/backend capabilities and an invalid schema/recipe declaration. Verify the static checks are evaluated, not merely defined as unused constants.
2. Model tests compare primary rows and every index after accepted/rejected inserts, replacements, removals, batches and clear. Include duplicate keys in input, unchanged projections, optional keys, exact old/new deltas, multiple indexes and nonunique ordering. No test may reconstruct a corrupted index afterward and call the original operation successful.
3. Hylix ownership tests use noncloneable nested `Blob`, `Queue`, `Cell` and `Shared` rows with an allocation ledger. Check rejected candidate ownership, replacement/removal, exactly-once final retirement, preserved shared counts and stale descriptors. Forget temporary owners/guards and verify frame completion rejects.
4. Owner tests compose private tables beneath one library-owned database and separate business services beneath an unrelated app root. Compile-fail checks reject individual table attachment extraction and mutable Data access. Checked individual-table clear remains constrained; retiring the whole database succeeds with all internal references and allocations removed. Stale services cannot keep removed tables alive or mutate another database instance.
5. Build source-pinned populated v1/v2 canisters with Nyxus and Hylix separately. Include multiple indexes, duplicate secondary keys, nested owning rows, cross-owner references, deleted maximum IDs and free-slot/reuse history where relevant. Use the canonical builder and matching wasm64 target/profile.
6. Actual old→new KEEP must preserve unchanged primary/child identities where same-engine moves are claimed and rebuild changed projection/order indexes. Verify sorted queries and uniqueness against an independent row oracle, both immediately after restore and after new writes. Test add/remove index, changed row codec, changed comparator/normalization, rejection of newly conflicting unique keys, and engine-switch pairs across Nyxus/Hylix/Minima. A Minima payload uses its actual SlotArena and admitted provider; same engine-name rows in heap are not a substitute.
7. Attempt wrong physical/semantic predecessor and undeclared source upgrades and verify rejection before opening incompatible state. Inject a late conversion trap after some target rows/indexes/owners have changed; verify the old executable, rows, indexes, IDs and child ownership remain usable. Keep native snapshot simulation separate from this installed-canister evidence.
8. Actual lifecycle tests cover closed-domain retirement, stale bindings and a failure after earlier destructive work. Verify message rollback and postfailure fresh work; ordinary returned rejection and a prefix-preserving batch remain distinct outcomes. Mixed Hylix/Minima installation/KEEP must prove one physical stable authority and reopened Root identity.
9. Measure complete useful operations and raw/prepared Wasm size against equivalent handwritten tables with the same engine, row/index/relation work and failure semantics. Record reads/encodes/copies/allocations, whole instructions, included page fees, completed population and memory capacity. Do not select a Hylix adapter from Nyxus controls or attribute source relocation as fresh runtime performance.

Do not deploy or upgrade an external application for qualification. Use owned local PocketIC fixtures and preserve failed runs and exact source/artifact receipts.

## Rejected shortcuts and unresolved integration choices

Rejected: observer callbacks on public SDK maps; public row edit guards; `Row: Clone`; Hylix raw-owner adoption from decode; code pointers or runtime bindings in persisted tables; a local transaction journal; blind clear/drop/replacement; cross-owner queries during owner-local conversion; silently reusing an index after projection/order changes; target duplicate handling that overwrites and retires a real row.

Integration has selected a closed database participant/mutation capability and no per-table retirement fence. Qualification must demonstrate that closure through ordinary SDK lifecycle operations, validate concrete relation bounds/cycle/diamond behavior, and exercise exact schema recipes plus all three real engine paths. Efficient planned noncloneable-row field updates, allocating index keys and multi-message relational maintenance remain separate features until their ownership/identity protocols are specified and tested. No choice here requires changing Store or an existing SDK user's dependencies.
