# Motoko baseline for the RSX port — 2026-10-18

The fresh seven-workflow Motoko benchmark completed **5,555.56 logical endpoint
deliveries/second with 8 canisters** and **6,000.00 with 16 canisters**, including
the time needed to drain all admitted work. These are simulated IC time rates
from PocketIC, not mainnet throughput predictions. Rust must complete the same
workload and checks before we compare its results.

Raw evidence: [8 canisters](matched-large-2026-10-18/motoko-fourcans-8.json.gz)
and [16 canisters](matched-large-2026-10-18/motoko-fourcans-16.json.gz). Each
contains the harness, configuration, provenance, per-round observations,
per-canister final state and memory snapshots. Measurement timestamps are
2026-10-18T18:39:48.158Z and 2026-10-18T18:41:28.928Z respectively.

## Workload and execution settings

Both runs use freshly compiled source and unchanged, regenerated JSON
workflows. All seven workflow definitions are installed. Offered root work is
the original heavy mix: **12 Fanout : 1 Relay : 1 Scheduled : 1 Child**.

| Setting | Both runs |
| --- | --- |
| Topology | One subnet; same-subnet traffic; 8 or 16 canisters |
| PocketIC | Server 16.0.0; 4 execution threads |
| Replica limits | Normal limits, deterministic time slicing enabled; no benchmarking instruction-limit overrides |
| Wasm memory model | Memory64, verified from the artifact |
| Offered root ingress | 1,000/s; 600 per 600 ms round |
| Arrival interval | 30 rounds / 18 simulated seconds |
| Reactor batch limits | 1,024 items; 1,900,000 bytes |
| Scheduler instruction budget | 500,000,000 whole-message instructions, soft budget |
| Workflow concurrency | 4,096 |
| Callback capacity | 40 units, including 4 reserved control units |
| Workflow tracing / endpoint telemetry | Disabled |

Both runs admit **18,000 root workflows**, create **1,200 child workflows**,
complete **594,000 graph visits** and **202,800 task attempts**, deliver
**180,000 logical endpoint messages**, and commit **27,600 business blocks**.

A logical endpoint message is a completed Reactor router request/notification
delivery counted at its receiver. Response/event frames, deferred attempts,
duplicates and physical batch envelopes are excluded. Graph visits, task
attempts, workflows, business blocks and physical calls are different units.

## Results including complete drain

| Metric | 8 canisters | 16 canisters |
| --- | ---: | ---: |
| Completed logical endpoint deliveries/s | **5,555.56** | **6,000.00** |
| Completed root workflows/s | 555.56 | 600.00 |
| Completed workflows/s, including children | 592.59 | 640.00 |
| Total simulated duration | 32.4 s | 30.0 s |
| Additional drain after arrivals stop | 14.4 s | 12.0 s |
| Total rounds | 54 | 50 |
| Host wall duration | 65.329 s | 70.673 s |
| Physical application batch calls | 1,317 | 2,133 |
| Observed cycle debit | 590,236,335,972 | 632,367,520,776 |
| Admission-to-completion latency, p50 | 7.2 s | 5.4 s |
| Admission-to-completion latency, p95 | 15.6 s | 12.6 s |
| Maximum latency | 22.2 s | 22.8 s |
| Peak pending workflows | 8,312 | 7,687 |
| Rejected admissions / traps | 0 / 0 | 0 / 0 |
| Pending work after drain | 0 | 0 |

All 19,200 workflows succeed. Expected business counts, receipts, published
certified tips and latency coverage are checked; final observations show empty
queues and zero held permits. The published certified tip can lag the committed
tail; raw results preserve `certifiedThrough`. Canonical
block verification samples 512 blocks in the 8-canister run and 1,024 in the
16-canister run; all 27,600 blocks are counted, but not individually decoded by
that sample check.

Host duration depends on the machine and harness. Simulated duration is the
primary throughput denominator. Management memory snapshots happen outside
measured rounds; their calls can advance replica ticks and must not be silently
inserted as warmups inside a timed sequence.

## Arrival-window rates are not sustainable throughput

| Rounds 7–30, 14.4 simulated seconds | 8 canisters | 16 canisters |
| --- | ---: | ---: |
| Completed logical endpoint deliveries/s | 6,942.22 | 8,847.36 |
| Pending workflows at window start | 3,561 | 3,560 |
| Pending workflows at window end | 8,052 | 7,687 |

