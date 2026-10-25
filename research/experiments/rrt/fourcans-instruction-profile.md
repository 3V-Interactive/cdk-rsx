# Large-workload instruction attribution

The first stable-store port passes the source workload's accounting, hashes and
certificates. Its large workload drains substantially more slowly than Motoko.
Before changing scheduling, we need to distinguish real instruction cost from a
queueing defect.

A read-only sample of the running eight-cell workload is saved in
`rrt/tmp/rsx-fourcans-live-stats.json`. The queries straddle a benchmark round and
are therefore not an atomic fleet snapshot. They report 2,825 instruction-budget
yields in 2,833 scheduler turns, 1,308,028 scheduler commands, no failed transport
calls, no duplicate frames, and live incoming/outgoing queues. The configured
turn budget is 500 million instructions. These counters establish repeated budget
exhaustion; they do not yet identify the expensive function.

## Diagnostic boundaries

The optional Reactor `instruction-profile` feature adds fixed-size transient
counters. Ordinary builds compile their probes away. A profiled artifact must be
labelled and compared separately from the production artifact.

For each generated fresh-root adapter, measure these consecutive intervals:

1. Before `root::with` to the first instruction inside its application closure.
   This includes root access setup and Store's current `reclaim_step(8)` prepass.
2. The application closure itself: transport admission, one router delivery,
   preparation/acknowledgement, one workflow command, or one workflow completion.
3. The closure's return to `root::with` returning. This includes attachment and
   lifetime finalization and Store scope teardown.

Separate counters measure workflow readiness and selected nested work such as
router execution, transport prefix storage, frame materialization, acknowledgement
removal, and workflow engine execution. Nested measurements are inclusive subsets:
**do not sum them with their containing command body**. Count, sum and maximum are
reported; means are sum divided by count. Keeping every observation, including
first access, avoids selecting a favorable path.

The instruction source is IC `performance_counter(0)`, read in the current
message. These are body/adapter attribution probes, not complete endpoint or
replica-round totals. They exclude wrapper decoding before the adapter, response
encoding afterwards, post-return memory charges and native scheduler work. Each
probe adds counter reads and a fixed-size update; compare a small matched profile
run against the ordinary artifact to disclose perturbation. Do not call the
extra cost a Candid cost without timing the actual decode/encode boundary.
Native tests exercise probe placement with a zero instruction clock; meaningful
instruction numbers come only from actual Wasm. A trapped message rolls these
transient counters back with all other heap mutations, so replica profiling and
canister logs remain necessary to account for failed executions.

## Experiments after attribution

Keep the source workload, budget, wire batching, graph definitions, deadlines and
callback limits identical. First profile the completed stable baseline revision;
then compare stable and retained placement of the **same subsequent revision**.
Do not compare placement against an older bug-fix revision.

If root entry/finalization dominates, investigate batching commands within one
Store scope without changing synchronous effect/result atomicity or allowing
views across awaits. If router or graph bodies dominate, drill into those exact
layers. If transport admission dominates, inspect persistent frame/container
layout and accepted-prefix sizes. Continue to validate independent physical
leases, exact retry bytes, fairness and source accounting after each change.

One source difference remains worth testing separately: an Interactive outbox
mutation dirties all three Control-capable transport registrations, so an inline
workflow conservatively yields before the controller can resample them. Their
readiness comes from existing transient indexes and could be published directly,
without nested root reads. This explains early-round batching differences but
does not, by itself, establish the cause of sustained instruction exhaustion.

The later same-revision chat control further narrows the question: 64 cells and
100,000 users sustained 2,000 offered sends/second with about 3.78% more cycles
than Motoko (129 versus 127 total rounds), while the heavy Fourcans graph mix had
the much larger drain gap. This argues against treating the transport as
universally slow. Graph pressure, multiple mutable task/execution objects and
per-command lifetime work need separate attribution. These observations are
diagnostic clues, not a causal proof or an instruction conversion from cycles.

The completed frozen placement control also rules out an accidental all-stable
constructor as the explanation. All child allocations inherited the requested
placement and exact output checks passed. Retained used 386 rounds versus 402 for
stable at 8 cells (about 4.15% higher simulated-time throughput), and 326 versus 324
at 16 cells (slightly worse); observed cycles rose about 0.89% and0.98%, respectively.
These remain encoded collections and records in both placements. Moving their
bytes without changing shared layout/lifetime/access machinery did not remove
the heavy-workflow gap. Use the archived matched-large artifacts for final
numbers; these observations guide the next optional phase profile.
