# Store-cost and optional relocation audit

> Historical evidence from the earlier simulator. Its source and executable
> probes remain in Git at `a0a35cd6`; old commands below require that revision.
> The current implementation and comparison are in [hybrid](../hybrid/README.md).

Source/design review at `6f9876d3`, 2026-10-19. No production or simulator edits,
builds, or IC execution. This review supplements the
[implementation review](implementation.md) and [trace contract](../trace-spec.md).

**Verdict:** the existing results compare declared synthetic geometries; they do
not identify the best production layout. Their most important missing costs are
specific index, authority and ownership paths, not an invented constant fee for
every field access. Optional movement is feasible as collection-authored bounded
maintenance, but neither the current simulator nor current Store implements a
general relocator.

## Minimum additions that could change the ranking

These are declared limits of the current model. They become cost-model errors
only if omitted while claiming to model the corresponding production behavior.
Add each component identically to every policy, then report which changes the
ranking rather than merely adding a common cost floor.

| Addition | Actual implementation and smallest useful model | Minimal falsifier of the present placement preference |
| --- | --- | --- |
| Hard lifecycle arenas | Temporary encode/decode/exchange objects currently share the modeled allocator with retained-like state. Split these classes before affinity selection, with separate controls and free capacity. RRT reconstructs its allocator below the retained arena; startup clears only static/BSS, not the whole runtime capacity. [profile](../../../../ver1/crates/cdk-rsx-platform/src/profile.rs#L9), [allocator](../../../../ver1/crates/cdk-rsx-platform/src/wasm.rs#L374), [startup](../../../../ver1/crates/cdk-rsx-wasm/src/lib.rs#L429). | Repeat workflow/ACK and mixed traces with retained/transient backing forbidden to mix. If the winner depended on sharing scratch with a retained neighbour, its production case fails. Removing that sharing is a model boundary correction, not a different business workload. |
| Owned StateIndex paths | Current workflow access directly resolves head/node/progress IDs. Actual Takt searches an execution NativeMap, then that execution's node NativeMap, and later publishes node and changed execution progress. Add routing nodes, roots, current-key lookup, insert/remove/split work and touched value ranges for these two indexes; do not confuse the existing synthetic business index with either. [lookup](../../../../rrt/crates/cdk-rsx-takt/src/engine.rs#L135), [publication](../../../../rrt/crates/cdk-rsx-takt/src/engine.rs#L489), [step](../../../../rrt/crates/cdk-rsx-takt/src/engine.rs#L951). | Interleave admissions and visits at low/high population with the same logical steps. A layout winning on directly addressed heads can lose when shared upper index nodes and independently owned per-execution maps dominate. |
| ResourceDirectory and module admission | Add persisted resource rows, owner/module-root controls, first admission reads, mutations and reuse. Distinguish this authority directory from the simulator's allocation-segment directory. Current descriptors have 240-byte rows, 64 per page; cached descriptor/location facts and direct traversal prevent a full lookup per node. Model cache lifetime and invalidation rather than assuming either free admission or repeated full validation. [geometry](../../../../ver1/crates/cdk-rsx-store/src/storage.rs#L799), [cache](../../../../ver1/crates/cdk-rsx-store/src/storage.rs#L1086), [scoped facts](../../../../ver1/crates/cdk-rsx-store/src/storage.rs#L1392), [module admission](../../../../ver1/crates/cdk-rsx-store/src/module.rs#L420). | Place the same sparse owner/resource population behind both payload policies, then sweep hot-resource count beyond a descriptor page/cache working set. Check whether the payload win survives directory read/dirty unions and control growth. Do not charge a separate page fee when directory and payload already share a touched region. |
| Owning edges and delayed reuse | Model exact owning occurrences at resource boundaries, reference changes, touched-resource finalization and bounded edge-first reclamation. Include ordinary unchanged-reference and scalar fast paths. Logical unlink is not necessarily physical reusable space: retain retired backing until its paid cleanup step. [ReferenceChanges](../../../../ver1/crates/cdk-rsx-store/src/retained.rs#L182), [edge updates](../../../../ver1/crates/cdk-rsx-store/src/storage/graph.rs#L192), [finalization](../../../../ver1/crates/cdk-rsx-store/src/storage.rs#L3733), [reclaim](../../../../ver1/crates/cdk-rsx-store/src/storage.rs#L3850). | An owning payload shared by two records, then replaced/unlinked with cleanup budget one, should remain alive until the last ownership occurrence and reclamation permit reuse. Test whether the winning policy still wins at that larger live/retired peak. |
| Missing simple baseline | Compare globally shared 4/16 KiB size-class segments with the same compact controls, without mixed-size backing or collection partition. Current dense uses 64 KiB segments; collection-proxy also changes affinity. [policy geometry](https://github.com/Neutrinomic/cdk-rsx/blob/a0a35cd610a4ae5f3bb6919aa16da17c8df96d07/research/memory-layout/sim/policies.py#L42). | If small globally shared segments match or beat shared-compact, the evidence supports segment sizing/compact controls rather than the extra mixed-backing mechanism. |

Use representation-aware objects. NativeMap already owns its index and value
slots under **one resource**; internal nodes do not each need a ResourceId or
retention edge. Small native payload slots up to 384 bytes can be embedded in a
head; larger slots use a Cell, and embedded slots can themselves own resources.
Do not impose the previously rejected region experiment's per-value-object
overhead on the selected implementation. [IndirectMap](../../../../ver1/crates/cdk-rsx-collections/src/retained/map/indirect.rs#L1),
[ValueSlot](../../../../ver1/crates/cdk-rsx-store/src/retained/inline.rs#L83).
Likewise, ranked/leaf contracts often avoid dynamic cycle traversal; a full graph
scan on every ownership change would be a false pessimistic baseline.
[Cycle fast paths](../../../../ver1/crates/cdk-rsx-store/src/storage/graph.rs#L221).

These additions need not emulate all Rust machinery. Keep two explicit access
components, StateIndex and ResourceDirectory, and an owning-reference/free
state machine. Identify semantic queue/index controls separately from physical
allocator metadata to avoid duplicates. Stack, wrapper, codec CPU and scheduler
feedback remain declared limits; no unsupported instruction constants are
needed to test page-set rankings. A fixed-trace page saving still does not prove
more steps fit an actual IC execution budget.

## What can move without a per-access forwarding tax?

Resource identity already separates a handle from backing. ResourceId contains
Store identity, slot and serial, not a payload address. Object replacement can
allocate new backing, publish its root BlockId and revision under the **same
resource**, then release old backing. That is a reusable publication pattern,
not proof that arbitrary encoded payloads are relocatable.
[Identity](../../../../ver1/crates/cdk-rsx-store/src/identity.rs#L26),
[replacement](../../../../ver1/crates/cdk-rsx-store/src/object.rs#L260).

Native collection internals are different: Map has compressed physical node
offsets; an IndirectMap index contains private value addresses; segment directories
save BlockId and payload address. Moving a backing region without repairing
these words breaks the graph even if every ResourceId remains unchanged.
[Map links](../../../../ver1/crates/cdk-rsx-collections/src/retained/map.rs#L1),
[value addresses](../../../../ver1/crates/cdk-rsx-collections/src/retained/map/indirect.rs#L190),
[segment directory](../../../../ver1/crates/cdk-rsx-collections/src/retained/arena.rs#L25).
Store incoming ownership edges enumerate resources, **not all incoming physical
pointers**. A mover must obtain the latter from the collection's representation,
including root/parent links, value-index entries, directories and any applicable
address-bearing cursors/hints. Unknown/custom address-bearing values stay pinned.

The cheapest credible first mover is an opted-in object or a small complete
collection rebuild under its existing resource identity. The collection supplies
the traversal, layout validation and pointer repair; the allocator supplies legal
destination extents. Leave admitted traversal direct after cutover. Do not add a
universal handle lookup on normal field reads merely to enable maintenance.

## Optional bounded maintenance protocol

1. **Choose using available information.** Occupancy can justify evacuation for
   reusable capacity. Better workflow locality requires observed or declared
   co-access information, whose collection/search cost is paid. Packing cold
   survivors tightly can worsen hot working sets; density and locality are
   separate objectives. Do not inspect future trace events.
2. **Reach a genuine safepoint.** End byte loans, private cursors and staged raw
   address use before moving, allocating or reconciling references. Current
   direct arena loans prohibit growth/reentry and private links cannot survive
   relocation. Being between awaits alone is insufficient.
   [Read loan](../../../../ver1/crates/cdk-rsx-store/src/storage.rs#L159),
   [private links](../../../../ver1/crates/cdk-rsx-store/src/storage.rs#L237),
   [mutation loan](../../../../ver1/crates/cdk-rsx-store/src/storage.rs#L531).
3. **Copy, repair, publish, invalidate, release.** Initialize the destination;
   repair every actual physical incoming link or rebuild a complete private
   subgraph; publish its root/control changes; invalidate affected address,
   revision and immutable-origin facts; only then reclaim old ranges. Fresh
   incarnations must deny stale allocations. A byte relocation must not invent
   extra logical ownership or release a live neighbour in shared backing.
4. **Make large work resumable.** Every committed slice must leave a valid graph.
   Options are a bounded collection pause or explicit mutation barriers/deltas
   while copying; their blocked work or extra writes must be measured. A source
   update between slices cannot silently disappear. Persist cursor, source
   revision and source/target ownership; define abort, module detach and schema
   upgrade behavior. IC rollback protects one execution, not all earlier slices.
5. **Keep module upgrades independent.** Shared allocator backing must not force
   a converter to inspect sibling business state. Existing compiled conversion
   adapters and persisted cursors offer a design vocabulary, but their frozen
   source/new-target and cutover rules are not automatically live-compaction
   rules. A new ResourceId is not interchangeable with the old one when aliases
   exist. [Conversion boundary](../../../../ver1/crates/cdk-rsx-store/src/module/upgrade.rs#L25),
   [cutover](../../../../ver1/crates/cdk-rsx-store/src/module/migration.rs#L1373).

## Charge maintenance M before claiming a win

Record candidate scans, source reads, destination initialization/writes, pointer
repair, control publication/invalidation and old-backing cleanup in ordinary
bounded maintenance executions. Include continuation/scheduler accesses, failed
candidates, stale-copy retries and work discarded after mutation or an aborted
attempt. Source and destination share each execution's normal page unions;
neither copy bytes nor per-object page fees should be added again.

Report maintenance page cost M separately from unknown CPU cost, and compare
subsequent application page savings S over an explicitly finite horizon. S > M
is necessary for a page-cost benefit, not proof of an instruction or latency win.
Report bytes moved, incoming links repaired, live old+new peak, pinned bytes,
retired/not-reusable bytes, largest maintenance slice, foreground work displaced
temporarily and remaining debt. A horizon ending before cleanup must retain that
debt. Emptying a region makes capacity reusable; it does not undo Wasm growth.

## Classification and minimal rejection tests

| Class | Finding / smallest discriminating test |
| --- | --- |
| Declared limit | Current one-arena, directly addressed-head, immediate-free traces are broader/simpler than current Store. Run the three cost components above before calling a production layout best; this review found no new allocator correctness defect in the frozen comparison. |
| Cost-model bug if introduced | A mover gets free scans/copies/repair, reuses storage with a live alias, or reports changed application work as a saving. A two-parent shared target plus a pinned neighbour and slot reuse must expose each omission; two logical parents alone are not a physical incoming-link inventory. |
| Future hypothesis | Same-identity relocation improves density or co-access locality enough to repay M. Test mixed short/long lifetimes, a hot/cold phase reversal and a finite run ending just after movement; a policy that pays but never recovers its cost loses. |
| Safety rejection, not a performance knob | Pause/reopen after each relocation slice, then mutate, detach or upgrade the owner. Check current references, exact aliases, valid saved cursor and no cross-lifecycle allocation reuse. Simulation can reject an invalid protocol; it cannot qualify actual KEEP/rollback or Rust loan safety. |

Keep maintenance behind normal collection APIs and bounded shared-scheduler work.
Applications should not pass physical IDs, repair pointers or invoke GC manually.
Optional hints may change placement cost only; root composition, ownership and
independent upgrades must remain correct when hints are wrong.
