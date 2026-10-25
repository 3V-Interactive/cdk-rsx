# A Store organized around execution working sets

## Abstract

The Internet Computer charges instructions when an execution first accesses or
dirties a tracked memory region. In the checked IC and PocketIC versions this
region is an absolutely aligned 64 KiB interval. Reducing object size or pointer
instructions alone does not minimize this cost: a small operation can touch
many regions through collection indexes, values, allocation controls and
ownership records. Conversely, objects belonging to different collections can
share an access charge when an execution needs them together.

This paper proposes a placement layer beneath RSX Store that allocates physical
regions, packs related allocations within them, and keeps frequently used
controls compact. Logical ownership, module privacy, typed collection APIs and
root upgrades remain independent of physical placement. Placement has two
dimensions: the role and lifetime of data, and the operations likely to access
it together. The kernel manages placement and allocation; admitted collection
operations retain direct access rather than paying a universal pointer-directory
lookup for every field access.

**Status: recorded placement model and candidate experiments.** The
current kernel is described in [the architecture guide](../../../docs/kernel.md). The combined design
is implemented in a Python allocator simulation and compared on identical
logical traces. This does not establish an IC speedup or a safe production
upgrade format. Peer reviews,
model code and results belong in
this [experiment directory](README.md).
The [native PocketIC experiment](../2026-10-19-page-locality/README.md)
tests narrower runtime-segment and retained-slab changes against real Heavy16.
It does not implement or qualify the entire proposed placement layer.

Current engine terminology is **Nyxus** for persistent heap and **Hylix** for
stable memory. Both already compose through private Memory declarations beneath
one root; a service can own memories using both engines at any attachment depth.
This placement paper remains a proposal, and its historical measurements/model
labels keep their original physical-memory terminology.

## 1. Objective and constraints

The objective is more useful workflow steps and reducer commits per execution
budget, with predictable memory growth and concise application code. The target
includes RRT-like applications: small mutable workflow records, ready queues,
batched transport, delayed replies, and reducers that access potentially large
business collections. Workflow machinery and business data have different
working sets. Neither is assumed to dominate every application.

The intended business-state workload includes several long-lived ledger-like
B+trees occupying 2–4 GiB of heap per canister. Use that as an aggregate target
initially, and sweep individual-map sizes. It is not represented by merely
reserving a large unused address range: routing nodes, leaves, values, population
history and touched key paths must reflect the live population. Test transfers
and other multi-key commits alongside workflow/transport activity, with uniform,
hot-account and nearby-key access, updates, inserts and occasional splits.
Report payload size, node occupancy, allocated capacity and high-water separately.
The separate ledger model represents this population sparsely on the host,
while accounting for the full live node/value slots and allocation metadata.
The 2/4 GiB targets mean occupied native slot capacity, not business payload
bytes or an empty reserved address span. The simpler RRT index remains a
separate workload; neither model qualifies production performance.

Preserve these properties:

- One attached root graph; opaque, independently versioned module memories.
- Transient services can use their memories without knowing their root path.
- Pluggable collections keep their algorithms and typed views.
- Nyxus and Hylix remain explicit engine choices per Memory declaration.
- The IC supplies execution rollback; no second transaction journal is added.
- Static layout, schema, policy and alignment facts are checked during build.
- Runtime checks remain where actual lifetime, bounds or identity can change.
- No automatic full-graph scan or compaction on each call.
- No legacy kernel format is preserved merely for prototype compatibility.

Physical proximity must not grant access authority or merge object lifetimes.
Modules sharing a region still upgrade their own memory without reading sibling
state. Reclaiming an object cannot reclaim live neighbours from another module.

## 2. Cost model and the correct optimization unit

For heap accesses in a successful execution e, define A(e) as the set of
64 KiB regions accessed by reads or writes and D(e) as those written. For the
checked Linux IC configuration, the pinned logical charge model is:

`P(e) = 80,000 × (|A(e)| + |D(e)|)`.

