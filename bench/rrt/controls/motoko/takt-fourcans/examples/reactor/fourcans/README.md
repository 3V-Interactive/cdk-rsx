# Multi-canister Reactor workload

Every cell hosts **seven generated workflow definitions and five dispatch
actions**. Four cells are the default; `--canisters=16` deploys sixteen, with 112
independently persisted graph bindings and sixteen Rechain logs. Both use the same
canister binary. These are
synthetic processing cells for testing execution and transport, not token/NFT
ledgers or a production purchase protocol.

| Graph on every cell | Actual graph path |
| --- | --- |
| `local` | Dispatch Open, then Audit, and finish inline if budget permits. |
| `parallel` | Reserve on the next peer and Deliver on another peer concurrently; join both block references, then dispatch Close locally. |
| `sequence` | Reserve remotely, Deliver locally, Close remotely, Audit locally. Known transient rejection retries the same request; definitive rejection takes the graph catch. |
| `scheduled` | Wait until a saved absolute deadline; choose a remote Maintenance audit for even units, then commit a local Audit. Odd units take the local path. Also exposes the generated child receiver. |
| `child` | Prepare a unique topic using the engine operation key, ScheduleWorkflow on a peer, AwaitEvent from its committed Audit block, then dispatch Close locally. |
| `fanout` | Fork twelve Reactor selector calls, four to each remote peer, join their observed totals, then commit one Close block locally with the combined observations in its memo. |
| `relay` | Commit Audit blocks in the order A → B → A → C → A → D → C → B, retaining all eight references. A owns the graph and awaits each remote dispatch before proceeding. |

The default `--workload=mixed` selects Local, Parallel, Sequence, Scheduled and
Child. `--workload=heavy` submits twelve Fanout roots, one Relay, one Scheduled
and one Child per cell. The selector calls are read-only; each committing relay hop
has its own saved transaction identity. All effects use normal Rechain dispatch
and remote effects use the shared Reactor; no host callback or queue implements
the graph.

One heavy mix across four cells admits 60 roots and four children, completes
1,980 graph visits, handles 600 logical Reactor endpoint messages (576 selector
requests, 20 dispatch requests and four child admissions), and commits 92 permanent blocks.
At 1,000 ingress/s this offers 10,000 endpoint messages/s and about 1,533 blocks/s,
without raising ingress to create pressure. Results report actual completed
receiver deliveries; physical batch calls and response/event frames are separate.
The [settings comparison](test/results/tuning/README.md) records the joint
batch-size/instruction-budget sweep, exact workload counts and replica limits.
The [library algorithm review](test/results/tuning/algorithm-review/README.md)
records the Takt, Reactor and Rechain changes and matched sixteen-canister runs.
The [compiler benchmark handoff](../../../compiler-benchmark-handoff.md) includes
reproduction instructions, a fixed-source compiler/RTS comparison helper, and
the evidence and open questions around GC and replica heap-write throttling.

In the normal mix, one of five root workflow kinds uses notifications (20%). Starting one of every
kind on all four cells admits 20 roots plus four scheduled children, commits 48
Rechain blocks and sends 40 logical wire items: 16 requests, 16 results, four
child starts and four events. All five kinds of action execute on every cell.
Every receiving reducer sees the original user, including through a child.
With eight cells, one mix admits 40 roots plus eight children, completes 240
graph steps, commits 96 blocks and sends 80 logical wire items. The next first,
second and third peers are selected around the entire group; the eight-cell
workload is a connected ring rather than two disconnected groups of four.

Participant instruction/timing telemetry is off by default. The owner can call
`setEndpointTelemetry(true)` on a cell while diagnosing its dispatch and selector
endpoints, then turn it off again. This setting survives upgrades and is separate
from the caller's local workflow tracing. Replies carry optional metrics; enabling
them preserves the same business results, dispatches and permanent blocks. The
benchmark uses the ordinary default with participant telemetry disabled. This
fresh development wire contract requires updated peers throughout the group; it
is not an upgrade path for an older deployed fleet with required metrics.

