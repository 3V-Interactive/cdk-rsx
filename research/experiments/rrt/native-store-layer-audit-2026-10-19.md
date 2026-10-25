# Retained Store layer audit

Read-only at main `6abf6039` (Store/collection implementation unchanged from
`296f6309`). No build or implementation change. There is removable machinery
under the native path, especially global kind discovery and copied root controls.
Other apparent duplicates enforce different invariants. Neither rejected
allocator candidate establishes the cost of deleting these layers.

## One native RRT value replacement

1. Takt [replace_node](../crates/cdk-rsx-takt/src/engine.rs#L499) calls the bound
   NativeMap. Root/module access retains catalog generation, contract and
   lifecycle checks; [Actor::update](../../ver1/crates/cdk-rsx-store/src/binding.rs#L218)
   opens one Write and performs bounded reclamation. These are Rust scopes, not
   additional IC calls or fresh tracking sets.
2. [NativeMap::replace:98](../../ver1/crates/cdk-rsx-collections/src/retained/native_map.rs#L98)
   lowers the detached Node before looking up its current key. ValueSlot/handle
   lowering is an identity copy; it does not implicitly lift application Data.
   [IndirectMap::assign:190](../../ver1/crates/cdk-rsx-collections/src/retained/map/indirect.rs#L190)
   admits the typed resource/root and searches its native index. Compressed
   node links access memory directly; there is no Store block lookup per node.
3. Assign reads the old native value and calls ReferenceChanges. Unchanged
   reference multisets already skip edge collection. Changed edges are sorted,
   cancelled and retained before releases; graph work may allocate/free metadata.
4. Assign writes the complete native slot through `with_retained_arena_mut`.
   Store then refreshes/repopulates a copied root control, although this operation
   changed a private value, not the tree directory. Empty `write_blocks` publishes
   the revision. Returning false for a missing key must remain unchanged.
5. Write finalization retires newly unreferenced resources; physical outgoing-edge
   and backing reclamation remains bounded and can continue in later entries.

On insertion, [pool.rs:229](../../ver1/crates/cdk-rsx-store/src/storage/pool.rs#L229)
claims a slot; first use creates a 256-byte class control and a 4-KiB slab through
the ordinary buddy allocator. Each backing gets a 64-byte header, live-start bit
and resource allocation-list membership; the slab adds 64-byte slot metadata.
The slot itself has no resource descriptor, block header or independent generation.
Removal first unlinks the index and releases owning edges, then checks/frees its
slot. Excess empty slabs return to the buddy allocator; one remains warm.
Retirement [reclaim_units:3850](../../ver1/crates/cdk-rsx-store/src/storage.rs#L3850)
drains outgoing edges before resource backings and descriptor reuse.

## Explicit deletion/replacement candidates

**1. Delete general resource-by-kind discovery. Admission/retirement priority.**
[create_resource:3507](../../ver1/crates/cdk-rsx-store/src/storage.rs#L3507) and
[retire_with_policy:3783](../../ver1/crates/cdk-rsx-store/src/storage.rs#L3783)
maintain an owner/kind Patricia index and doubly linked same-kind resources.
Production `find_resource` callers are only Module create/open and Migration
open, all seeking the catalog. [Module::open:300](../../ver1/crates/cdk-rsx-store/src/module.rs#L300)
then checks the independently stored `owner_root` equals that catalog.
Replace discovery with that existing direct slot/serial anchor plus ordinary
catalog kind/schema/name/version/generation validation. Delete `find_resource`,
`OWNER_KINDS`, `kind_prev/kind_next`, their neighbor writes and discovery-only
fixtures. Keep the owner index and retirement queue: they serve other purposes.
Preserve root-before-application-allocation admission by construction, or an
inline owner initialization state; do not substitute another discovery index.
This removes per-resource registration/unregistration and 16 descriptor bytes.
At the current 64 descriptors/page, 240→224 bytes still rounds to a 16-KiB buddy
backing, so this alone does not save a physical descriptor page. Test duplicate
and named root creation, wrong/missing/stale anchors, reopen, migration restore,
new-format rejection, root-only persistence and zero/full retirement budgets.

**2. Remove copied retained root payloads from native access. Hot replacement/read.**
[with_retained_root:2565](../../ver1/crates/cdk-rsx-store/src/storage.rs#L2565)
obtains an Rc byte copy through [control_bytes:1881](../../ver1/crates/cdk-rsx-store/src/storage.rs#L1881)
before lending the actual retained region. Native Map readers only decode a
48-byte Header; its root allocation starts at 144 bytes and grows. The Node's
1,400–1,568-byte private value already bypasses this byte cache; separate native
Cells can cache their complete Slot. [with_retained_arena_mut:3983](../../ver1/crates/cdk-rsx-store/src/storage.rs#L3983)
subsequently refreshes and forces that copy back into the cache.
The invariant is a current, bounded initialized root loan under exclusive Store
ownership, not a second byte image. Replace the existing retained-root internals
with a bounded slice from the same immutable RetainedRegion; remove forced native
root cache population and its corresponding refresh traffic. No new application
API is needed. Retain invalidation/coherence for any other cached controls until
their consumers are removed; stable/copying access remains intentional. Expected
effects are fewer allocations/Rc operations/copies/cache searches and changed
physical co-use, not a guaranteed region reduction. An unchanged cached root can
currently avoid touching its retained region in a later entry by reading a
nearby transient copy; removing that cache may increase A64 despite less compute.
Test nested immutable loans,
query/update coherence, retained Cell/Map/sequence consumers, growth outside
loans, rollback, reopen and actual KEEP; retain compile-fail loan escape tests.
The [earlier Cell screen](native-cell-cache-2026-10-19.md) already rejected a
direct-block variant with extra admission. Its same-admission variant's
[IC screen](native-cell-root-ic-screen-2026-10-19.md) saved 3.9123% short-run
instructions but took 25 rather than 20 rounds, so it also remained unselected.
That is evidence against inferring throughput from removed copies, not
qualification of removing current native Map directory caching.

**3. Replace duplicate ownership admissions and full descriptor rewriting. Hot changed-edge publication.**
[graph::retain_resource:192](../../ver1/crates/cdk-rsx-store/src/storage/graph.rs#L192)
uses raw `self.store.descriptor` for source and target; `edge_path` repeats source
admission. `Store::block`, branch/read_edge/write_edge repeat descriptor decoding
and backing admission along an already current path. This bypasses Write's
coherent decoded [descriptor_field:2889](../../ver1/crates/cdk-rsx-store/src/storage.rs#L2889)
cache even though [save_descriptor:3009](../../ver1/crates/cdk-rsx-store/src/storage.rs#L3009)
updates it. The latter also encodes/writes all 240 bytes when only counts and
revisions changed. Raw control-cache hits can avoid physical reads; these are
still repeated lookups/decode/copy/checks, not necessarily repeated cold faults.
Use one authoritative admitted source/target and path within the callback-free
operation, updating the existing decoded state and statically changed persisted
ranges. Reacquire after invalidating allocation/free/mutation; never save an old
descriptor over a newly linked backing. Delete the raw re-admission path there,
not serial/owner/lifecycle/incarnation checks at its boundary. Test same-target
multiplicity, new-target insertion/branch promotion, last release, retired-source
cleanup, cache collisions/eviction, stale reuse, cross-arena reverse links, rank
rejection, late rollback and budget-one reclamation.

**4. Stop validating allocation-directory geometry on every native read. Hot lookup.**
[MapReader::new:522](../../ver1/crates/cdk-rsx-collections/src/retained/map.rs#L522)
calls the complete [Header::read:328](../../ver1/crates/cdk-rsx-collections/src/retained/map.rs#L328),
including all three pool capacities, free-list tags and geometric segment counts.
Traversal uses direct node links and does not use those allocation directories.
Replace the shared read/write header decoder with the minimal validated reader
state; retain complete allocator-state validation when reserving/allocating and
validate the root/link/initialized extents actually read. This deletes unused
reader work rather than adding a header cache. The required contract is safe
current private links under the typed collection, not arbitrary corrupt-byte
acceptance. Test malformed reader-relevant roots/counts/extents, every growth
boundary, remove/reuse, range iteration and oversized/sparse addresses before
relaxing any existing rejection behavior. Expected saving is compute; source
alone does not prove emitted Wasm retains every check.

**5. Replace unconditional wide previous-value staging only where unnecessary. Hot publication; compiler-dependent.**
Assign stages an owned old V even for put/replace that discard it. The current
result selector already avoids returning that value across the outer callback.
Delete remaining old-field materialization only if emitted Wasm confirms it
survives optimization; preserve insert returning old V and exact reference
comparison/changed-edge handling. Derived writers also clear records, options
and enum extents before writing fields. Repeated zeroing may be avoidable, but
initialized padding/active-tag safety must be proved, not replaced by raw Rust
memcmp or skipped initialization. Keep current APIs and callback fences. Test
custom Native/Retained behavior, lowering that removes the key, optional/enum tag
transitions, unchanged/changed aliases, owning fallback and rollback. See the
[focused publication note](retained-publication-next-step-2026-10-19.md); no new
field-patch API is selected by this audit.

## Layers that cannot simply be deleted

Resource descriptors govern public identity, root ownership and lifecycle;
backing headers govern extents/incarnations/member reclamation; slab metadata
governs internal slot reuse. Those are distinct authorities. Buddy state manages
free/coalesced space; the independent live-start bitmap rejects forged old
headers inside payloads. A compact replacement may combine representations, but
must replace both proofs rather than dropping one. The small-slab candidate
changed geometry while retaining these layers, which explains its limited scope.

The counted outgoing graph duplicates references visible in typed values because
generic Store reclamation does not decode collection payloads. Its exact counts,
alias cancellation and last-detach behavior are required. Ranked targets already
omit reverse-list maintenance/cycle traversal; claiming all RRT ownership changes
walk an unrestricted cycle graph would be false. However ranked edge leaves
still reserve the general 64-byte payload, including unused reverse fields, in
256-byte ordinary allocations; branches also occupy 256 bytes. Compact ranked
ownership storage is a legitimate format replacement, not grounds to omit counts.
Deleting the ledger entirely requires a replacement bounded typed cleanup plan
and interleaved-mutation/upgrade proof. Existing [allocation](graph-allocation-2026-10-18.md)
and [degree](graph-degree-2026-10-19.md) studies already describe its tradeoffs.

First separate Store candidate: remove kind discovery for admission/retirement.
First hot-operation candidate: unify ownership admission/publication; investigate
copied native roots separately with their adverse prior evidence visible.
Keep them separate from the runtime allocator replacement.
Require matched complete Heavy16 work, instructions/page fees, latency, throughput
and memory, plus populated SDK and actual lifecycle gates; this note assigns no
unmeasured speed percentage to any deletion.