Writes imply access. The first read is a distinct event from first access: a
write can precede the first read. Counts reset at a new physical execution,
including a callback or self-call, rather than at every function or workflow
step. A DTS continuation keeps the same execution's tracking state. Ordinary
query API executions track accesses without dirty tracking; stateful/composite
query executions track both. Neither query mode is in the first model.
The tracker debits the instruction balance; a page fault is not itself an
immediate out-of-budget trap or scheduling yield. Any later budget-feedback
simulation must represent actual metering checkpoints and safe yield boundaries.

This model is not a complete instruction count. Ordinary Wasm work, allocation,
codec operations and system-call copying remain additional costs. Logical
write ranges are not an exact fault oracle: identical-source/destination copies
can avoid an actual dirty charge. Stable memory has separate address and quota
accounting; when every requested 4 KiB page has been neither read nor written
in this execution, its first-access helper can bypass the native stable mapping
charge while the destination heap remains tracked. Never price stable
memory by applying the heap formula blindly. See
[the pinned source and calibration](../page-profiling/README.md).

The optimization unit is the **set of objects accessed within one execution**.
A workflow's steps can span many executions; grouping by workflow identity is
only useful when it predicts those sets. A turn processing many different
workflows may benefit more from dense status records than from one private
region per workflow. An entire application workload is a distribution of these
execution working sets, not one permanently warm region.

For policy L, minimize `Σ_e P(e, L)` subject to explicit memory and active-bin
bounds. Report memory, metadata operations and tail execution footprints
alongside this objective rather than inventing a conversion between bytes and
instructions. In a fixed population, each execution defines two sets of objects:
all accessed objects and the written subset. Placement pays for the number of
regions intersecting each set. This is a hypergraph-connectivity objective;
pairwise co-access scores are only a heuristic. Dynamic allocation, range
crossings and policy-created metadata still require full trace replay.

## 3. Implemented Store boundary and historical probes

The current Store has one module tree and shared main-memory page authority.
Nyxus uses explicit retained allocation; its
[Map and Set](../../../ver1/crates/cdk-rsx-collections/src/nyxus/collections.rs)
wrap the standard-library B-trees with the Nyxus allocator. Their current
implementation does not provide the removed encoded engine's resource-owned
allocation groups, height-based node pools or native HashMap. Runtime allocation
has compact slab controls and codec placement preferences. Hylix has separate
stable64 allocation and coherent byte buffering. See the
[engine guide](../../../docs/engines.md) for the implemented boundary.

Shared page authority and compact allocations do not infer module/workflow
affinity or co-locate collections used by one operation. The model below
explores absolute charged-region placement; its dense tree pools are simulated
policies, not a description of the current native collection implementation.

The earlier instrumented Heavy16 profiler records no stable accesses in the selected native
retained RRT and ordinary-heap HRRT cases. It points to state traversal,
publication, allocation and destruction as candidates. Its instrumentation
changes batching and scheduling substantially, and it records no object
addresses. It cannot establish a production co-access graph or an avoidable fee
count. [Source interpretation](../rrt/page-access-hotspots-2026-10-19.md).

A frozen native host trace measured an ordinary, uninstrumented RRT artifact.
In that complete matched Heavy16 control, heap page charges are 131.53 billion
of 528.37 billion instructions (24.89%). Workflow self-turns account for
384.95 billion instructions, of which 9.28% are heap page charges; admission
has a much higher 77.23% share. Thus locality can improve admission and callback
costs, but eliminating heap page charges alone cannot eliminate the workload's
dominant compute cost. The native host trace does not identify which Store,
codec or workflow operations account for that remainder. Trace-on/off runs
have identical full progress, cycles, latency and final memory. Detailed
candidate captures use a bounded execution-start window; their work mixes can
differ and their page shares are not whole-workload estimates. Heavy16's small
reducers also leave the 2–4 GiB business-map target unqualified.

The first runtime-segment Rust candidate was rejected as a general SDK change.
Against an exact-source control it reduces finished Heavy16 execution instructions
by 0.81%, while increasing heap page charges by 2.18%; populated SDK applications
regress by 28–46%. Its compact metadata and size-class segments therefore do not
reproduce the model's locality gain in actual SDK layouts. The model remains
useful for selecting hypotheses, but measured absolute addresses, first-segment
capacity and application regressions decide production selection. Smaller first
retained slabs also save memory without improving Heavy16 completion time.
Short native traces isolate the runtime candidate's regression: one retained
preview adds three accessed-and-dirty regions (480,000 instructions), while
stable transfer and preview add four (640,000). Their non-page instruction
counts slightly improve. A replacement must improve the actual physical working
set as well as remove redundant allocation representations; deleting an older
backend without changing this placement would not solve those cases.