Workflow history is also off by default. The owner can call
`setWorkflowTracing(kind, true)` to trace new executions of one selected workflow,
and pass `false` to stop tracing new admissions. Existing executions retain their
own setting; this admission default resets on upgrade. Current workflow status,
graph identity and throughput counters remain available with tracing disabled.
Only tests that inspect historical visits explicitly enable tracing; benchmarks
use the production default.

## Run

From the Takt root, with the existing Mops/Bun/didc/Ash toolchain:

```sh
npm run test:reactor
npm run bench:reactor -- --loads=1,8,32
npm run bench:reactor -- --loads=8,32 --topology=cross
# Continuous ingress for 100 rounds (60 simulated seconds), followed by drain:
npm run bench:reactor -- --rates=300,600,1200 --arrival-rounds=100 --round-ms=600 --batches=64
# Larger bursts and alternative instruction budgets:
npm run bench:reactor -- --loads=128 --batches=1,64
npm run bench:reactor -- --loads=32 --budget=500000000
# Compare batching, then change one shared logical concurrency limit:
npm run bench:reactor -- --rates=600 --arrival-rounds=50 --batches=64,256
npm run bench:reactor -- --rates=600 --arrival-rounds=50 --batches=256 --concurrency=2048
# Bound transport bytes and callback units independently:
npm run bench:reactor -- --rates=600 --arrival-rounds=50 --batches=256 --batch-bytes=131072 --callbacks=40
# Eight cells: same total ingress rate, then twice the total rate:
npm run bench:reactor -- --canisters=8 --rates=600,1200 --arrival-rounds=100 --batches=256 --concurrency=2048
# More downstream work per ingress, with twelve-way fan-out and eight-hop relays:
npm run bench:reactor -- --workload=heavy --rates=1000 --arrival-rounds=50 --batches=256,512,1024 --budget=1000000000 --concurrency=2048
# Spread the same total ingress over sixteen canisters on four execution threads:
npm run bench:reactor -- --canisters=16 --workload=heavy --rates=1000 --arrival-rounds=30 --batches=1024 --budget=500000000 --concurrency=4096
```

`loads` counts repetitions of the selected mix (five roots per cell for `mixed`,
fifteen for `heavy`), not individual workflows.
Without `rates`, arrivals are one initial burst. With `rates`, new ingress is
submitted **before every round** for `arrival-rounds`, while previous work
continues. At 600 ms/round, 1,200 ingress/s means 720 new updates each round,
72,000 over 100 rounds. A round may end partway through a mix; the next round
continues from that position without changing the arrival rate or repeating
job identities. `rates` is the total across all cells: 1,000/s offers 250/s per
cell with four, or an average 62.5/s with sixteen. The final drain
is measured separately; refused admissions are reported rather than counted as
completed work. Reports distinguish offered ingress from executed admissions,
workflow backlog, throughput while arrivals continue and throughput including
the drain. The clock runs only through explicit `advanceTime`/`tick` calls.
`batches` controls the maximum items per transport message; default `1,64`.
`topology=cross` puts each cell on a separate application subnet. DTS remains
**enabled** and PocketIC's non-benchmark instruction configuration is selected;
benchmarking/unlimited instruction limits are disabled. The default limits belong
to the selected binary's source revision, not necessarily today's replica.
Reactor's default soft
budget is 1B instructions between commands. Ready work arms one Timer0; sustained
work continues through one controller awaiting fresh async turns, stopping when
no work is ready. A reduced-budget integration test forces actual yields.
`concurrency` sets the shared and per-graph logical call limit (default 512),
separately from Reactor's physical callback budget. `batch-bytes` sets the
conservative encoded batch size limit (default 1,900,000 bytes; range
1,024–1,900,000). `callbacks` sets Reactor's callback units (default 40), with
four reserved for control and two consumed by each physical exchange. Increasing
logical concurrency does not increase the number of physical exchanges allowed.
Report filenames and manifests include all these settings alongside the
canister count, configuration and Wasm hash so comparisons do not overwrite another build.
`max-rounds` bounds a run (default 1,000); a failed drain saves progress samples,
final state, admission replies and canister logs before reporting failure.

