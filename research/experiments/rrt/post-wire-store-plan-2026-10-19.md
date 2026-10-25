# Next Store experiment after Wire

Recommend one Store-owned typed region behind each existing opaque Takt engine
module. Keep its private execution/node indexes and records in that region,
access records through scoped typed views, and trace local links instead of
maintaining a Store resource edge for every internal owning relationship. Reuse
the retained tracing mechanism; do not create another heap or another workflow
interpreter. Implementation is being tried in the isolated `experiment/typed-region`
worktree; it is not selected production code or a measured speed improvement.

The [first dynamic-region native screen](typed-region-native-screen-2026-10-19.md)
now identifies costs in that initial implementation: scalar workloads
are 6.33 times slower, and owned byte/string workloads are near parity after
charging collection. The isolated core passes its focused correctness checks,
but its allocation, metadata and collector costs remain substantial. The current
selection target is the complete 16-canister heavy RRT workload; the native
screen alone does not establish that workload's outcome. Finish the Takt
integration and compare with a fresh, matched sixteen-canister run of the
selected control artifacts. The [fresh matched sixteen-canister controls](heavy16-controls-2026-10-19.md)
are now measured, including a separate normal publication/maintenance tail:
534.81 billion total instructions for selected RRT versus 202.44 billion for
Motoko. The isolated integration combines the region, Takt carrier changes and
batched collector access at `51756ba9`. Its [first actual heavy16 result](typed-region-heavy16-first-2026-10-19.md)
is a regression: 1.687 trillion instructions and 270 rounds versus the selected
control's 534.81 billion and 86 rounds including publication. Do not select that
shape for main. The [combined allocation/metadata and access batching experiment](typed-region-heavy16-2026-10-19.md)
reduces that result to 1.277 trillion instructions and 224 rounds, still worse
than the selected Store. Coarse allocation pages with reusable local slots are
the next isolated candidate. The first dynamic layout also passes
[ten actual IC lifecycle checks](typed-region-lifecycle-2026-10-19.md), including
KEEP, contract rejection and reuse rollback. That evidence applies to `51756ba9`,
not the subsequent batching or slab-layout changes.
These native measurements include an
AVL-versus-native-B-tree difference and are not IC instruction measurements.

## Lifetime units in the benchmark

The Fourcans root constructs long-lived Reactor, Rechain and shared Takt runtime
attachments. `bench/fourcans/src/flows/memory/v1.rs` also constructs seven typed
engine memories, one per workflow definition; startup binds their transient
services once. A workflow **execution** is not another module. `Engine::send`
in `crates/cdk-rsx-takt/src/engine.rs` inserts an `Execution` record into its
engine's executions map and creates a node map for that execution. Steps are
records in the node map, not opaque module attachments. Payload slots and nested
collections still create allocation and ownership work below that boundary.

The proposed region belongs to the long-lived typed engine. All its executions,
nodes and local payloads share it; completion unlinks records and collection
reuses their storage. Do not create a region per execution or step, and do not
change the example to artificial module churn. Root composition and the
application's existing module lifetimes stay unchanged. This distinction follows
the current source; it does not claim the existing per-execution collection
allocation is free.

## Cost and implementation boundaries

The matched Wire heavy run spends 407,265,669,292 of 548,096,775,754 instructions
inside `reactor_turn` (74.3%). Its public `start` total is 94,103,059,168. These
whole-entry counts include workflow interpretation, reducers, Store, allocation,
serialization, executor work and IC memory tracking. They do not identify a
407 billion instruction Store cost. The [Wire qualification](ic-wire-heavy8-2026-10-19.md)
pins the actual work, artifacts and callback closure. The later archive upgrade
hook is a separate source change without a performance claim.

The concrete duplication is in the current load/change/save interface:

| Source path | Work still performed |
| --- | --- |
| `takt/src/engine.rs`: `process`, `run_one` | Load an execution and node into owned values, change them, then replace the node and conditionally publish execution progress. |
| `receive_address` → `apply_reply` → `clear_address` | Each resolves the execution/node through `locate_key` or `locate_entry`. The successful path publishes the reply state and later publishes the cleared address. User reply code runs between some of these operations, so replacing all lookups with a cached address would be incorrect. |
| `collections/retained/native_map.rs`: `get`, `put`, `replace` | Copy a complete native slot and lift it; later lower a complete value before consulting the current index. The latter ordering protects custom lowerer/reentry semantics. |
| `collections/retained/map/indirect.rs`: `assign` | Look up the key again, read the old slot, compare owning references, apply changes, write the new slot and publish a descriptor revision. The selected no-return mapper removes the discarded result copy, not these operations. |
| `store/retained.rs`: `ReferenceChanges`; `storage/graph.rs`: `retain_resource` | Changed references require visitation, canonical cancellation and positive-before-negative publication. Retaining an edge admits source/target descriptors, looks up its edge path and changes counts/revisions; a new edge may allocate a leaf/branch. Unchanged-reference replacement can already skip that edge work. |