## 4. Proposed region organization

Heap and stable memory have separate region spaces. Here an absolute address
means a byte offset from the start of its Wasm linear memory, not a host virtual
address or an offset from an allocator's arena. Region number is
`floor(offset / 65,536)`. All heap arenas and runtime buffers in one canister
share that heap region space and its per-execution tracking sets; stable offsets
belong to the separate stable space. Platform startup and protected runtime areas
constrain which regions can be managed. Alignment includes each arena's offset.

Retention policy is a hard boundary above optional affinity. Current KEEP startup
resets/replays the protected static prefix and recovers old transient page
ownership; it does not zero the old runtime payload. Nyxus and runtime allocation
own disjoint page runs from one shared provider, without fixed payload quotas.
Retained allocations remain pinned in their owned pages. The model's retained
and transient arena labels distinguish lifetimes; they do not describe separate
fixed production address arenas. Any proposal sharing backing across those
lifetimes needs an explicit startup/recovery proof, not just a placement hint.

A region contains many slots or variable-sized extents. Small objects do not
receive 64 KiB each. Large objects use explicitly tracked multi-region runs.
Suballocation must account for headers and alignment padding when determining
whether a hot object crosses a boundary. Unused aligned padding is real reserved
capacity and must appear in measurements.

| Role | Likely policy | Main tradeoff |
| --- | --- | --- |
| Shared control and directory | Compact tables, bounded levels, lazy growth | A directory lookup can add a region touch |
| Search routing | Dense roots/upper nodes and key-only routes | Separating every value hurts small successful lookups |
| Active mutable records | Small slots grouped by useful execution affinity | Too many affinities leave partially occupied regions |
| Transport headers and queues | Pack headers separately from large bodies; reuse by lifetime | Delayed ACKs pin some objects longer than others |
| Bulk payload and history | Append-friendly or size-classed regions | Scans and random reads want different placement |

The role is a policy input, not a mandatory five-way partition. Small hot values
may stay inline with keys. A small module may share regions with other modules.
Policies should be judged against a dense shared allocator, not only against a
deliberately wasteful one-region-per-object baseline.

Equal-size pooling alone does not implement this proposal. A workflow head,
queue entry and transport header may belong to different size classes but be
accessed together. A two-level allocator can pack several small size-class
subslabs into one aligned backing region. The backing's placement key excludes
size class; the subslab's free-list key includes it. This permits mixed-size,
cross-collection packing while retaining cheap fixed-size slot reuse.

An explicit backing container is not required to share a charge. A sequential
allocator using small shared segments can place several segments within the
same absolute 64 KiB interval without a separate backing header or summary.
It must be a control in the experiment. The charged interval constrains the
objective; it does not prescribe the allocator's object or segment size.

The selected combined model uses shared sequential 4 KiB segments for strides
up to 1 KiB, 16 KiB for strides up to 8 KiB, and 64 KiB above that. Declared tree
nodes instead use dense 64 KiB segments. Larger objects reserve an adequate
multi-region extent. These are allocator choices, not additional IC charging
units. They share compact allocation controls; there is no extra mixed-backing
container, backing-header scan or mirrored occupancy summary. The controls are
`dense` (64 KiB throughout) and `segmented` (small geometry throughout). All
three use the same metadata implementation and receive the same allocation
labels. `hybrid` changes geometry only for declared tree nodes. Segments at least
64 KiB are absolutely 64 KiB aligned; smaller ones are sequentially eight-byte
aligned. Sharing is by lifecycle arena, stride and segment capacity, so a pool
request does not partition identical geometries unnecessarily.

## 5. Default sharing and optional placement domains