The normal application-subnet configuration uses four update execution threads;
each canister runs on one thread at a time. PocketIC also has query, sandbox,
compilation and runtime threads. Its process is not pinned to four host cores.
Throughput below is per simulated second, not host wall-clock second.

Tests and results live here, beside the example. `test/build.mjs` calls the
normal generator/compiler, not a second workflow generator. The suite captures
actual compiled graphs and executions in `test/captures/`; select **Reactor four
canisters** scenarios in the inspector. Graph/history/timeline/instruction views
continue to use the existing inspection contract and optional participant metrics.

Recorded runs: [one subnet](test/results/same-1000ms-1000000000-timers4.md) and
[four subnets](test/results/cross-1000ms-1000000000-timers4.md), with raw counters
in the adjacent JSON files. For 2,560 roots plus 512 children, batching reduced
calls from 5,120 to 115 and rounds from 517 to 21 on one subnet. The same 6,144
business blocks committed in both cases. Four subnets with 640 roots reduced
calls from 1,280 to 51. These compare the same protocol's one-item and 64-item
limits; they are not measured speedups over a separately implemented direct-RPC
system.

The follow-up [sustained-arrival report](test/results/sustained-100rounds-300-600-1200rps-same-600ms-1000000000-timers4.md)
uses 600 ms rounds, continuous ingress for one simulated minute, actual engine
step counters and a separately measured drain.
The [bottleneck investigation](test/results/analysis.md) compares load levels,
batch/concurrency tuning, the synchronous-drain stack fix, and the inspector's
Close instruction cost.
The [latest matched run](test/results/sustained-100rounds-600rps-same-600ms-1000000000-timers4-concurrency2048-batches256-f1c5bdd8.md)
uses direct Rechain replay fingerprints: 216,000 steps and 86,400 blocks finish
at 2,687 steps/s, with 465 cross-canister calls and zero traps. It accepts
600 ingress/s for one simulated minute, then drains for 20.4 seconds; the
arrival rate is higher than its sustained completion capacity.
The [four-versus-eight comparison](test/results/eight-canisters.md) uses that
same Wasm on eight active cells: 2,975 steps/s at 600 total ingress/s, and 4,162
steps/s at 1,200/s. The latter completes 432,000 steps and 172,800 permanent
blocks, then drains for 43.8 seconds after arrivals stop. The report compares
latency, batching, instructions and cycles, including the cost of spreading
traffic across more peers.
The [CandidX compiler comparison](test/results/candidx-compiler/README.md) repeats
the 36,000-ingress workload with three fresh builds. Direct canonical encoding
with the experimental plugin raises throughput from 2,628 to 3,103 steps/s and
from 1,051 to 1,241 blocks/s, while reducing accounted instructions by 48.3%.
It includes a control using the same experimental compiler with the Motoko
CandidX library, raw reports, an over-time chart and reproduction scripts.
The updated [CandidX + SHA-256 comparison](test/results/compute-plugins/README.md)
uses the installed compiler and typed encoder errors. Adding SHA-256 saves a
further 8.9% of instructions and 5.1% of cycles; whole-run throughput is 0.85%
lower than CandidX alone and peak sampled heap is 10.0% higher. Together the
plugins improve throughput 17.1% against both libraries on the same compiler.
The subsequent [fast Map comparison](test/results/fast-map/README.md) holds both
codec/hash plugins constant and replaces core maps throughout Takt, Rechain and
Reactor. Its matched run improves throughput 7.3%, with 29.3% fewer instructions,
17.0% fewer cycles and 25.0% lower peak sampled heap.
The [replica utilization comparison](test/results/replica-utilization.md) adds
per-partition instruction and heap measurements from an isolated IC build,
compares 8 with 16 canisters, and tests serial continuation. It separates
whole-run throughput from latency during overload and records the effective
replica limits. In these runs 500M turns were worse than the 1B default.

## What is measured

