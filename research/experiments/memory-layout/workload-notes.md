# Workload fidelity and trace assumptions

This is a deterministic, standard-library Python discrete-event model of working
sets. It does not execute Motoko or Rust, reproduce Store allocation addresses,
estimate instructions per application operation, or qualify an RRT optimization.
`sim/workloads.py` and the independent placement model communicate only through
the [trace contract](trace-spec.md). There are no production changes or PocketIC
builds in this experiment.

## Source review

The checked sources are the current working-tree RRT implementation on
2026-10-19. Links identify the behavior used to shape this model; the chosen byte
sizes, synthetic delays and conceptual index below are assumptions rather than
measurements extracted from these files.

| Source | Observation | Consequence for the model |
| --- | --- | --- |
| [Fanout graph](../../../rrt/bench/fourcans/src/workflows/fanout/fanout.takt.json), [operations](../../../rrt/bench/fourcans/src/workflows/fanout/operations.rs), [memory](../../../rrt/bench/fourcans/src/workflows/fanout/memory/v1.rs) | Twelve remote read-only observations join before one local close; progress carries small request/reply values and block references. | Workflow state is small. Branch requests, remote work, result frames and joins are distinct actions. `fanout` can be set to twelve, although the compact mixed default uses two. |
| [Heavy-work accounting](../../../rrt/bench/fourcans-rsx/bench/load.mjs), [page-profile interpretation](../rrt/page-access-hotspots-2026-10-19.md) | Heavy16 emphasizes Fanout and small scalar observations. Actual entries do different amounts of work, and profiling changes batching substantially. | These traces are RRT-shaped workload families, not an exact heavy16 replay or a fitted co-access graph. No simulated rate is reported as RRT throughput. |
| [Fourcans reducer memory](../../../rrt/bench/fourcans/src/ledger/memory/v1.rs), [selectors](../../../rrt/bench/fourcans/src/ledger/selectors.rs), [reducer](../../../rrt/bench/fourcans/src/ledger/mod.rs) | This benchmark reducer stores scalar counts and total, rather than a large business map. Dispatch prepares, commits and records an original block before returning. | A zero-record transport case reads shared scalar business state. Larger map cases are explicitly a separate application stress axis. A modeled reducer validation and its commit stay in the same physical execution. |
| [Market-token balance schema](../../../rrt/examples/market-token/src/ledger/balances/memory/v1.rs), [balance operations](../../../rrt/examples/market-token/src/ledger/balances/mod.rs) | Balances, allowances and expiration are indexed business maps; default account and allowance limits are 100,000 each. Validation reads reducer-owned state. | Larger indexed business collections belong to reducers, independently of small workflow progress. The 100,000-record case is plausible scale sensitivity, not a measurement of the Fourcans map size. |
| [Takt engine](../../../rrt/crates/cdk-rsx-takt/src/engine.rs), [workflow driver](../../../rrt/crates/cdk-rsx-takt/src/driver.rs), [Reactor scheduler](../../../rrt/crates/cdk-rsx-reactor/src/scheduler.rs) | `run_one` processes one ready/launch work item, and the shared scheduler repeatedly selects driver work within an execution budget. | Many workflow steps and reducer commits share a turn's tracking sets. `steps_per_turn` is a fixed synthetic work cap, not an instruction budget calibration. |
| [Reactor transport](../../../rrt/crates/cdk-rsx-reactor/src/transport.rs) | Receive stores frames and publishes incoming readiness synchronously. Exchange preparation batches saved outgoing frames. ACK handling removes accepted prefixes; handler processing is separate from receipt. | Receive allocates/enqueues delayed handler entries in that same execution. Sender and receiver bodies are different objects. Sender frames remain live through the ACK callback, even if application work has finished. Both batch-item and batch-byte limits apply. |

## Proposal review

