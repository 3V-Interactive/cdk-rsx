# First stable RRts Heavy16 baseline

The new stable implementation completes the same work as retained RRT without
errors, but costs **21.03 times as many instructions** and **7.12 times as many
rounds**. This is a correctness-qualified baseline for optimization, not a fast
replacement for retained RRT.

## Matched complete workload

| Complete workload, including ordinary maintenance | Retained RRT | Stable RRts |
| --- | ---: | ---: |
| Replicated metered instructions | 105,190,233,309 | 2,211,971,170,483 |
| Completion rounds, 600 ms each | 49 | 349 |
| Simulated completion time | 29.4 s | 209.4 s |
| Admission-to-completion latency, p50 | 4.8 s | 183.6 s |
| Admission-to-completion latency, p95 | 11.4 s | 201.0 s |
| Admission-to-completion latency, maximum | 18.6 s | 205.8 s |
| Peer batch calls | 2,434 | 10,518 |
| Finished replicated executions | 25,091 | 47,892 |
| Heap tracking instructions, included above | 61,361,120,000 | 57,697,520,000 |
| Logical heap capacity, entire 16-canister fleet | 269,484,032 B | 269,484,032 B |
| Logical stable capacity, entire fleet | 0 B | 325,779,456 B |
| Root / child workflows | 18,000 / 1,200 | 18,000 / 1,200 |
| Workflow visits / task attempts | 594,000 / 202,800 | 594,000 / 202,800 |
| Endpoint deliveries / accepted Wire frames | 180,000 / 360,000 | 180,000 / 360,000 |
| History blocks / typed block samples checked | 27,600 / 1,024 | 27,600 / 1,024 |
| Rejected admissions / execution errors | 0 / 0 | 0 / 0 |

Both use the original seven byte-identical JSON graphs, 16 canisters on one
subnet, 30 arrival rounds at 1,000 roots/s, 500M cooperative turn budgets,
1,024 batch items, 1,900,000 batch bytes, concurrency 4,096 and 40 callbacks.
Normal IC limits and DTS remain enabled. The stable primary workload takes
347 rounds, followed by two ordinary publication/maintenance rounds. All queues,
physical calls, permits and pending workflows drain; every certified tip reaches
1,724. Exact retry bytes match. The reducers are mostly synthetic: this does not
measure a multi-GiB business ledger.

Totals sum finished replicated updates, timers and callbacks. Query polling,
later management inspection, aborted DTS attempts and scheduler-only billing
are excluded. These are instructions, not cycle debits. Simulated time is not
mainnet throughput; logical capacity is neither live payload size nor RSS.

## What is stable

Growing durable domain state is stable: admissions, configuration/reducer
records, workflow execution/node/task state, ready/delayed queues, Reactor peers
and transport/publication records, block bytes/history and replay indexes.
Records use the new fixed codecs and offset-backed collections. Transient
services, decoded snapshots, call packets and scratch buffers remain heap values.

The one Store tree still keeps its directory, opaque attachments and small
stable-record descriptors in retained memory. KEEP preserves those kernel
anchors; a full logical/physical drain is required. This is **not a
heap-independent stable root**. The implementation does not restore the old
encoded-object engine or its encoded retained backend.

## Where instructions go

| Stable execution group | Entries | Instructions |
| --- | ---: | ---: |
| Reactor turns | 3,822 | 1,911,331,131,037 |
| Receive peer batches | 10,518 | 181,273,849,458 |
| Peer/self-call response callbacks | 14,340 | 87,045,011,531 |
| Ingress starts | 18,000 | 23,152,490,854 |
| Timer executor | 404 | 8,623,282,543 |
| Global timers | 404 | 277,914,908 |
| Timer response callbacks | 404 | 267,490,152 |

Reactor turns account for 86.4% of stable workload instructions. Their
1,911.331B total contains 7.038B measured heap tracking instructions. Even a
conservative bound charging every final stable region both access and dirty fees
in every turn permits at most another 189.924B stable tracking instructions.
Consequently **at least 1,714,369,531,037 instructions, or 89.695% of reactor-turn
instructions, fall outside those two page-fee classes**. That remainder includes
stable API/copy charges, codecs, collection operations and other Wasm/API
work; it is not a pure-computation counter. This bound applies to reactor turns,
not automatically to every execution or to the signed whole-run regression.

