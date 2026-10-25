# Consuming conversion: read-only feasibility review

This is a proposed experiment, not an implemented or qualified feature. The
selected streamed-source/ordinary-target path remains non-consuming. Do not replace staged conversion's
unchanged-source/abort semantics with this proposal.

## Replay is a semantic obstacle

`UpgradeContext::read()` returns general read-only Store access. The authoring
convention permits a converter to inspect its own source memory and collections.
For example, the following source-local converter is currently legal:

```rust,ignore
let size = old.entries.len(cx.read())?;
let probe = old.entries.get(cx.read(), &7)?;
let entries = cx.rebuild_map(old.entries, move |value| Ok(value + size))?;
Ok(NewMemory { entries, probe })
```

A root converter can also choose declarations based on such a read. The staged
engine reconstructs the root declaration on each step and active ancestor entry
converters on resume. Freeing a consumed source prefix can change `get`, `len`,
branch choices or declarations on a subsequent reconstruction. Leaving the old
logical length unchanged fixes only that particular `len` read; it does not
preserve arbitrary point reads or scans. Checking saved scalar bytes would detect
some drift after destruction, but detection cannot recover a source prefix that
was consumed by an earlier committed message.

A pure `Fn(V) -> Result<U>` for the per-entry mapper removes its Store-read
capability. It does not restrict the outer/root converter or another ancestor's
reads. Therefore the existing `rebuild_map` method cannot silently acquire
consuming behavior merely because its mapper is pure.

An installation-only driver could retain the root result, mapper closures,
active converted values and child task frontier in transient memory across its
internal Store write scopes. That prevents replay of already entered ancestors.
DTS resumes that same installation execution; it does not require serializing
these Rust values into a multi-message checkpoint. However, future calls to
`rebuild_map_with` can still inspect their own source collection through
`cx.read()`, including entries consumed by earlier visits. The general driver
would need an explicit restricted consuming context without unrestricted source
reads, or a stronger exact exclusivity/read-access proof. Keeping transient
continuations alone is insufficient.

Relevant implementation boundaries:

- `ver1/crates/cdk-rsx-store/src/module/upgrade.rs`: `Upgrade::step`,
  `UpgradeContext::read`, replay of the root declaration.
- `ver1/crates/cdk-rsx-store/src/module/upgrade/tasks.rs`: active-entry reread and
  converter reconstruction before nested child continuation.
- `ver1/crates/cdk-rsx-store/src/module/upgrade/atomic.rs`: the current atomic
  helper calls its root converter once, while collection adapters still obey
  the ordinary non-consuming contract.
- `convention.md`: converters may inspect their own frozen source; the locality
  convention excludes other owners, not reads of their own collection.

## Aliases and physical ownership

A resource's numeric inbound-reference count is not, in general, an exclusivity
proof for a whole conversion. The engine discovers aliases as it visits the
source graph. A future dynamic child might adopt an old Map alias rather than
rebuild it, and an external/root alias might deliberately keep it live. Finding
that alias after destroying source bytes is too late. General consumption needs
an upfront proof that all inbound paths are replaced together and none survive
as source aliases, or an explicit restricted/exclusive capability. The existing
copy-first alias index does not establish that proof before traversal.

Payload handles also matter. The target must retain every surviving reference
before releasing source pins. Source reference ledgers must be accounted for
exactly once. Releasing every entry independently may cost more than current
post-cutover disposal, which can release aggregated outgoing reference edges;
a faster scalar result does not qualify reference-bearing consumption.

Physical addresses are resource-owned. Blocks carry resource slot/serial,
incarnation and allocation-list membership. Allocation groups belong to one
resource and keep their own free fragments. Private-pool controls and slabs add
resource-specific registries and linked slab state. Repointing a collection root
or keeping an old slab address does not transfer any of this authority.

Current Map nodes and leaf payload slabs use regular allocations in Index and
Payload groups. They do not use the fixed-slot private-pool controls used by
HashMap/RadixMap. Releasing a Map leaf into its source group normally keeps those
fragments out of the target's allocator. The existing `trim_group` capability can
return bounded free fragments to the shared allocator, after which target
allocation initializes and owns the reused blocks normally. This is a feasible
first reuse experiment, with extra allocator work measured explicitly. It is
not a general zero-copy ownership handoff. A direct group/pool handoff would
need to update owner identities, descriptor membership, control ownership,
accounting and cached admissions coherently; no such API currently exists.