The first three paths are in `rrt/crates/cdk-rsx-takt`; the collection and Store
paths are in `ver1/crates`. The exact inspected bytes are recorded in
[source pins](qualification/post-wire-store-plan-2026-10-19/source-pins.json).
Current heads already use one-resource `NativeMap` private value slots rather
than separate head Cells. This proposal targets their remaining access and
ownership machinery, not the already removed Cell resource.

The region should admit its opaque module/resource anchor once per command.
Compiled layout metadata should identify record fields, pointer arrays and blob
leaves. A private local link needs a saved generation and type; it is not an
independent authority. A scoped view should lend the current record directly and
publish its collector dirty barrier once, avoiding a complete lift/lower and
old/new owning multiset for local links. Indexes must themselves be persisted
inside the region: an ordinary heap map cannot become the durable authority.
Application services retain ordinary scoped methods without receiving Store
arguments or actor root paths.

Start at `execution_entry`/`node_entry` and `save_execution`/`save_node`, with the
existing transition implementation remaining authoritative. The useful change
is a direct record view, not merely a new adapter that still returns and saves
the same complete owned head. End every loan before `def.step`, `def.reply`,
custom lowering, service reentry, allocation that could relocate storage, or
await. Reacquire current logical identities afterward. Ready order, deadline
priority, physical callback accounting, retry bytes and Reactor budgets stay at
their present boundaries. Lower operation cost may legitimately fit more
transitions within the same budget; the scheduler policy and limits stay fixed.

The existing retained prototype provides a real persistence seam:
[DURABLE.md](../../ver1/research/experiments/tracing-arena/DURABLE.md), source
`879bad5d`, actual proof `01f339e3`. One Store resource contains local objects and
saved roots, structural plans, mark/dirty frontiers and resumable sweep state.
Its nine actual IC checks cover aliases/cycles, changed-binary KEEP during mark
and sweep, trace-contract rejection and late rollback. It does not prove a
general Takt backend: capacity is 512 objects, payload extents are 512 bytes,
pointer-bearing publication is trusted unsafe, and growth/progress and ordinary
per-object weak death are explicitly omitted. The native speed ratios are not
an IC forecast.

Three design requirements must be resolved before that seam can replace storage:

1. **Private access and lifetime.** Public execution/visit lookup must become
   absent immediately on logical removal. A still allocated generation is not
   permission to resurrect an unreachable object. Region-local IDs must remain
   private and be reached through current indexes or an explicitly rooted frame.
   Detach/reattach and aliases must remain live correctly, including a captured
   head removed by completion. Module revocation must deny new commands without
   waiting for sweep. Current Store finalization retires directly touched
   disposable resources with zero inbound edges at scope end; descendant edges
   persist until bounded reclamation releases them. Preserve that concrete
   publication/handle behavior without inventing an immediate transitive
   reachability guarantee.
2. **Generic payload boundaries.** `Node`, `Execution` and `Task` contain
   `ValueSlot<D>`, `ValueSlot<E>`, saved requests and owning collections. Generic
   `D`/`E` can themselves own ordinary Store resources. Either generate a genuinely
   pointer-closed region catalog or preserve their exact foreign owning
   publication through an explicit bridge. A generation check or a delayed pin
   cannot substitute for existing authority, multiplicity or last-alias rules.
   Any bridge accounting and final release remain charged work. The prototype
   must support the existing maximum payloads and dynamic node IDs; its fixed
   fixture capacities are not acceptable benchmark limits.
3. **Bounded persistent cleanup.** Forgetting an execution must unlink its root
   without synchronously walking every node. Save all collector cursors and
   barriers, collect only at legal safepoints, and resume after KEEP. The full
   representation/trace contract must be admitted before interpreting any saved
   record. Reject the superseded prototype layout; add no legacy reader or
   conversion. Include final tracing, sweeping and allocator work until the same
   live graph remains, rather than crediting deferred garbage as a speedup.

The older [selected coarse profile](selected-coarse-profile-2026-10-19.md)
provides reusable source hooks for NativeMap/IndirectMap, ownership, metadata,
allocation and cleanup. Its instrumented overhead was 14.88%, and it predates
compact slots, Request/origin changes and Wire; its category percentages are not
post-Wire savings estimates. Generic named Wasm function spans also miss inlined
work. The present whole-entry observer can decide a future matched heavy
experiment; it cannot separate direct-copy, edge, allocator and IC page costs.
The original source review did not run new tests or benchmarks. Subsequent
experimental implementation does not qualify the proposal until its lifecycle
and matched performance checks pass.