The implemented model needs only a hard lifecycle arena (`retained` or
`transient`) and a pool request (`shared` or `tree`). A collection declares tree
nodes; ordinary application objects use shared pools automatically. Allocation
labels such as owner and collection remain useful for diagnostics but do not
create private regions. No workflow-specific cohort, predicted free timestamp
or application hint is required. All three policies preserve both lifecycle
arenas.

The broader domain ideas below remain future experiments, not active policies.
A placement domain expresses likely co-use without changing ownership. Several
collections may opt into the same domain. A domain can combine an application
shard or operation family with a broad lifetime class. It does not necessarily
own one region, reserve memory eagerly, or define a new canister memory slot.

For a workflow turn, execution heads, node status, ready-queue entries and small
outgoing headers are candidates for shared placement. Large frame bodies and
history can remain elsewhere. For a reducer, an account index, balances and
small reservation records may form another domain. Shared data used by several
operations must not be copied merely to satisfy each domain: a compact shared
hot area or one chosen placement may be better.

An online policy may use information available when an object is created:
declared role, resource, application shard, allocation size and expected lifetime.
It cannot use future accesses unless explicitly presented as an offline oracle.
Fallback placement must remain correct when a hint is wrong. Bound the number
of open domains/size classes and permit shared overflow to prevent a large
number of small workflows from wasting a region each.

The bound applies to the entire product of cohort, role, size and lifetime,
not merely the number of named domains. Broad lifetime classes are allocation-
time expectations, never the future free timestamp. A bounded allocation epoch
is another candidate hint: objects admitted together may advance together even
across owners. Delayed replies and interleaving can destroy that relationship,
so epochs must be compared against semantic domains and a dense shared default.
Rollover must not reset a region with live occupants.

The initial proposal does not reorder execution, peer delivery, reducer commits
or workflow transitions for locality. Scheduling is held fixed when comparing
placement. A later scheduling study must preserve ordering and fairness and be
reported independently.

## 6. Direct access, directories and metadata

Existing typed handles continue to identify resources and objects independently
of public physical addresses. A scope resolves and validates what it needs,
then collection traversal follows admitted offsets directly. A dense directory
is useful only if its saved touches exceed the lookups, writes and storage it
adds. Every simulated directory and allocation-control access must be counted.

Region-local controls can keep free-slot selection and occupancy close to data.
A compact shared index locates available regions. Choosing between local and
central metadata is an experimental question: local controls can add a region
touch, while a growing central table can scatter every allocation across several
regions. Object/resource headers and reference bookkeeping remain costs to
account for; calling them metadata does not make them free.

All those accesses enter the same physical read/access/dirty sets as payload
accesses. Separately reported metadata counts overlap with payload counts and
must not be priced and added independently. State the available-region lookup,
full/empty-region update and fallback algorithms, rather than assuming a free
constant-time placement oracle.

Compact controls can matter more than the search's asymptotic complexity. The
earlier controlled experiment replaced scattered backing-header scans with
adjacent summaries while preserving payload addresses and probe order. The
selected model goes further structurally: compact segment descriptors and
size-class heads are the authoritative controls, with no mirrored local header.
Full segments leave allocation availability lists; frees restore availability.
A direct payload read does not traverse this metadata.

Metadata must scale with the real population. A 4 GiB heap cannot assume a
512-row summary bank or a single permanently hot directory. Paged descriptors
reserve real bytes and model address lookup, new-page publication, list-head
changes and neighbour writes. Only rows actually used during the execution
enter its charged sets; cold population still consumes metadata capacity.
Sparse host representation cannot erase these costs. Descriptor reuse must not
invalidate live neighbours, and a freed slot's intrusive link occupies existing
slot-header bytes rather than imaginary free metadata.

The kernel must not route every byte read through a generic object lookup.
Physical placement is chiefly an allocation decision. Collection implementations
may retain direct links where their checked lifetime permits it. Relocating such
objects requires repairing links or an additional indirection scheme, so automatic
movement is not part of the first proposal.

Thus "through the memory kernel" means that managed allocations obtain space
under its placement and lifetime rules. It does not mean intercepting each CPU
load/store. Compiler-generated stack accesses, unmanaged Rust allocations and
system-call buffers need separate coverage before attributing a complete
endpoint's footprint to this layer.

