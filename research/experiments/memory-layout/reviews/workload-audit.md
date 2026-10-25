# Fresh workload audit — 2026-10-19

> Historical evidence from the earlier simulator. Its source and executable
> probes remain in Git at `a0a35cd6`; old commands below require that revision.
> The current implementation and comparison are in [hybrid](../hybrid/README.md).

The traces are suitable for controlled placement experiments, but their present
matrix does not establish a layout winner for RRT-shaped applications with many
branches and large business maps. A small, explicitly assumed addition for live
branch records reverses the mixed ranking. Combining the existing mixed workload
with the already-supported large business population removes its advantage.
These are workload-coverage findings, not demonstrated RRT implementation bugs.

The narrower result is stronger: compact summaries continue to beat scattered
backing-header scans with identical payload placement in every audit probe.
That result survives the changed workload assumptions tested here. It does not
make shared packing uniformly better than dense allocation.

This review read `AGENTS.md`, the memory whitepaper, workload and trace notes,
the earlier implementation review, generator/tests, selected compact packets and
the RRT sources linked below. No shared simulator, Rust, runtime, benchmark,
Cargo or PocketIC changes were made. All additions are in this report and
[`audit-workload/`](../audit-workload).

| Decision risk | Finding | Ranking evidence | Classification |
| --- | --- | --- | --- |
| High | Collapsed branch/task graph | Assumed 1 KiB/branch reverses compact vs dense by +6.3% | Representation assumption |
| High | Large maps absent from mixed case | 50,000 local records removes the default mixed advantage | Coverage gap |
| High | Shared retained/scratch allocator | Hard-space control still required | Untested physical assumption |
| Medium | Inline prefix and separate send phase | Inline control retains ranking; send coexecution still untested | Source boundary mismatch |
| Medium | Cleanup batching follows global event adjacency | Unrelated actors create excess local cleanup entries | Conservative scheduler artifact |
| Medium | Canister/shard key correlation | Whole-map and shuffled-population controls retain ranking | Sampling assumption |
| Medium | Finite burst, short synthetic expiry, no call cap | Live-window control retains ranking; sustained pressure untested | Load/horizon assumption |

These severities describe the risk of choosing a design from this evidence.
They do not describe defects in production code. No new use-after-free,
cross-canister identity, bounds or semantic-work defect was found in this review.

## 1. Omitted branch state can reverse the ranking