The [IC report](ic-costs.md) verifies that every nonempty stable read/write pays
`20 + length` instructions, even for repeated bytes. Additional source/destination
tracking charges depend on execution-local access history and the runtime's
first-read path. Heap traces do not include stable-source mapping fees.

The scheduler/controller, limits and continuation policy match the retained
artifact. Stable turns hit the existing budget-yield path 3,822 times; native
turns hit it zero times. Stable sends encode packets inside the active Store
frame before spawning; native sends encode in the deferred future. This preserves
the message bytes and behavior but changes the phase under the turn budget.
Batch counts and dynamic protocol schedules are therefore outcomes, not fixed
inputs. Callback table indices are artifact-specific and must not be matched by
their numeric labels across Wasms.

The next profiling target is stable record access, mutation/writeback, node-table
and collection I/O inside reactor turns. These results do not yet isolate their
individual shares. Eliminating first-touch page fees alone cannot remove the
demonstrated dominant cost.

## Exact artifacts and verification

- Final retained control: source `44c9a3c006f9c6285fa8c59c27a60530c914b26d`,
  Wasm `d24e60873685546bf669165c34d567afa893906ae665f03591532a7646719ac3`.
- Final stable candidate: source `c99ce21f508f2bbb58b8633cd82af1f2cc82f678`,
  Wasm `3080b0ed4e757855b663193088d3af3232a187310f132937a1e1746bff92dce1`;
  3,068,738 bytes. Its canonical build preserves all 542 recorded inputs and its
  public Wire schema equals native RRT's.
- Server: PocketIC 16.1.0, binary SHA-256
  `1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c`;
  host client `@dfinity/pic` 0.16.1 and `@icp-sdk/core` 6.1.0.
- Final stable result SHA-256:
  `92c3d7b8671f84701ed372373b93bacd96d1ec4f39c686e79e525e9c313d127b`.

The first stable candidate, `fa431f1d…`, and the completed test-port candidate,
`3080b0ed…`, are distinct Wasms. A fresh full run of the latter reproduces every
replicated total, function total, page total, completion round, latency, peer
call count and final capacity reported above. This equality was measured, not
inferred from the description of the intervening source changes.

The final stable artifact also passes all five public application lifecycle
gates: drained KEEP preserves durable state and 80 sampled blocks; fresh work
completes afterward; pending work rejects KEEP without state loss; the original
wait subsequently completes and drained KEEP succeeds. The separate SDK stable
probe passes ten lifecycle gates, including whole-image trap rollback, forgotten
writer rejection, reference-count/reuse checks and V1-to-V2 conversion that
preserves an 80-byte collection carrier with only nine stable bytes changed.

The SDK native suite passes 291 checks with nine ignored documentation examples;
native RRT passes 176; RRts passes 163 native tests and five compile-fail
doctests. Its separate state-contract fixture passes 14 native tests and two
intended compilation failures. Generated workflow output and rejection snapshots
are unchanged. These are separate cohorts, not an aggregate unique-test count.

The workload and unchanged-source guard succeed. The frozen worktree's original
auditor assumes native `rrt/` graph paths and fails only during postprocessing.
The current auditor selects `rrt/` or `rrts/` from the manifest while retaining
all seven exact graph hashes and every settings/work/drain check. Rerunning that
auditor passes without rerunning or editing the measured workload. Original
wrapper diagnostics and the correction receipt are preserved.

## Reproduce and inspect

Build with `rrts/tools/build.py`; run the shared `rrt/tools/run-heavy.py` with
`--source-root`, `--artifact` and `--output`. Worktrees need their pinned host
dependencies installed or linked before launch. The placement and ownership
details are in [the port report](rrts.md); independent cost and source review is
in [the IC review](stable-heavy16-ic-review.json).

[Qualification metadata](qualification) preserves the exact final source
archive, build metadata, raw result and all sixteen compressed completed traces.
Executable binaries are intentionally omitted; their hashes remain pinned.
The archived metadata can be checked without the temporary worktrees:

```sh
node rrt/tools/audit-heavy.mjs \
  research/experiments/2026-10-20-stable-runtime/qualification/run \
  research/experiments/2026-10-20-stable-runtime/qualification/build \
  --archived-metadata
```

Original run directories are `rrt/tmp/stable-round1/native-final-heavy16`,
`rrts-heavy16` and `rrts-final-heavy16`. The shared trace viewer is on port 8090;
the final stable run's trace is instance 123, retained after canister deletion.