## 7. Lifetime, growth and upgrades

Free individual objects and reuse space within their domains. Release a region
only after all occupants are dead. A short-lived frame sharing a region with a
long-lived workflow does not justify a region-wide reset. Model mixed lifetimes,
delayed ACKs, abandoned-but-retained work, tombstones and churn explicitly.
Capacity reserved by a memory backing is distinct from live bytes and reusable
free bytes; returning a region to an allocator does not shrink Wasm memory.

The first candidate can leave existing addresses fixed and use the policy for
new allocations. No general garbage collector or relocating collector is required
for that experiment. This does not remove the current ownership/reclamation
obligations; a later coarser lifetime design needs a separate safety argument.
This is a nonmoving policy within an image, not a requirement to retain readers
or migrations for abandoned prototype allocator formats.

Root and child schema conversions retain their existing explicit composition.
Saved region/object geometry must be recognized before dereferencing it after
upgrade. Physical co-location cannot require a child converter to read sibling
memory. In a future selected format, region retirement and migration bookkeeping
must be restart-safe under the supported IC lifecycle; simulation alone does not
qualify those guarantees.

### Optional incremental maintenance

A later design may add demand-scheduled or periodic maintenance that evacuates
sparsely occupied regions, reuses the emptied backing, or improves demonstrated
co-access locality. These are distinct objectives: packing live bytes more
tightly does not automatically group the objects used by a particular turn.
The nonmoving simulator is the control for that experiment, not a requirement
that the eventual Store never move data.

Existing stable resource identities offer a useful boundary: a resource can
keep its public identity while its physical root changes. Movement must still
be explicitly supported by the object or collection representation. Native
collections contain private physical offsets; copying an arbitrary region would
leave invalid links. A collection-authored relocation or rebuild operation must
repair those links, preserve aliases and ownership, publish the replacement,
invalidate affected cached addresses, and only then release the old backing.
Arbitrary third-party payloads cannot be assumed relocatable.

Maintenance runs as bounded ordinary IC executions through the shared scheduler.
It has no concurrent background thread or free execution budget. Move outside
active byte loans and borrowed views. Each committed batch must leave valid
references; a larger resumable rebuild needs explicit mutation coordination,
forwarding or a collection pause. A trap rolls back the current batch, not the
previously committed batches. Saved progress and temporary source/target
coexistence therefore belong in both the design and its memory accounting.

Evaluate total cost over a stated horizon: maintenance scans, source reads,
destination writes, link repairs, control updates and any continuing forwarding
cost, plus subsequent application work. Compare this with the same work without
movement. Use only occupancy or locality information actually available at the
decision point; collecting a live access profile is itself paid work. Report
worst maintenance-message cost, temporary capacity and foreground delay along
with aggregate savings. Emptying a region makes it reusable; it does not shrink
the already grown Wasm memory. The current simulation implements no mover and
makes no measured claim about this extension.

## 8. Developer experience

The ordinary module API should remain unchanged. Default policies provide useful
packing without annotations. An optional module-level or constructor-level
placement declaration may join related memories; field-level roles can be inferred
from collection definitions where appropriate. Generated bindings propagate the
placement intent, so business methods do not pass allocator arguments or numeric
region IDs. This is a proposed authoring capability, not a promised macro syntax.

Placement hints affect performance, not program meaning or access authority.
Build-time checks can validate class geometry and declared policy bounds; runtime
allocation still handles available capacity and object lifetimes. Defaults should
remain competitive when no application supplies hints.

## 9. Simulation before implementation

Use a small deterministic Python discrete-event/trace model. A standard event
queue or SimPy can express arrivals, ready work, transport batches and delayed
ACKs without executing Wasm. Keep the event generator separate from the placement
model so every policy replays the same reads, writes, allocations and frees.
No runtime Rust implementation or PocketIC build is needed at this stage.

Each logical object records size, owner, collection, role, lifecycle arena,
pool request and lifetime. Each operation records its canister, physical
execution, object and byte range. Canisters have independent memory spaces.
Retained and transient objects occupy disjoint extents but use one shared set of
heap tracking regions per canister execution. All policy comparisons preserve
the same logical actions and final live-object set.