Relevant code:

- `storage/placement.rs`: group ownership, source-local free heads, bounded trim,
  live/reserved accounting and return to shared allocation.
- `storage/pool.rs`: control/slab ownership and per-resource pool registry.
- `storage/graph.rs`: incoming edge multiplicities, source-owned retention edges
  and reverse incoming links.
- `storage.rs`: allocation headers/list membership, `free_member`, descriptor and
  block cache invalidation. `StoreWrite` has no ownership-transfer primitive.

## Smallest feasible experiment

After final qualification of the selected path, a separate research patch could
qualify a single-Map atomic installation kernel:

1. Use a root containing one directly attached Map. Compile-check that K, old V
   and new U are reference-free, with no nested tasks or newly constructed child
   resources. Check once at the conversion boundary that the Map has exactly one
   inbound attachment. In this exact fixture the saved root field supplies that
   attachment; no other source or target aliases are admitted.
2. Call the outer converter once and give the mapper only `Fn(V) -> Result<U>`.
   Snapshot any needed source scalars before consumption. Run the flat traversal
   inside one atomic Store write scope. Existing internal `apply_atomic`
   publication machinery can be reused by the research-only harness; do not pass
   a destructive implementation through ordinary `CollectionConversion`, whose
   contract requires an unchanged source.
3. Scan each source leaf once. Start with ordinary target insertion; any sorted
   builder must independently pass the later-operation gate. Release the consumed
   leaf's index/slab only after its source values
   have been read and their target representation is safe. Capture the next
   leaf address before release. Do no per-entry tree removal or rebalance.
4. Return consumed free fragments from source groups with bounded existing trim
   operations so target allocations can actually reuse the physical space.
   Keep source branches until no cursor needs them; reclaim their remaining
   allocation list at cutover. The consuming context cannot reread destroyed
   source entries or offer staged abort after consumption starts. External queries
   can still observe the prior committed snapshot. A failure traps installation;
   IC rollback restores
   the prior executable and memory, without a Store journal.
5. Compare against the selected non-consuming streamed path and the old
   per-entry baseline. Measure total metered post-upgrade prefix, actual backing
   extents, peak allocated/reserved bytes, target shape, and the same isolated
   post-upgrade ordinary operations. Inject traps after the first, middle and
   final consumed leaf and verify restoration of the original source state,
   identities, counters and callable V1 endpoints on the actual target.

For that flat reference-free fixture, the Store's read/descriptor/block caches
are bounded and the set of created resources stays constant; there is no
per-entry child-birth list. A generic graph conversion does not inherit that
property. Its atomic tracking vectors can grow with newly created child
resources, so generalization would require the bounded transient frontier driver
and a reviewed restricted access/alias contract. It must remain installation-only
unless a separately reviewed forward-recovery/message-access contract is added.

## Whether to implement now

All measured genuine bulk policies have now been rejected for material
post-upgrade operation regressions, including a policy with matched uniform
payload growth headroom. The current candidate keeps streaming source access,
batched continuation saves and actor grouping128 while using ordinary target
insertion. Its matched repeated payload gate passes with zero slower rows and
baseline-identical memory counters. Supporting scalar artifacts also improve,
with their fixture attribution correction explicit in the adjacent report;
final integrated controls are parent/IC-owned. No rejected bulk memory saving is
accepted as a tradeoff for the measured ordinary-operation losses.

The separate actual-target 128 MiB baseline fixture exposes real copy overlap:
canister backing grows about 546.9 MB to 956.0 MB while final live allocation is
541.1 MB, but installation and rollback both succeed. Those Store measurements
do not establish replica/node peak RAM or disk. Final selected-source large
qualification is recorded in the adjacent upgrade report and the IC lane.

That pressure supports a future controlled flat-map reuse probe; it does not
justify silently restricting legal converter reads or aliases. Consuming reuse
has allocator and ownership costs that could erase its memory benefit or slow
installation. The implementation remains deferred, with the explicit narrow
contract above as the next experiment. It does not solve arbitrary-size rewrites
beyond an installation's finite IC instruction and stable-page budgets.