The harness submits ordinary authenticated update calls without executing them,
then advances time and runs **one explicit replica round per tick**. The default
rate conversion assumes 600 ms per round, adjustable with `--round-ms`. The
original recorded burst reports explicitly used 1,000 ms per round.
Queries and completed ingress reads do not advance the workload. Pic JS's normal
`awaitCall` ticks even for completed ingress, so the pinned Ash client is used
through its lower-level read-only ingress-status endpoint. This dependency is
isolated in `test/support.mjs`.

Every application inter-canister call is `reactor_receive`. Results are separate
reverse batch calls; their storage acknowledgements also count. In healthy runs,
sender, receiver and acknowledgement counters must match exactly, with no failed
calls or duplicate acceptance. Reports distinguish:

- Logical requests, child starts, result items and event items.
- Cross-canister calls and messages in both directions (two per successful call).
- Calls saved against the **same durable protocol with one item per batch**.
- A separate direct-RPC equivalent estimate, which returns results in the
  original RPC reply and therefore has fewer legs than the unbatched protocol.
- Rounds, workflow/s, dispatch/s, logical request/s and physical message/s under
  the stated simulated round duration; p50/p95/max execution latency.
- Completed workflow graph steps/s, measured independently from scheduler work.
  Each node visit counts once, including transforms, choices, waits, parallel
  control and terminal nodes. Both branches and child executions count; retries
  count as task attempts, not additional completed visits. Per-round totals show
  throughput while ingress is arriving and during the drain.
- Peak pending work, callback units and peer exchanges, continuation counts,
  instruction-budget yields, charged cycles and per-round backlog.
- Cumulative Motoko runtime instruction accounting, sampled after every round;
  amortized instructions per graph step and business block; heap/allocation
  counters and the last completed message's mutator/collector instruction sample.

Setup/management calls, ingress and queries are outside inter-canister counts.
Self async launchers and timers are scheduler overhead, not A-to-B messages;
their cycle cost is included in charged-cycle differences. Counters are
transient, fixed-size diagnostic data; upgrade tests check recovery separately
from uninterrupted throughput runs. Failed sends count attempts, not necessarily
packets delivered, so fault runs are not used for the exact savings table.

The shared Flow runtime maintains constant-size graph counters, so result
retention cannot erase measured work. They reset when the runtime is rebuilt;
throughput runs do not upgrade. Tests cross-check them against actual inspection
progress, including retries. Latency queries inspect retained results after a
run; reports give both the retained sample count and total workflow count when
older results have expired or reached the retention limit.
Those latency measurements start at workflow admission, so they exclude time
waiting in the ingress queue; that backlog is reported separately.

Instruction totals use `Prim.rts_lifetime_instructions()`, including successful
replicated-message work and GC up to the runtime's final sample. Query sampling
does not change this counter. **This is completed-message accounting, not exact
replica round utilization**: a time-sliced message contributes when it finishes;
trapped work rolls back its counter writes; native replica overhead is excluded.
The separate mutator/collector counters are overwritten each message, so the
report treats them as samples and never sums them into a supposed GC total.
The installed PocketIC binary has no public per-round instruction metric. A
separately built profiling server can be selected with `--pocket-ic=/path/to/pocket-ic-server`.
The harness then reads its last-round counters after each explicit tick, without
advancing the replica. Reports retain every iteration's actual execution,
scheduler charges, thread assignments, budget/heap stops and runnable leftovers.
Partition balance compares the work done across four logical scheduler partitions;
it does not measure host CPU utilization. Ordinary runs still use Ash's installed
binary, unchanged.

Reactor checks its soft instruction budget between commands, before runtime GC.
One handler cannot be interrupted by that check. The IC's hard message/round
limits and deterministic time slicing remain active; more immediate timers do
not create additional CPU threads or bypass those limits. Current IC resource
documentation lists four update threads and 4B instructions per thread per round,
with 40B per update. The historical v10 build instead declares 7B per thread per
round and reserves 5B before starting work, leaving a 2B starting counter. The
newer source declares 4B with 2B reserved, also leaving a 2B starting counter.
The scheduler subtracts the busiest partition's charged work each iteration;
the reserved headroom allows a last slice to overrun the starting counter.
The profiling build supports an explicit paired experiment with
`--replica-round-instructions=4000000000 --replica-non-dts-instructions=2000000000`.
Both overrides are recorded; changing limits does not make an old scheduler a
new replica version. Changing only the old round limit to 4B is invalid because
its default reservation is 5B.