Setup population is excluded from steady-state charges but remains fully live.
The `populate` event compresses a sequence of ordinary allocations in the host
model; canonical object IDs, payload addresses, occupied slots, partial tails
and allocator controls must match the materialized sequence. Later reads do not
allocate or initialize previously cold objects. A small explicit oracle checks
this equivalence before the same representation is used at GiB scale. Mutable
B+tree node and value exceptions are represented individually. This is a host
simulation optimization, not lazy population of the canister.

Allocation initializes its logical payload once, in the placement engine; the
workload does not add duplicate initialization writes. Reserving unused capacity
or growing Wasm memory does not imply touching all its bytes. Reads, writes,
copies, allocation and retirement share the same execution tracking sets.

There are two workload families:

- RRT-shaped workflow turns, batched transport, delayed ACKs and indexed reducer
  operations. The generator retains its documented simplified engine paths and
  fixed work-per-turn scheduling. It is not a trace of complete heavy16 costs.
- Three populated ledger B+trees, with uniform or hot-account multi-key
  transactions, single and batched calls, growth/splits and bounded churn.
  An optional small runtime overlay supplies ingress, a self-call receiver and
  a reply callback with retained records and transient codec buffers. It does
  not claim to reproduce all RRT scheduling or ownership machinery.

Compare `dense`, `segmented` and `hybrid` under matched seeds, absolute offsets,
initial populations and semantic work. The old explicit backing and cohort
policies have been removed; their results remain historical evidence. Tests
should exercise the current design, not preserve previous prototype APIs or
trace hashes for compatibility.

Report per-execution and aggregate 4 KiB/64 KiB read/access/dirty sets, modeled
page charges, metadata touches, copied/initialized bytes, allocation/free counts,
live bytes, occupied regions, reserved/high-water bytes and unused capacity.
Count region headers, allocation directories, initialization and reuse. Track
repeated touches across executions rather than treating the whole run as warm.

Use fixed-trace comparisons first. An optional budget-feedback simulation may
vary how many steps fit in a turn using explicit assumed non-page costs; report
it separately as sensitivity analysis, never as measured instructions/sec.
Recompute touched sets after each synthetic execution boundary. A policy that
only wins with unrealistic metadata or free allocation is rejected.

## 10. Peer review and decision criteria

Review independently: current-code fit and upgrade safety; IC cost boundaries;
placement theory and adverse cases; simulation correctness and workload fidelity.
Keep raw compact results, deterministic seeds, configuration and reproduction
commands. Small tests must check crossing boundaries, deduplication, write-before-
read, new-execution reset, independent canister spaces, reuse and no overlapping
live allocations. A second reviewer should reproduce selected results.

Select policies by a tradeoff curve: page charges, tail execution footprint,
metadata work and reserved memory. Average savings cannot hide worst-case growth
or erase an important workload regression. Establish whether gains come from
alignment, placement, fewer metadata touches or an accidental change in work.
No absolute throughput claim follows from the simulation.

A promising result would justify one isolated allocator prototype, followed by
native safety tests and ordinary matched IC benchmarks, including root upgrades
and reclamation. Until then, the current Store remains authoritative. The
placement proposal should change when the simulations or peer reviews expose a
better design; it is not a fixed implementation contract.

## 11. Historical findings that selected this design

The initial draft was committed as `ca08adad` before review. Independent
implementation, IC-accounting and theory reviews sharpened the physical metadata
model, mixed-size packing, lifetime constraints and execution boundaries. A
second [argument](reviews/region-argument.md) and
[counterargument](reviews/region-counterargument.md)
examined primary allocator papers, then challenged the next experiment. Their
disagreement changed the experiment: compact metadata was tested before adding
an availability index or stronger affinity hints.

