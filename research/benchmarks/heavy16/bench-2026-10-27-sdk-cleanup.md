# SDK crate cleanup qualification — 27 October 2026

The cleanup preserves complete Heavy16 instructions, page fees, work and
recorded latency summaries for both Nyxus RRT and Hylix RRts. The
[experiment](../../experiments/2026-10-27-sdk-crate-cleanup/README.md) records
scope and decisions; the current SDK crate map describes package ownership.

| Metric | Nyxus control → cleaned SDK | Hylix control → cleaned SDK |
| --- | ---: | ---: |
| Complete replicated instructions | 91,484,715,478 → 91,484,715,478 | 369,549,382,483 → 369,549,382,483 |
| Included Wasm page instructions | 47,676,720,000 → 47,676,720,000 | 51,906,080,000 → 51,906,080,000 |
| Complete simulated duration | 29.4 s → 29.4 s | 39.0 s → 39.0 s |
| Root p95 latency | 12.6 s → 12.6 s | 28.2 s → 28.2 s |
| Workflow p95 latency | 11.4 s → 11.4 s | 27.0 s → 27.0 s |
| Grown fleet Wasm capacity | 269,484,032 B → same | 269,484,032 B → same |
| Grown fleet stable capacity | 0 B → same | 273,940,480 B → same |

Recorded latency equality covers scope, counts and p50/p95/maximum summary
objects, not an independently retained distribution of individual samples.
The earlier authoring report called those objects distributions; that wording
was too broad. Its saved evidence supports equality of these summaries.
Root latency begins at durable request receipt, excluding the IC ingress queue;
workflow latency begins at admission. Grown memory is capacity, not live payload
or resident RAM. RRT cycles match; RRts records 915,498,713,843 → 915,498,714,717
(+874). Its cause is unidentified, and it is separate from instruction equality.

Each arm completes 18,000 roots and 1,200 children: 594,000 steps, 202,800 attempts,
180,000 endpoint messages, 27,600 dispatches and 360,000 Wire items. Final state,
physical calls, ordinary maintenance tail and queue/slot drain match controls.
There are no failed workflows, rejected ingress, reoffered frames or traps;
1,024 sampled canonical blocks and final certification cursors are verified.

## Source and measurement controls

Candidate SDK is `65ea04622ab5eff96363deb167dad74b20bcdf95`, with harness code
`21d4c05815378e47b70d3fd9c4c1b32c6f680e10`. The unchanged controls come from
[the authoring qualification](bench-2026-10-27-takt-ux.md), SDK `33f54b62` and
harness `b746e1f4`. Their exact existing binaries/receipts were rehashed and
reused; they are not relabelled as new builds. Candidate builds use the same
physical source paths, pinned compiler, canonical wasm64 preparation and
PocketIC binary `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.

Runtime harness, topology, configuration and workload are unchanged: sixteen
same-subnet canisters, thirty 600 ms arrival rounds at 1,000 roots/s, 500M turn
budget, concurrency 4,096, forty callbacks and 1,024-item / 1,900,000-byte batches.
All application memory sources and workflow JSON match controls. The intended
Reactor profiling-label ownership move is the application library source change.
Public generated Wire sidecars and IC import/export contracts match controls.

Raw init/post-upgrade guard wrappers remain identical by disassembly. Both
binaries' static data/reset ranges grow sixteen bytes within their existing
64 KiB region; heap bases move accordingly. Bootstrap addresses, marker values,
retained layouts and grown memory capacity are unchanged. Source-policy hashes
change deliberately: this does not qualify baseline-to-cleaned-SDK KEEP.

Complete instruction totals include page charges and the ordinary maintenance
tail. Discarded queries remain separate; scheduler-only costs and aborted DTS
attempts are absent from this finished-execution metric. One matched run per
arm establishes this observation, not statistical or mainnet throughput claims.
Host wall time is not used to claim latency nonregression.

## Correctness and lifecycle checks

- SDK workspace: 970 passing tests, ten existing ignored cases; no new skips.
- Full RRT/RRts native workspaces: 275 / 264 passing tests. Default and
  profiling-enabled HRRT/Reactor checks pass, including all three label owners.
- Native graph: three tests, including the two moved independent oracle tests;
  JavaScript oracles pass.
- Actual four-canister RRT and RRts: drained KEEP preserves history, replay,
  counters, peers and metrics; fresh heavy work succeeds afterward; pending work
  rejects KEEP without state loss, then its original wait completes and KEEP
  succeeds.
- Actual graph canister: three shapes with 1,000 vertices and 10,000 seeded edges,
  twelve operation cases and fifteen KEEP/rollback/wrong-contract/growth checks.
  This is functional qualification, not a comparison with the larger graph runs.

The [source review](../../experiments/2026-10-27-sdk-crate-cleanup/reviews/ic-source.md)
and [independent numeric review](../../experiments/2026-10-27-sdk-crate-cleanup/reviews/final-numeric.md)
verify all four captures: 7,104 compressed shards and 175,470 finished rows,
artifact/source hashes, page ledgers, work and recorded summaries. Source IC
research is distinguished from the actual frozen measured binary.

[Compact receipts](evidence/2026-10-27-sdk-cleanup/capture-index.json) preserve
candidate manifests, source archives, results, native/lifecycle checks and
failure logs. [Control references](evidence/2026-10-27-sdk-cleanup/control-references.json)
point to unchanged earlier evidence by hash. Full raw traces remain under
`/dev/shm/newstack-sdk-cleanup-20261027/results/`; these compact copies are not a
standalone build/replay bundle.

Formatting failures were corrected before gates; an initial lifecycle command
lacked its output parent and failed before creating an IC instance. The first
harness documentation check ran in a sparse checkout and reported absent files;
the final check uses the complete checkout. These are preserved separately from
passing workloads, not counted as successful runtime evidence.
