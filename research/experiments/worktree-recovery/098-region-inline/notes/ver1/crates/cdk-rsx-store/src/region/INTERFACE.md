# Typed region experiment — shared interface v1

Base: `50e9e6cd`; one Store-owned retained resource, no parallel heap. This is
an unqualified experimental replacement layout; no old-format reader/migration.

## Source owners

* Reactor: `arena.rs`, `gc.rs`, `plan.rs`, kernel tests `region_arena.rs`.
* HRRT Reactor: `value.rs`, `foreign.rs`, `store-derive/src/region_native.rs`,
  derive exports, value/derive/foreign tests.
* SDK: this module/export, Collections `region/`, Takt memory/engine adapter.
* SDK alone runs Cargo; source owners announce freezes before compilation.

## Public names

`Region<C: Catalog>` is a typed owning Store handle. Its root Codec/Retained
contract includes the full compiled catalog (representation, local trace roles,
foreign descendants, arena/collector format). `RegionView<C,A: Access>` holds only
that handle and copied access capability, never a Store/byte borrow.

`Local<S: RegionSlot>` is a private 16-byte address/generation pair, not a
ResourceId or public dereference authority. Region/session identity is required
at publication/access; generated collection links never escape their module.
No implicit conversion from arbitrary local words is safe. Raw slot/local
read/alloc/replace APIs are doc-hidden unsafe collection-author infrastructure;
the safe Engine facade resolves current logical keys. Raw Collections bindings
also require trusted current-path authority; a general branded DX is omitted.

`unsafe trait RegionSlot: Copy + 'static` supplies ABI, REGION_GRAPH, PLAN,
FOREIGN_GRAPH, unsafe read/write and visit_foreign. It is NOT Retained; Local has
no Retained/Native/Codec implementation. PLAN describes local links/tags/cursors.
`unsafe trait RegionNative: 'static` has `type Slot: RegionSlot`,
`unsafe fn lower(&self, w: &mut RegionWriter<'_>) -> Result<Self::Slot>`, and
`unsafe fn lift(slot: Self::Slot, r: &RegionReader<'_>) -> Result<Self>`.
There is NO blanket Native/Retained -> RegionNative implementation. Lower/lift
are trusted nonreentrant representation codecs; they may allocate through the
provided context but cannot call domain/service callbacks. Existing arbitrary
custom Native implementations do not silently acquire this new contract.

`unsafe trait Catalog` supplies the complete allowed root/type closure and aggregate foreign
ReferenceGraph. Its contract must include reachable local children, not only the
root's foreign visitor. Kernel authors finalize compact descriptor encoding in
`plan.rs` with value owner; no executable pointer is persisted.

## Per-operation kernel API (no application callback inside)

`unsafe Region::new(write, |writer| initialized_root_slot)`; `region.reader(read)` / `region.writer(write)`.
Readers/writers carry admitted capability for ONE short collection operation.
`reader.root<S>()`, `reader.get<S>(Local<S>) -> Result<S>`,
`reader.blob(Local<Blob>) -> Result<Vec<u8>>`,
`reader.array<S>(Local<Array<S>>) -> Result<Vec<S>>`.
`writer.alloc<S>(S) -> Result<Local<S>>`, `writer.blob(&[u8])`,
`writer.array<S>(&[S])`, `writer.replace<S>(Local<S>, S)`,
`writer.set_root<S>(Local<S>)`; collection uses a separate safepoint token and
`region.collect(budget) -> Progress` checks the saved outer-frame guard; it is
unavailable from lower/custom code. `collect_if_due` shares `needs_collection`'s
pressure predicate; subthreshold idle debt stays reported until pressure/drain.
`reader.with<S,R>(local, FnOnce(&S)->Result<R>)` and reference-free
`writer.edit_leaf<S,R>(local, FnOnce(&mut S)->Result<R>)` are short typed loans;
no callback/custom lower/lift, growth, collection, Store call or reentry inside.
All pointer-bearing replacements use typed publication/dirty barrier.
Exact Rust lifetimes/generic erasure can be refined without semantic change.

## Lifetime, publication and safepoints

No whole Engine command owns a RegionWriter or Store RefCell borrow. Takt stages
owned heads before def.step/reply/size/custom callbacks, then reacquires current
logical execution/visit; replace-if-present prevents resurrection. Initial head
staging/copies are an explicit remaining cost. Short no-callback fields may edit
slots directly. RegionView methods acquire/release Access separately per op.

Temporary roots/birth protection span outer operations and nested reentry without
holding bytes/Store borrows. A capability guard registers protection in saved
metadata; collector runs only at an explicit exclusive safe point with correct
outer guard accounting. No collection in queries. Trap rollback is IC-owned.

Foreign<T: ForeignValue> is the explicit Store-owning adapter; ForeignValue is
an unsafe no-local-links marker on genuine Store handles, never a blanket impl.
Typed
publication captures exact old/new foreign occurrences, ends backing loan,
then applies ReferenceChanges to the anchor (+before-, exact multiplicity).
Each object saves its foreign occurrences; sweep releases one per charged unit,
never invoking an arbitrary visitor as an allegedly constant-work GC step.
Local edges use dirty-source tracing only. Foreign pins on unreachable local
objects are released at actual sweep, so old immediate weak-death timing is NOT
claimed. No local-ID escape or unswept-object resurrection API. At anchor death,
Store's edge-first reclaimer owns the aggregate releases; local GC cannot resume.
Anchor rank includes ALL catalog foreign graphs, not just direct root fields.
The explicit Foreign wrapper also preserves its genuine handle's Retained ABI;
Codec/FixedCodec are available only when that handle supplies them. This does
not add those traits to Local or generated region slots.

## Required first implementation boundaries

Dynamic nonmoving segments, slot inventory, roots and grey/dirty queues; no512
object/payload ceiling or per-execution bump-only leak. Payloads must support
existing accepted Takt bounds. Persist epoch/phase/frontier/active/rescan/sweep,
generations/free inventory, catalog and root slots; no open-time heap scan.
Collector budget includes allocation/page initialization/frontier growth; report
work units honestly, not IC instruction bounds. No typed loan through relocation.
Retained first: stable500GiB paged I/O and generational collection remain omitted.
Native gates: >512 objects/payloads, cycles, churn/full drain, foreign aliases,
reentry, stale/foreign IDs, rollback simulation and contract rejection. Then
matched real heavy workload including bounded collection and remaining debt.

The current implementation compiles and saves a structural program on first
registration of each type, not per object or ordinary open. Fully build-time
flattening is not implemented. Dynamic-region native tests cover reopening and
contract rejection; actual IC rollback/KEEP qualification remains outstanding.
The earlier fixed-512 durable proof does not qualify this implementation.

Stats are deliberately separate: live_objects includes unswept and partially
released DYING objects; live_bytes counts their payload only. allocated_objects
is retained header high water, and every sweep traverses that inventory. Headers,
catalogs, foreign lists and allocator slack are visible in aggregate Store stats,
not included in live_bytes. Idle debt below the pressure threshold can remain
pending without scheduled maintenance; forced collection closes the full-drain
test. See the native-screen report under rrt/research for measured tradeoffs.