Each completed run cross-checks all admitted roots, generated inspection status,
original callers, exact action totals, idempotency fingerprints, permanent chain
lengths and empty delivery/completion queues. Reports contain binary/Wasm hashes,
compiler/package configuration and raw per-canister/per-round data. Finite
bursts establish batching efficiency and recovery behavior; they do not establish
an indefinitely sustainable maximum.

Pending/callback/continuation peaks are sampled at round boundaries; short-lived
activity can finish within a round. `peakPhysicalPerCanister` is recorded by
the transport itself. Four cells permit at most three simultaneous peer batches
per cell. Eight cells can exchange requests/results with six neighbors in this
ring, so these workloads do not saturate or prove the 40-unit callback cap.
Large unbatched runs outlive ingress-result retention: the harness reads and
caches their admission receipts as soon as ingress finishes, while workflows
continue independently. It does not shorten those runs or reset their clocks.

## Scope of the simulator

The available Ash binary is `~/.local/bin/pocket-ic`, version 10.0.0, with custom
stdio support. The newer checkout at `/srv/shared/ic` is not that binary's
source. The isolated profiling clone lives in ignored `tmp/ic-reactor-profile/`;
its pinned v10 source matches the installed binary's DWARF locations and
configuration layout, though the original stdio fork is unavailable. The
profiling route reports source/build provenance and effective configuration;
the harness records the actual binary and canister Wasm SHA-256 in every report.

[PocketIC](https://docs.internetcomputer.org/guides/testing/pocket-ic/) runs replica
execution without live consensus/network behavior. Four-subnet tests exercise
cross-subnet routing, not real geographic latency, subnet competition or a live
block rate. Reported msg/s is a **simulation at the chosen round duration**.
The IC's [resource limits](https://docs.internetcomputer.org/references/resource-limits/)
remain relevant, but this harness does not invent a fixed 1,700-call-per-block
limit or predict a 20× mainnet speedup.

## Boundaries and coverage

`main.mo` composes one Reactor, one Flow runtime, one Rechain runtime and one
coordinator. Its public `start` authenticates and admits; business sequencing is
in the JSON graphs. Generated `ScheduleWorkflow`/`Receive`/`AwaitEvent` use
`Coordination.Reactor`. No direct peer actor calls, child queues or orchestration
scripts sit around the graphs. `test_reject_next` is an explicitly test-only,
owner-controlled fault injection before dispatch; it checks exact retry bytes.

Reducer state is private to `rechain/reducers/work`; read-only selectors expose
summaries. A standard Rechain idempotency reducer precedes it, with replay
normalization and bounded pruning on an unrecorded maintenance chain. Every
successful action has one permanent block. Each workflow owns its self-contained
`memory/v1.mo`. The seven graphs share the engine and transport, not their memory.

The tests exercise same/cross subnet execution, typed parallel joins, inline
local work, scheduled choices, rejection/catch, finite business retry, the exact
saved request, original-caller forwarding, a stopped child, progress at other
peers, real upgrades while awaiting a block, budget yields, authorization and
idle behavior. An eight-cell case checks every graph and permanent block count,
then targets cells across the fourth/fifth-cell boundary to catch disconnected
routing. The library's separate transport suite covers lost/duplicate
acknowledgements, prefix gaps, event fences, unknown routes and backoff.
The scheduler suite covers serial continuation rejection on stop/start, stopped
upgrades, removed drivers and zero idle traffic. Stop/drain outstanding callbacks
before upgrading a busy canister; Motoko rejects upgrades with live callbacks.

Reactor coordination bindings belong to Takt's single V1 memory contract.
Workflow migration cannot retarget outstanding event addresses; their original
definition remains bound until they resolve.