Execution working sets are the useful placement unit. A lifetime-long workflow
domain alone does not predict the working set of a turn that advances many
workflows. The model therefore separates workflow heads, nodes, progress, ready
entries and outgoing headers into distinct logical collections. Ordinary records share size-class pools;
actual business index nodes request the tree pool. Locality can improve without moving or
changing logical ownership of an object.

The proposal needs comparison with dense shared allocation. A private 64 KiB
region per tiny workflow would be a weak baseline and can consume excessive
memory. Compare high-water memory and execution tails as well as average access charge.
Shared routing and written data remain single objects. The paired shared scenarios
isolate the effect of an additional shared write from the effect of hot keys.

The concrete trace generator corrects three tempting shortcuts: it does not make
one remote branch and its reply one physical execution, it does not retire a
sender frame when the receiver stores it, and it does not process only one
workflow step per ordinary turn. It also keeps reducer search paths and
application controls explicit rather than treating the business map or queue
metadata as free.

Physical allocator directories, region headers and free-space controls belong
to the placement engine. Application queue heads, indexes, reducer controls,
saved frames, retained results and log records belong to the workload. This
boundary avoids counting a directory twice. Allocation initialization belongs
to the engine; the generator does not emit a second initialization write for
every new object.

## Simplified application

Each canister has an independent address space and its own control objects,
business map, transport lanes and history. IDs such as `engine:control` and
`record:3` deliberately repeat in different canisters. No cross-canister pointer
can resolve an object. Setup uses separate `measure:false` executions and leaves
all population resident for steady-state memory accounting.

A workflow has a 128-byte execution head, a 96-byte node record and a 192-byte
progress record. Ready entries are 40 bytes. These are intentionally small,
chosen working-set sizes, not Rust layout claims. Workflow-head lookup is direct
in this model; it does not reproduce Takt's execution/node map traversal or all
Store ownership machinery. The map workload's explicit index is business state,
not a claim to include those omitted engine indexes.

The first local step prepares zero or more remote branches. Each branch has a
launch step and a later join step. Remaining local steps run after all branches
join. Every local step optionally commits to the local reducer. A remote branch
either observes a business value or executes one reducer commit before returning
a distinct result frame. The healthy trace checks the exact source, destination
and branch identity of each result. It never creates a replacement effect.

Public ingress admits one workflow per physical message by default. A finite
burst supplies separate ingress messages at the same synthetic tick, bounded by
`active_limit` per canister. Completion admits waiting roots. This is an offered
burst/concurrency model, with an external waiting queue, rather than a measured
ingress scheduler or sustained arrival-rate model. `ingress-batched` explicitly
changes admission batching as a sensitivity case.

A turn processes up to `steps_per_turn` eligible ready items. Work enqueued within
the same turn can run in it. Future due items do not block other eligible work;
the generator uses a conceptual due index and coalesces scheduled turns. This is
a fixed FIFO order among eligible items, held identical for all placement
policies; it is not a cost-exact reproduction of Reactor's priority/fairness
algorithm. The trace includes queue-head and entry reads/writes, rather than
charging Python's queue operations as Wasm instructions.

Each sender/destination lane permits one outstanding exchange and packs frames
under both `batch_items` and `batch_bytes`. The default byte limit is 1,900,000.
Saved headers are 80 bytes; request bodies use `payload_bytes`, and scalar result
bodies are 96 bytes. Encoding allocates/frees a temporary batch buffer in the transient arena,
separate from retained workflow, queue and saved-frame storage. Both arenas
share the same canister-wide tracking sets. Receive
allocates its own decode buffer and owned frame objects, queues handler work
synchronously with a due tick, and schedules a later sender ACK callback.
Incoming frames stay live until a later turn consumes them. ACKs can precede
consumption; delayed ACKs can keep sender objects alive after workflow completion.
The saved exchange and queue aliases are released together in the ACK callback.
This omits the small post-ACK destruction gap possible in a concrete transport.