The backlog grows in both windows. Preserve these figures as observations, but
use the full-drain results above for the primary comparison. The historical
approximately **6,512.22/s** number was also an arrival-window rate: 16 canisters
on PocketIC 10, with backlog growing from 3,571 to 12,448. Its full-drain rate
was 4,225.35/s. It is not a fresh 8-canister control for this port.

## Artifact and memory after drain

| Metric | 8 canisters | 16 canisters |
| --- | ---: | ---: |
| Raw Wasm artifact, per canister | 4,205,827 B | 4,205,827 B |
| Logical Wasm memory, all canisters | 2,113,994,752 B | 3,221,225,472 B |
| Logical Wasm memory, per-canister minimum | 192 MiB | 192 MiB |
| Logical Wasm memory, per-canister maximum | 320 MiB | 192 MiB |
| Logical Wasm memory, per-canister mean | 252 MiB | 192 MiB |
| Stable memory, all canisters | 72 MiB | 144 MiB |
| Stable memory, each canister | 9 MiB | 9 MiB |
| Motoko RTS `heapBytes`, summed | 583,576,704 B | 1,377,096,032 B |

Logical Wasm allocation, the RTS heap counter, live application data and host
resident memory are different measurements. The management API reports
`wasm_binary_size = 850,448 B` per canister, an IC-accounted representation;
it is not the raw artifact size above. Apply the same distinctions to Rust,
including its reserved runtime address space.

## Instruction observations

| Motoko RTS cumulative lifetime delta | 8 canisters | 16 canisters |
| --- | ---: | ---: |
| Instructions, mutator plus GC | 192,087,326,018 | 202,437,624,348 |
| Per completed graph visit | 323,379.34 | 340,804.08 |
| Per committed business block | 6,959,685.73 | 7,334,696.53 |

These are deltas of Motoko's cumulative RTS counter, sampled after each round.
Accounting occurs when a message completes: time-sliced work can appear in its
finishing round, and trapped work is not retained. Native scheduler overhead is
excluded. This is **not** the replica's exact round instruction total, nor a
Rust operation-body or update-only endpoint counter. Rust whole-workload
instructions remain unavailable until an equivalent observer covers timers and
callbacks as well. Do not convert cycle debit into instructions. See
[instruction observation](workload-instruction-observation.md).

## Small-budget regression qualification

On this PocketIC release, 13 of the 14 original fourcans actor checks pass at
their original settings. The original **1 million instruction soft-budget**
case stalls: entry plus scheduler overhead exhausts the budget before the first
work item. Observed empty scheduler messages cost approximately 1.38–1.54 million
instructions; this is not an isolated entry-cost measurement. A 2 million
variant advances 79 visits, then stalls as the footprint grows.

An explicitly labelled **5 million budget variant** passes in 23 × 100 ms
rounds, completing all 240 visits and expected counts/receipts with zero
remaining permits. Both implementations should use that labelled variant for
the matched PocketIC 16 regression. This does not erase or reinterpret the
original 1 million / 2 million failures. These small-budget cases are separate
from the 500 million budget throughput runs above.

## Reproduction provenance

| Input | Revision / SHA-256 |
| --- | --- |
| Takt | `b7d4291088472309775676a0e7ffaa1da9ce421d` |
| Reactor | `be86e32e6638a2eee7439dfd4a889b654ac651ee` |
| Rechain | `e3e0f24e2f01f6b0239591fc093d134037c5d9ff` |
| Motoko compiler | `2.0.0-16-g9f6ebeedc` |
| Source inputs | `4499221b56606d8b0a2152d7591a95983d082436fcfe48f5b373ea19059bc1db` |
| Wasm | `0d0c398b486645575f8488725fe9db16cf1cf1943bdb66f49a4827e4e6a6a8de` |
| PocketIC server | `69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792` |

The [matched-run plan](matched-run-plan.md) records qualification and workload
requirements. The separate
[100,000-user chat baseline](motoko-chat-baseline-2026-10-18.md) covers 64
canisters across 8 subnets. Its population, timing and message units differ
from the seven-workflow table above.