The papers contribute mechanisms rather than IC performance claims. For example,
[mimalloc's full-page lists, §3.4](https://www.microsoft.com/en-us/research/wp-content/uploads/2019/06/mimalloc-tr-v1.pdf)
avoid repeatedly traversing full pages, while
[Vmem's external boundary tags, §4.4.1](https://www.usenix.org/legacy/event/usenix01/full_papers/bonwick/bonwick_html/)
separate allocation controls from managed resources. On this target, keeping the
controls in fewer charged regions can matter even without reducing the number
of comparisons. The reviews document further work on regions, reaps, bitmap
allocation and allocation-time locality hints, including their limits here.

The first-study comparison below uses seed 1 and the same bounded cleanup budget
of 32 within each row. Values are **millions of modeled heap page-surcharge
instructions for the complete synthetic trace**, not measured IC instructions
or per-operation costs. Each row has different logical work and must not be
summed into a universal score. The large case has 100,000 business records over
two canisters and a common 128 KiB directory; other rows use 64 KiB directories.

| Synthetic workload | Dense shared slabs | Mixed-size packed backings | Same packing, compact summaries |
| --- | ---: | ---: | ---: |
| Workflow turns | 156.16 | 79.36 | 79.36 |
| Transport and ACKs | 167.36 | 98.88 | 98.88 |
| Mixed workflow/reducer activity | 149.36 | 141.60 | 117.44 |
| Uniform indexed reducers | 47.36 | 74.96 | 50.40 |
| 100,000-record reducers | 82.56 | 326.64 | 85.92 |

Exact payload-placement digests and fit-probe counts match between the last two
columns in all five cases. On the large trace, compact summaries reduce summed
accessed-region events from 3,646 to 637; dirty-region events remain 437. Moving
the summaries, including its additional metadata cost, removes 73.70% of the
packed candidate's modeled surcharge without changing the payload layout or
search order. This is direct evidence for compact metadata under this model.
It is not evidence for stronger semantic grouping or a measured RRT speedup.

Dense slabs lead on these selected indexed-reducer traces. On the large trace the compact
candidate costs 4.07% more modeled surcharge and reserves 32.25 MiB across the
two canisters versus 28.50 MiB for dense. Both packed candidates use the same
backing capacity. Compact summaries also reduce the directory's remaining
descriptor capacity; they are not free metadata. Each large-case canister uses
256 of its 512 summary rows. Later capacity probes exhaust descriptors at
75,000 records in one canister with a 128 KiB directory. Increasing that fixed
directory permits the run; incremental table growth remains untested.

Earlier matched controls reject mandatory cohort/role segregation. Wrong hints
can make cohort packing substantially worse than shared packing; pure workflow
and transport traces benefit without those hints. The cohort candidate also
separates cold roles, so its comparison is a combined affinity policy rather
than a clean test of cohort identity alone. Alignment helps avoid accidental
crossings but does not by itself deliver the main savings.

Cleanup scheduling is consequential. The initial generator retired each due
job in a separate execution. A follow-up batches consecutive due jobs without
changing their logical operations, order or due times. That changes execution
boundaries and therefore the total surcharge; it is a workload sensitivity,
never credited as a placement improvement. The table holds this setting equal
between candidates. Raw measurements, phase totals, tails, memory accounting and
reproduction commands are in [the results](results/README.md).

### Fresh audit: what can change the winner

The [simulation audit](audit-summary.md) challenges the
search space, workload fidelity, physical validation and IC interpretation.
It preserves the same-placement compact-metadata finding, but rejects selecting
an overall layout from the initial table:

- A missing shared sequential small-segment baseline costs 114.08M on the mixed
  trace versus compact backing's 117.44M, with lower reservation. Other arena
  offsets reverse this ranking. Explicit backing containers have not earned
  their complexity across the tested range.
- A larger business population in the mixed workload removes its apparent
  compact-backing advantage. Adding live per-branch workflow state can reverse
  it. These are controlled synthetic sensitivities, not measured RRT regressions.
- Most of the selected large-case compact-versus-dense gap is cleanup: 2.56M of
  3.36M. Reducer-turn costs differ by only 0.62%. A total-trace ranking alone is
  insufficient evidence for changing the business index's geometry.
- Actual inline workflow prefixes, canister-local cleanup batching, engine
  lookup indexes and retained/transient arena boundaries need representation.
  More random key seeds do not exercise different arrival or lifetime histories.
- Final-only overlap checking missed two live objects sharing a slot when both
  were freed before the trace ended. The simulator now independently checks live
  ranges at allocation/free, without adding fictitious modeled runtime costs.

For any future mover, changing a logical object's simulated address must not
silently repair every reference. Model physical links and their repairs, or a
paid indirection representation, before comparing relocation policies.

The subsequent [IC conformance review](ic-conformance/README.md)
checks fresh tracking for every modeled call/callback boundary against independent
range counting and saved IC calibration. It also makes trace scope explicit and
rejects incompatible annotations. All supported selected placement results remain
unchanged; these checks do not extend the model to queries, stable helpers or
failed attempts.

## 12. Combined implementation and promotion criteria

The recorded combined model uses compact authoritative metadata, shared small
segments and dense tree-node pools. Implementation and results live in
[the hybrid study](hybrid/README.md). It replaces the
previous simulator policies rather than maintaining a compatibility layer.

The completed qualification contains 75 replays across 25 matched cases, plus
six smoke replays. All 60 tests pass. Independent reviews validate physical
reuse, concrete tree mutations, complete population and the IC charge arithmetic.
This qualifies the model in its declared scope, not a production allocator.

Selected seed-1, 4 KiB-offset results below are **millions of modeled page-charge
instructions for the complete trace**. The ledger rows each perform 256 business
commits in batches of 32; workload rows differ and must not be summed into a
universal score. All three policies share the new compact metadata machinery.

| Workload | Dense | Shared small segments | Hybrid |
| --- | ---: | ---: | ---: |
| Workflow turns | 156.16 | 45.76 | 45.76 |
| Transport and ACKs | 181.44 | 76.32 | 76.32 |
| Mixed workflow/reducer | 157.68 | 85.44 | 87.68 |
| 2 GiB uniform ledger, batched | 119.68 | 118.56 | 119.04 |
| 4 GiB uniform ledger, batched | 126.40 | 126.80 | 125.76 |
| 4 GiB ledger plus runtime overlay | 153.92 | 149.20 | 148.16 |

Shared small segments give the clearest runtime-record improvement in this
model. Dense tree pools win selectively, not universally: offsets reverse some
rankings, and the small smoke tree pays substantially more under hybrid than
segmented. Neither a tree label nor aggregate population alone establishes the
right geometry.

Reserved bytes also do not establish the best heap footprint. In the selected
4 GiB ledger, dense reserves 4,098.145 MiB versus hybrid's 4,125.430 MiB, but
alignment padding erases that difference: both require a modeled absolute Wasm
size of 4,384.188 MiB. Segmented requires 4,381.938 MiB. The production decision
must include metadata, padding, the initial prefix and lifecycle address gaps.

The Rust follow-through should first profile real RRT/HRRT execution working
sets and change the shared allocation paths that dominate them. Heavy16 mostly
exercises workflows, scheduling, transport and callbacks; its scalar reducers
do not yet represent substantial business logic. Use separate populated-map
benchmarks for tree/ledger qualification. Current Rust already packs root/provider
controls and allocates native B-tree nodes through Nyxus; the model's dense node
pools are an experimental geometry, not an existing collection guarantee.
The simulation does not justify replacing those mechanisms without measurement.

The matrix covers offsets, both 2 and 4 GiB populated ledgers, hot and uniform
keys, single and batched calls, growth/splits and mixed runtime lifetimes. Show per-phase costs, execution tails, metadata occupancy,
logical payload, slot capacity and heap reservation. A result that merely moves
cost into callbacks or metadata publication is not an improvement. Comparing
new results to the older one-arena study is not a clean before/after experiment.

The remaining gap to production includes actual engine lookup/branch state,
inline execution, canister-local cleanup scheduling, Store authority/ownership
traffic and instruction-budget feedback. A winning geometric model justifies a
Rust prototype, then matched IC whole-workload measurements and lifecycle tests;
it does not waive these steps. Semantic hints and moving maintenance remain
separate experiments with their own paid costs.

The application model remains one root, opaque independently upgraded module
memories, direct scoped access and automatic placement defaults. No production
Store format or public API changes in this study.