The model uses lossless delivery and complete accepted-prefix ACKs. It does not
model duplicate delivery, retries, partial-prefix suffix retention, timeouts,
blocked unresolved effects, canister upgrades, financial replay horizons or
recovery. Those guarantees are outside the simulation's qualification. Changing
placement never changes ordering, identities, delays, ACK contents or work.
Cleanup delays for synthetic replay records are lifetime knobs, not proposed
changes to the real 24-hour participant replay contract.

Business records are 160 bytes by default. A fixed synthetic 16-way index has
320-byte nodes, one routing slot read per level, and separate value records.
All index nodes declare `pool="tree"`; value records use the shared pool.
Key selection still uses logical shards, which are not placement hints. A lookup touches its full index path and 64 bytes of one value. A commit
then writes 16 bytes in that value and a reducer control, allocates a 96-byte
temporary reservation and a 64-byte synthetic replay-index record, and appends a
permanent 128-byte block. Temporary records retire after a configurable delay.
This is a fixed-index increment workload: it does not reproduce an exact Rust
Map fanout, rebalance algorithm, financial transfer or validation rule.

The original/default `cleanup_batch=1` places each scheduled cleanup job in a
separate physical execution. One job retires either a result or the reservation
and replay record for a commit. This can overstate cleanup entries and page charges relative to a bounded driver
that processes many records per turn. The mixed control has 256 cleanup
executions versus 32 workflow turns; reducer-only controls have 384 cleanup
executions versus twelve reducer turns. These are synthetic execution counts,
not actual RRT cleanup scheduling. The real [Rechain cleanup driver](../../../rrt/crates/cdk-rsx-rechain/src/cleanup.rs)
reconciles due work through the shared scheduler.

The optional `cleanup_batch` sensitivity accepts budgets from one to 256 due
jobs per execution. It combines only consecutive jobs for the same canister at
the exact same due tick. A job contributes at most two records. It never moves a
free before its due tick, moves it across another queued event, changes its
position relative to application work, or changes logical object operations.
An intervening other-canister event also ends the batch. This is a conservative
bounded-cleanup sensitivity, rather than an implementation of Reactor's driver
selection. The default and batched traces intentionally have different execution
boundaries; within each setting every placement policy receives the exact same
trace.

Uniform keys are sampled within the operation's shard. Under skew, a configured
fraction targets the hottest fraction of that shard. `shared_fraction` instead
selects a small global key set across shards. Shared immutable routing and a
separate optionally written shared counter are single logical objects, never
copies placed into multiple domains.

Workflow completion retires active head/node/progress records and stores one
160-byte result record. Cleanup later retires most results; selected results can
remain live to create holes beside churn. This coalesces the real retained
execution representation. Permanent history blocks remain live, although this
model omits Publisher/history-reader traffic. A finished workflow does not free
its outstanding transport frames.

All times are arbitrary integer scheduling ticks. They establish physical
execution boundaries and overlapping lifetimes; they are not milliseconds,
replica rounds, instruction costs or a latency prediction. Encoding/copy buffers
are assumptions recorded as explicit objects and accesses. `copied_bytes` counts
the two modeled batch-buffer copy stages; allocation initialization is reported
separately by the engine. There is no claim that `memory.grow` dirties all reserved
bytes or that Rust performs exactly these copies.

## Workload matrix

All scenarios use the same generator and the same trace contract. Configuration
changes describe different workloads; placement comparisons always use an
identical configuration and seed. Baseline mixed workload: four canisters, 64
roots, at most 16 active roots per canister, three local steps, two remote
observations per root, 32 ready items per turn, and sixteen frames per batch.

