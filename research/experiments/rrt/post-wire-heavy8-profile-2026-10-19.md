# Post-Wire heavy-eight instruction attribution

One diagnostic build of the existing `instruction-profile` feature places most
measured work inside workflow step and completion bodies. It does not establish a Store-only
cost or qualify a tracing replacement. No runtime source or profiler was added.

Frozen source is main `669d1e77`, with nine root operations and nine inclusive
Reactor phases. Full native/wasm64 locked offline metadata passed. The canonical
parallel build used 16 jobs per stage, both content/checksum freshness settings,
and 564 unchanged inputs; native took 98.35 seconds and the complete build took
155.64 seconds. The fresh DID includes the profile query and no mask/detail
endpoint. The existing complete-entry observer preserves original function bodies
and covers raw Wire timer callbacks. No profile-mask argument was passed.

The [receipt](post-wire-heavy8-profile-2026-10-19.json) pins source/build/artifacts,
commands and raw outputs under `rrt/tmp/perf-round7/`. Controls remain the qualified
Wire `5938b760` artifacts and runs; none was rebuilt or rerun. Current main adds
unused-code cleanup, market-only source and private archive/lifecycle follow-ups.
The Fourcans producer subtree, Store and Takt hot source are unchanged. Results
below describe this diagnostic composition, not a perfectly isolated per-probe tax.

## Complete work and perturbation

The unchanged heavy recipe uses eight canisters, 1,000 ingress/s for 30 arrival
rounds, 600 ms rounds, 500,000,000 instruction turns, concurrency 4,096, batches
1,024 / 1,900,000 bytes and 40 callback units. Existing setup and six-round
steady-rate reporting warmup are unchanged; whole-entry totals include the entire
offered workload. Ordinary and observer artifacts run in independent PocketIC16
instances. Wall time is not a throughput comparison.

All arms complete 19,200 workflows, 594,000 steps, 202,800 attempts, 180,000 endpoint
deliveries, 27,600 blocks and 360,000 frames, with 512 canonical/certificate checks.
RRT transport/workflow/callback tails and errors are zero. Existing endpoints do
not expose Store retirement backlog; this is not a claim of zero deferred Store
reclamation. Raw per-canister Counter0 sums and both callback closure equations
match. Before/after operation, phase and whole snapshots are retained.
The raw maximum fields are lifetime maxima, not maxima restricted to this interval.

The final sampled `certifiedThrough` prefixes are
`[3410, 2713, 3180, 3449, 3449, 3449, 3449, 3449]`, matching between profile arms;
the control reports 3449 everywhere. All 512 selected block/certificate checks
pass, but this does not establish that every final block was certified at the
snapshot. No extra ticks or drains were added to change that observation.

| Measurement | Qualified Wire control | Profile feature |
| --- | ---: | ---: |
| Complete observer instructions | 548,096,775,754 | 551,263,404,020 (+0.57775%) |
| Ordinary rounds / physical batches | 114 / 2518 | 91 / 2796 |
| Ordinary latency p50 / p95 / max, s | 53.4 / 60.6 / 63.0 | 39.0 / 48.0 / 49.8 |
| Ordinary cycle debit | 1,282,108,569,301 | 1,291,387,537,306 (+0.72373%) |

Both profile arms have identical placement and latency. The 114→91-round change
and 2,518→2,796 batch change are material profiling perturbations even though
whole instructions rise only 0.58%. Logical Wasm high-water after drain changes
9,168,224,256→9,142,272,000 bytes across eight canisters; stable extent is unchanged.
These are allocated address-space lengths, not live bytes or RSS. Do not promote
the faster rounds as a production optimization or subtract a fixed probe cost.
Public `start` falls from 94.103B to 87.801B instructions despite unchanged handler
source, further showing that these are perturbed artifact-level intervals.

## Root operations

Instructions below are billions, divided by the **551.263B diagnostic whole**,
not the old control. Entry/body/exit partition one measured root operation with
bookkeeping gaps. The table is not a disjoint whole-workload decomposition.

| Operation | Calls | Entry B | Body B | Exit B | Body / whole |
| --- | ---: | ---: | ---: | ---: | ---: |
| Receive | 2,796 | 0.328 | 20.846 | 0.007 | 3.78% |
| Process | 360,000 | 0.743 | 40.785 | 0.629 | 7.40% |
| Fanout | 1,200 | 0.054 | 0.357 | 0.033 | 0.06% |
| Prepare | 2,796 | 0.013 | 4.001 | 0.004 | 0.73% |
| Finish | 2,796 | 0.683 | 5.259 | 0.049 | 0.95% |
| WorkflowStep | 927,914 | 7.809 | 266.382 | 5.334 | 48.32% |
| WorkflowCompletion | 178,800 | 0.292 | 65.830 | 0.313 | 11.94% |
| WorkflowNativeReply | 0 | 0.000 | 0.000 | 0.000 | 0.00% |
| WorkflowReadiness | 246,201 | 1.187 | 15.349 | 0.420 | 2.78% |

`Actor::update` performs root access admission and `reclaim_step(8)` before the
body; write finalization occurs afterward. Entry/exit therefore locate that
boundary work, while collection admission, payload copies, owning reconciliation
and business work remain inside bodies. Public ingress `start`, some handler
publication/finalization and runtime drops are outside these operation probes.
The zero NativeReply row means that the native-call reply path was not exercised;
controlled Reactor transport was exercised throughout.

## Inclusive phases

| Phase | Calls | Instructions B | / diagnostic whole |
| --- | ---: | ---: | ---: |
| Router | 180,000 | 6.333 | 1.15% |
| PrefixStorage | 360,000 | 17.983 | 3.26% |
| FrameRead | 720,000 | 3.236 | 0.59% |
| AcknowledgementRemoval | 2,796 | 2.685 | 0.49% |
| WorkflowCommand | 927,914 | 207.759 | 37.69% |
| SchedulerReconcile | 52,351 | 10.473 | 1.90% |
| ControllerTurn | 840 | 416.339 | 75.52% |
| WireEncode | 5,592 | 1.971 | 0.36% |
| WireDecode | 5,592 | 6.942 | 1.26% |

ControllerTurn encloses scheduler work and workflow/root operations. WorkflowCommand
is `engine.run_one` inside WorkflowStep; Router is inside Process. These totals
overlap and must not be added. WorkflowStep body minus its nested WorkflowCommand
is 58.623B (10.63% of whole), covering work outside that measured command and probe
bookkeeping, not a proven single overhead source.

WireEncode/Decode cover peer Batch+ACK only: together 8.913B (1.62%), each with
5,592 samples = twice the 2,796 peer batches. They do not cover headerless Takt
and coordination payloads, canonical blocks, private turn frames or SDK timer
frames. Those costs remain in containing operations and whole entries.

The measured WorkflowCommand and Completion bodies justify examining the existing
engine load/save/lookup seam. They do not isolate NativeMap copies, graph edges,
allocator work or tracking faults, and do not price a replacement tracing heap.
Any region backend still needs exact foreign Store ownership or a pointer-closed
catalog, explicit authority/removal semantics, durable growth and all bounded
cleanup charged. No additional build, fine profiler, SDK suite or lifecycle gate
was run for this diagnostic.