**Classification: ranking-changing representation assumption.** The generator
allocates one 96-byte node and one 192-byte progress record per root, independent
of fanout. Real Takt has an execution map, a node map inside each execution,
per-node tasks, a child vector and a join-result map. Forking allocates a node
for every branch; completing a child finds its parent, inserts its outcome,
updates the remaining count and removes the child. Sources:
[node/task/execution contracts](../../../../rrt/crates/cdk-rsx-takt/src/memory/v1.rs#L144),
[fork allocation](../../../../rrt/crates/cdk-rsx-takt/src/engine.rs#L1228),
[child completion](../../../../rrt/crates/cdk-rsx-takt/src/engine.rs#L663), and
[execution/node lookups](../../../../rrt/crates/cdk-rsx-takt/src/engine.rs#L135).

The audit adds one record per branch, born at that workflow's first branch
launch and retired at that branch's join. It reads 64 bytes and writes 16 bytes
when joining. It leaves the collapsed parent, progress and reply objects in
place. It does not add full map traversal, early fork allocation, child access
on every launch, or full native-slot copying. Thus this is a small additional
working-set/lifetime sensitivity, not a reconstruction of those mechanisms.
**The 256/512/1024-byte sizes are assumptions, not measured Rust layouts.**

All rows below use seed 1, the same 64 roots, three local commits per root,
twelve branches per root, cleanup budget 32, and 556 measured executions.
Charges are millions of `80,000 × (access64 + dirty64)` units.

| Twelve-branch workload | Dense | Shared packed | Compact summaries | Compact vs dense |
| --- | ---: | ---: | ---: | ---: |
| Original collapsed node | 425.20 | 467.60 | 375.84 | −11.6% |
| +256 bytes per live branch | 443.68 | 547.84 | 439.68 | −0.9% |
| +512 bytes per live branch | 444.72 | 575.76 | 443.44 | −0.3% |
| +1024 bytes per live branch | 449.84 | 606.88 | 478.00 | +6.3% |

Adding one generic 64/256/1024-byte index record per root to the two-branch
default did **not** reverse its ranking. Compact charges were 115.60/117.28/
120.40M versus dense 149.36/164.48/164.08M. Merely naming omitted metadata
therefore does not reject a candidate; its multiplicity, lifetime and co-use
matter. The branch-shaped addition is the useful falsifier.

**Minimal follow-up:** bracket branch/task heads at 256–1024 bytes and represent
their count and lifetime separately from application `Progress`. Then add a
bounded execution-map route, node-map route and parent-result mutation. Keep
logical work, branch identities and physical boundaries identical across
placement policies. Do not infer object sizes from metered instructions or
silently enlarge the workflow's application progress to stand in for every
omitted index. A later source-layout receipt can replace these assumed sizes.

## 2. Large business maps need a mixed test

**Classification: missing workload interaction.** The selected large case runs
only independent reducer commits. The selected mixed case has 1,024 business
records per canister. Increasing only that already-supported population gives:

| Mixed workload, records per canister | Dense | Shared packed | Compact summaries |
| --- | ---: | ---: | ---: |
| 1,024; selected control | 149.36 | 141.60 | 117.44 |
| 8,192 | 168.88 | 387.68 | 137.28 |
| 50,000 | 195.36 | 1,797.36 | 195.60 |

Each has four canisters, 64 completions, 192 commits, 128 requests and 128 results,
and 200 measured executions. The 50,000-record case uses a common 128 KiB
directory, as the existing large packet does. Its 200,000 total business records
stay within the generator's population bound. High-water bytes are 60,047,360
for dense and 67,895,296 for either packed variant.

The last row is an effective tie: compact is 0.12% higher at this seed. It is not
evidence that dense always wins. It is enough to reject extrapolating the
default mixed case's 21.4% advantage to large-map mixed applications. The
summary-vs-scattered comparison remains decisive because payload addresses are
identical between those policies.

**Minimal follow-up:** retain this joint map-size/fanout/turn-width matrix as
held-out work rather than testing a large map and workflow traffic only in
separate scenarios. Multiple seeds are needed before resolving a near tie.

## 3. “Uniform” is conditional and correlated with the canister

**Classification: declared shard-local sampling plus an avoidable correlation.**
[`_key`](https://github.com/Neutrinomic/cdk-rsx/blob/a0a35cd610a4ae5f3bb6919aa16da17c8df96d07/research/memory-layout/sim/workloads.py#L298) samples uniformly *inside the selected shard*.
Independent reducer operations are assigned to canister `operation % 2` and
shard `operation % 8`, so each canister touches only four of its eight shards.
Mixed local work uses `workflow % 4` and `workflow % 8`, so a canister's local
commits touch only two of its eight shards. This is not full-map uniform access.
The relevant assignments are in
[reducer admission](https://github.com/Neutrinomic/cdk-rsx/blob/a0a35cd610a4ae5f3bb6919aa16da17c8df96d07/research/memory-layout/sim/workloads.py#L602) and
[per-canister task creation](https://github.com/Neutrinomic/cdk-rsx/blob/a0a35cd610a4ae5f3bb6919aa16da17c8df96d07/research/memory-layout/sim/workloads.py#L614).

Whole-local-map uniform sampling increases uniform-reducer charges from
47.36/50.40M to 57.44/60.40M for dense/compact. Its ranking stays the same.
Mixed whole-map sampling gives 151.60/120.40M and also retains the ranking.
Shuffling only the initial business-record allocation order gives 57.44/59.60M
for reducer work and 151.84/120.56M for mixed work.

**Minimal fix:** call the existing case shard-local uniform and add a full-map
case. If equal shard coverage per canister is intended, derive the shard from
the local operation ordinal or an independent deterministic key, rather than
reusing the arithmetic that selects the canister. An explicit key-scope option
would expose this choice without creating another workload implementation.

The probes do not support claiming that sorted setup alone creates the mixed
win. Homogeneous records remain another assumption: sizes 64, 96, 256 and 512
bytes all retained the mixed compact-vs-dense ranking in this audit. Variable
sizes, multiple key reads/writes per commit, business insertion/deletion and
tree rebalancing remain distinct, untested workload shapes. A two-account
transfer plus an independently indexed allowance is a useful small next case;
count it as one commit with its actual two/three key paths.

## 4. Entry boundaries need source-matched controls

**Classification: source mismatch and conservative scheduling artifacts, not
an allocation/lifetime correctness defect.** Fourcans passes `inline_steps=32`
for every graph in
[`Flows::start`](../../../../rrt/bench/fourcans/src/flows/mod.rs#L159).
[`Engine::send`](../../../../rrt/crates/cdk-rsx-takt/src/engine.rs#L928) executes
that new root's ready prefix inside the ingress execution before flushing it.
The generator's ingress only admits and enqueues work.

An audit control finishes a small local-only graph in its ingress and, for the
mixed graph, advances only its first local step inline while deferring launches.
This preserves semantic work but changes the schedule explicitly. Mixed
dense/compact charges become 142.56/106.32M; the ranking survives. This is not an
exact port of RRT's inline remote preparation.

That test also exposes an artificial interaction with `cleanup_batch=32`.
[`run`](https://github.com/Neutrinomic/cdk-rsx/blob/a0a35cd610a4ae5f3bb6919aa16da17c8df96d07/research/memory-layout/sim/workloads.py#L621) only merges cleanup events adjacent in the
*global* event heap. An unrelated canister event ends the batch. Immediate local
completions therefore produce 192 cleanup executions for workflow-only work,
even though the same-due local jobs can be coalesced independently in each
canister. The cleanup setting's documentation is accurate; it is deliberately
more conservative than a per-canister scheduler.

The audit coalesces at most 32 original cleanup jobs at the same due tick,
crossing only other-canister events. It never crosses any other operation in
the same canister. An independent projection check verifies that every
canister's complete object-operation order is unchanged.

| Inline-prefix case | Conservative global adjacency: executions, dense/compact | Per-canister coalescing: executions, dense/compact |
| --- | --- | --- |
| Local-only workflows | 384; 184.32/122.88M | 198; 124.80/63.36M |
| Mixed | 204; 142.56/106.32M | 144; 123.36/87.76M |

**Minimal fix:** keep these controls explicit and report phase-level totals.
Per-canister already-due cleanup batching should not depend on an unrelated
actor's event being next in the global heap. Cleanup should also compete with
application work on a shared bounded pump in a later scheduling study.

There is one more boundary abstraction to test before claiming source-like
execution footprints. [`_send_later`](https://github.com/Neutrinomic/cdk-rsx/blob/a0a35cd610a4ae5f3bb6919aa16da17c8df96d07/research/memory-layout/sim/workloads.py#L390) always creates a
separate send execution. The real
[transport driver](../../../../rrt/crates/cdk-rsx-reactor/src/ic.rs#L245) prepares
and launches exchanges inside the shared scheduler's turn;
[`Scheduler::run`](../../../../rrt/crates/cdk-rsx-reactor/src/scheduler.rs#L398)
continues across drivers. Ending one driver's launch batch does not necessarily
end the physical execution. A pump control combining eligible local progress,
incoming consumption and send preparation would test the missing union of their
working sets. Receive storage and the sender's ACK callback must remain their
own physical entries. The generator correctly keeps receipt separate from
consumption and sender retirement; the
[actual receive endpoint](../../../../rrt/crates/cdk-rsx-reactor/src/ic.rs#L70)
saves and acknowledges without running handlers there.

## 5. Retention, admissions and concurrent work

**Classification: workload horizon and load-model assumptions.** The current
finite burst admits waiting roots when active roots finish and eventually
drains all scheduled expiries. This establishes bounded active roots and clean
logical completion. It does not establish steady-state admission pressure,
replay-window occupancy or the cost of a cleanup driver running beside a
continuous stream of new work.

Real replay records use a
[24-hour window](../../../../rrt/crates/cdk-rsx-rechain/src/idempotency/mod.rs#L13),
a [hash index and expiry map](../../../../rrt/crates/cdk-rsx-rechain/src/idempotency/memory/v1.rs#L25),
and bounded pruning during commits. The synthetic reservation/replay pair is
not an equivalent index representation. Its configurable delay is useful, but
waiting until every such record expires is a separate reporting horizon from a
short traffic benchmark.

An audit traffic-prefix control stops after the final non-cleanup execution;
it does not retire any object early. Baseline dense/compact charges are
145.52/112.48M. With both temporary and result delays set to 100,000 ticks,
their entries remain live throughout that traffic prefix and charges are
142.96/108.64M. Logical work stays fixed; live logical payload increases from
793,088 to 813,568 bytes. This limited horizon correction does not reverse the
ranking. It also does not model a populated 100,000-entry replay index.

`active_limit` bounds roots, not the real independent logical-call, physical
handler and callback-permit limits. Reactor's per-peer exchange constraint is
represented; Takt's shared call admission is not. A minimal further stress case
holds root concurrency fixed while varying a per-canister logical-call cap,
then retains the original operation identities through blocked/late replies.
That directly changes batching and overlap without inventing replacement work.
Likewise, a long sequence should insert/delete business records and fill
replay/result capacity before evaluating admission errors or cleanup. Healthy
success counts in the current model cannot qualify those cases.

Separate retained and transient arenas are still a hard implementation boundary,
as the earlier review records. Rather than assuming that this omission either
does or does not reverse the ranking, the minimal falsifier is to replay the
same trace through independent retained and scratch allocator spaces and sum
their per-execution absolute region sets. Scratch may share with scratch;
cross-lifecycle packing must contribute no artificial page-set overlap. This
audit did not implement that physical-model change.

## 6. The newly specified 2–4 GiB ledger-map target

The clarified target is **several ledger-like B+tree maps with 2–4 GiB aggregate
resident business state per canister**. This review assumes that total is across
all maps, not 2–4 GiB per map. Engine, transport, temporary copies and compactor
destinations add to it. If the intended total is instead per map, the population
parameter must multiply accordingly; none of the small-case conclusions settles
that ambiguity.

Neither the 100,000-record selected case nor this audit's 200,000-record mixed
case represents that target. The generator caps all-canister business population
at 200,000 and uses an immutable conceptual index with 320-byte nodes. Its
business operations never insert/delete a key or split/rebalance an index. A
16-way read-only route is not evidence about a large mutable B+tree.

There is also a decisive scale change for the physical model. Two to four GiB
already occupies roughly 32,768–65,536 aligned 64 KiB regions per canister,
before holes and other runtime data. The selected model supports 512 backing
summaries per canister. At its current 32 bytes per summary, the target would
need roughly 1–2 MiB of summaries, spanning 16–32 charged regions rather than a
16 KiB bank inside one directory region. Compact metadata can remain valuable,
but its size, lookup hierarchy and updates must be paid at the target scale.
Increasing a table limit without modeling those extra accesses would hide the
question this study is meant to answer.

The next trace should combine these axes in one long-lived population:

| Axis | Required workload coverage |
| --- | --- |
| Resident population | 2, 3 and 4 GiB per canister, split across balance, allowance, expiry and reservation/index maps; report logical values, routing nodes, slot slack and allocator controls separately |
| Key distribution | Whole-map random sparse accesses; repeated shard-local accesses; 90% hot traffic over independently selected 0.1% and 1% subsets; shared hot keys across workflows; canister choice independent of key/shard sampling |
| Map working sets | A single-map read; a two-balance transfer; allowance plus two balances; reservation plus its expiry/index update; shared reducer controls in the same commit |
| B+tree geometry | Explicit leaf/internal capacities, occupancy and comparator ranges; full root-to-leaf paths; separate or inline values according to the declared representation |
| Mutation | Narrow value updates; new-key inserts; leaf splits and sibling-link writes; separator insertion and occasional cascading/root splits; deletes/expiry cleanup with declared merge policy |
| Physical turns | Many workflows and 32/128 commits per turn, with shared upper levels charged once per execution, and independently bounded root, logical-call and physical-handler concurrency |
| Lifetime | Long-lived business data plus repeated admission/churn cycles, live replay entries and permanent history; active work continues while cleanup or movement is incomplete |

These are explicit sensitivity settings, not a claimed measured RRT operation
mix. Narrow 8–32-byte value writes should be compared with whatever full-slot or
node writes the chosen collection actually performs. A successful transfer is
one commit with multiple key paths, so replace the current test invariant
`record writes == commits` with exact per-operation read/write and state
invariants. Preserve the single synchronous local commit boundary. Random
inserts and append-only inserts should both appear: their split and routing
working sets differ.

**Use sparse, deterministic geometry rather than allocating gigabytes in Python.**
An implicit populated tree can derive node IDs and initial slot locations from
map ID, key range, level, occupancy seed and a declared resident extent. Store
only changed nodes/values and exceptions to that base geometry. Population is
already resident in an unmeasured setup; an ordinary sparse lookup must not
touch or initialize its entire virtual extent. Each lookup then emits its real
small routing/key/value ranges, and each mutation emits the actual new objects,
link/ownership updates and written ranges. A whole 2 GiB object followed by a
whole-object read would test a scan, not random ledger traffic.

Represent allocator occupancy and directory geometry with compact intervals,
bitmaps or summaries, but still emit the **physical control accesses** performed
by the candidate search/update algorithm. An implicit tree is not a free
allocator oracle. A linear search that reads 32 summary regions must pay all
32; a hierarchical availability structure must pay its levels and mutations.
Preexisting slots, free runs and split capacity must constrain new placements
even when untouched values have no individual Python object. Keep placements
deterministic without inspecting future hot keys or future free times.

This permits host cost proportional to touched tree nodes, mutations and
metadata actually examined, plus a compact representation of the resident
regions, rather than proportional to every resident byte or every record on
every trace. Validate it first against a materialized small tree: identical
routes, slot addresses, split results, touched ranges and final logical state.
Then scale the resident geometry while holding useful work fixed and verify
that only path/placement/control consequences change. Hash a canonical virtual
base plus changed-node/value deltas for final-state equivalence; do not omit
untouched resident memory from occupancy or memory accounting.

This target-sized sparse trace, hard arena partition, and real lookup/branch
graph are prerequisites for choosing a layout. The current packets remain
small controlled falsifiers and should not be extrapolated to a multi-GiB
ledger by multiplying their throughput or percentages.

## 7. What a later bounded moving compactor needs

The present drained-burst traces cannot show compaction payback. They lack a
long held-live population, a held-live co-access phase change, and mutations or
new admissions while maintenance is incomplete. The existing hint-deterioration
case changes the hints for later allocations; it does not move a live access
pattern to different records.

A falsifying trace should contain these phases:

1. Populate long-lived business values, permanent history, replay records,
   retained results and active small workflows. Establish holes through several
   bounded churn cycles, then keep many of those objects live.
2. Change which held-live keys and workflows are co-used. Maintain the original
   transport identities, ACK/consumption delays, fairness and logical effects.
   Include a cold history population that would gain no future access savings
   from movement.
3. Run maintenance in explicit bounded physical entries or as bounded shared-pump
   work. Charge source reads, destination allocation/initialization and copying,
   occupancy updates, identity/reference repair, old-space release and saved
   continuation state. Count any ongoing indirection or write barrier. Keep
   application mutations, alias creation/removal and fresh admissions running
   while some objects have moved and others have not. End a raw byte loan before
   any move; a live neighbour, outstanding callback or extra owning alias must
   prevent premature old-space reuse. Retained and transient spaces remain
   separate.
4. Continue the same useful work long enough to find, or fail to find, a measured
   break-even point. Compare dense, new-allocation-only placement and identical
   placement with movement. Do not give the compactor future co-access knowledge
   or an unreported quiet interval.

Use the exact cumulative `80,000 × (|A|+|D|)` difference against the matched
nonmoving trace, including every maintenance execution and any later access
overhead. The first prefix where total savings exceed movement and repair
charges is the page-charge payback horizon. Report it in completed steps,
commits and physical entries; also show cases where the offered workload ends
before payback. Bytes copied divided by 64 KiB is not a substitute for those
unions. Moving cold data may improve future allocation capacity without repaying
page charges in the observed window. Wasm high-water does not shrink when an
old region becomes reusable, and temporary destination/forwarding capacity is
part of the peak.

## Reproduction and validation

Before selecting a Store design, prioritize (1) the hard retained/scratch arena
partition control; (2) actual execution/node lookup and branch/join graph
multiplicity, with size assumptions explicit; (3) inline ingress, actor-local
cleanup and shared-pump boundaries; and (4) the combined large-map/high-fanout
matrix across seeds. Long churn and concurrent moving maintenance belong after
those static assumptions are established, with their own cumulative payback test.

The audit probes use a gitignored frozen simulator directory to avoid races
with concurrent shared-model work. From the repository root:

```sh
python3 research/memory-layout/audit-workload/freeze_sim.py
python3 -m unittest discover -s research/memory-layout/audit-workload/.frozen -p 'test_*.py'
python3 research/memory-layout/audit-workload/probe_workload.py
python3 research/memory-layout/audit-workload/probe_extra.py
```

The reviewed simulator snapshot passed all 40 tests before shared-model edits
and again from the frozen copy. Both audit packets reproduced every deterministic
row field exactly after freezing; only source receipts and elapsed host seconds
changed. The two audit scripts emitted
69 replay rows. Before replay they independently check canister-local liveness,
access bounds, single retirement, exact expected semantic work and exact business
write totals. Every policy in a probe receives the same trace and must return
identical trace/work/final-state identities. Packed and compact payload placement
digests must match. No result was obtained by changing work between policies.
Seed 1 is a falsification screen, not a statistical qualification.

Evidence: [primary rows](../audit-workload/probe-results.json),
[supplemental rows](../audit-workload/probe-extra-results.json),
[primary probe](https://github.com/Neutrinomic/cdk-rsx/blob/a0a35cd610a4ae5f3bb6919aa16da17c8df96d07/research/memory-layout/audit-workload/probe_workload.py), and
[supplemental probe](https://github.com/Neutrinomic/cdk-rsx/blob/a0a35cd610a4ae5f3bb6919aa16da17c8df96d07/research/memory-layout/audit-workload/probe_extra.py), with
[frozen-source materialization](https://github.com/Neutrinomic/cdk-rsx/blob/a0a35cd610a4ae5f3bb6919aa16da17c8df96d07/research/memory-layout/audit-workload/freeze_sim.py). JSON includes source
hashes, configurations, work counters, per-phase charges and memory. Generator
SHA-256 is `33200bea1f590b90623052924146ed08347bdf2a7c356d754041dd2ac3b35a94`;
model `012d9eba8092afb94c2af53bf63e1194bf01d55374e769033c0c168406636705`;
policies `475db21e94af1265c8b7f102ac9ed2e7623f92e122ab603220610b837b6dd1fd`.
These match the selected compact evidence. The read-only source checkout's HEAD
was `6f9876d3dd69a6a2bfd9851bca7dfde91cc9b6f9`.