| Scenario or matched pair | Distinguishing condition |
| --- | --- |
| `workflow-turns` | 192 roots, eight small local transitions each; no business-map commits or remote frames. |
| `transport-acks` | Four remote observations per root, no indexed business map; scalar reducer observations. |
| `reducer-uniform` / `reducer-skewed` | Same 16,384 business records and 384 commits; uniform versus 90% hot-subset sampling. |
| `reducer-large` | 100,000 business records over two canisters, plus the complete conceptual index; 384 commits. |
| `mixed-batched` / `batch-1` | Same work and turn cap; sixteen versus one frame per transport batch. |
| `mixed-batched` / `turn-step-1` | Same work and transport cap; 32 versus one ready item per physical turn. |
| `mixed-batched` / `ingress-batched` | One versus up to eight workflows admitted in an ingress execution; this is an explicit synthetic sensitivity. |
| `concurrency-low` / `concurrency-high` | Same 128 roots; two versus 32 active roots per canister. |
| `lifetime-short` / `lifetime-long` | Joint transport/temporary/result lifetime sensitivity; long case also retains every seventh result. This pair does not isolate one lifetime parameter. |
| `shared-read-only` / `shared-records` | Same 80% shared hot keys; the second adds one shared written-counter access per workflow step. |
| `size-boundary` | Request bodies of 65,504 bytes; small headers/alignment can force tracked-region crossings. |

Custom sweeps can vary the same JSON settings without creating a second workload
implementation. Configuration validation bounds canister count, population,
individual sizes, fanout, batch limits and a conservative event-volume estimate.
The large default case creates about 119,000 event dictionaries, mostly setup;
events are streamed and no giant trace file is required. A full scenario table
must report the actual logical work and memory; a smaller trace is not credited
with a placement speedup merely because it does less work.

## Checks and reproduction

From the repository root:

```sh
python3 -m unittest discover -s research/memory-layout/sim -p test_workloads.py -v
```

For a cleanup sensitivity, run each setting with the same three policies:

```sh
python3 research/memory-layout/sim/run.py --scenarios mixed-batched reducer-uniform reducer-skewed --seeds 1 --family rrt --policies dense segmented hybrid --set cleanup_batch=32 --out tmp/memory-layout/cleanup-batched
```

Cleanup tests compare batching settings after projecting away physical begin/end boundaries:
all object operations remain in the same canister/phase/due-tick order, semantic
work and final live objects/record writes stay equal, and non-cleanup execution
counts stay fixed. Batches respect their job budget. Full trace hashes and the
placement engine's event-number-sensitive write histories need not match across
different cleanup settings; placement comparisons within a setting must match.

The tests independently validate execution contiguity, canister-local object
identity, allocation uniqueness, byte bounds, no use after free/double free,
delayed receive consumption, ACK-only sender retirement, result retention and
final permanent-block counts. Every synthetic record update increments one
abstract business value; summing those writes must equal the exact expected
commit total. `expected_work(config)` also gives exact workflow, step, remote,
frame and retained-result totals without inspecting placement.

The trace has no concrete payload bytes or financial amounts. Final-state
equivalence therefore means identical logical live objects and write histories,
with exact semantic work, rather than a claim to reproduce a deployed ledger's
bytes. The placement runner must compare complete trace/work/final-object digests
across policies. The generator tests check deterministic traces and explicit tree-pool and
transient-scratch lifetimes. The focused suite also covers public-ingress-one and the byte-bound
packing case identified during independent source review.

Initial checks passed with Python 3 standard library only. The workload module
does not depend on the placement implementation. Independent SDK/source review
prompted the receive-boundary, ingress and batch-byte corrections described
above; the resulting assumptions remain deliberately narrower than actual RRT
correctness and lifecycle qualification.

## Large ledger family

The separate [ledger model](hybrid/ledger-notes.md) represents three fully
populated B+trees at a nominal aggregate 2 or 4 GiB slot-capacity target, with
sparse host representation. It owns its own exact tree searches, mutable
financial values and split tests; the simpler RRT index above is not relabeled
as a GiB-scale ledger. Both consume the same placement kernel and report their
assumptions and semantic work separately.
