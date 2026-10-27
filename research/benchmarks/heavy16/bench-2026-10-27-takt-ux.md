# Takt authoring qualification — 27 October 2026

Conventional registration, enum-derived stage payloads and improved compiler
errors preserve the matched Heavy16 instruction totals **exactly** for both
engines.
The [authoring guide](../../../docs/takt-authoring.md) owns current usage;
[design and source checks](../../experiments/2026-10-27-takt-ux/README.md)
explain this change. It improves authoring and catches invalid declarations at
build time; it is not a runtime optimization claim.

## Matched results

| Metric | Nyxus before | Nyxus after | Hylix before | Hylix after |
| --- | ---: | ---: | ---: | ---: |
| Complete replicated instructions | 91,484,715,478 | 91,484,715,478 | 369,549,382,483 | 369,549,382,483 |
| Included Wasm page instructions | 47,676,720,000 | 47,676,720,000 | 51,906,080,000 | 51,906,080,000 |
| Complete simulated duration | 29.4 s | 29.4 s | 39.0 s | 39.0 s |
| Root p95 latency | 12.6 s | 12.6 s | 28.2 s | 28.2 s |
| Workflow p95 latency | 11.4 s | 11.4 s | 27.0 s | 27.0 s |
| Physical peer calls | 2,434 | 2,434 | 2,009 | 2,009 |
| Grown fleet Wasm capacity | 269,484,032 B | 269,484,032 B | 269,484,032 B | 269,484,032 B |
| Grown fleet stable capacity | 0 B | 0 B | 273,940,480 B | 273,940,480 B |

Instruction, page, latency, duration, capacity, call and work deltas are zero.
The whole recorded latency distributions and primary/tail totals match, not
only the displayed p95. Root latency begins at durable request receipt and
excludes the IC ingress queue; workflow latency begins at admission. Capacity
is grown logical memory across sixteen canisters, not live payload or RAM.
Recorded cycles match for RRT; Hylix records
915,498,713,832 before and 915,498,713,843 after (+11 cycles). Its cause is
unidentified; this is separate from the exactly equal instruction totals.

Each run completes 18,000 roots plus 1,200 children: 594,000 steps, 202,800
attempts, 180,000 endpoint messages, 27,600 dispatches and 360,000 Wire items.
All finish without failed work, rejected ingress, traps or reoffered frames,
with empty application/transport/scheduler queues and physical slots. The
harness verifies 1,024 sampled canonical blocks and final certification cursors.

## Controls and interpretation

Before source is `0363af02fc721e1b8fa19994e9f7add22d0a50cc`; both after
artifacts are `b746e1f44c2368ae806c5112f688e68d74e617e9`. Source was frozen
through each build and run. Both sides use SDK
`33f54b62b46a6693ff6e193a752e052eaa124884`, the same physical build path,
pinned compiler and canonical wasm64 transformation, and PocketIC 16.1.0 binary
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.

Configuration stays sixteen same-subnet canisters, thirty 600 ms arrival rounds,
1,000 roots/s, 500M turn budget, concurrency 4,096, forty callbacks and
1,024-item / 1,900,000-byte batches. Runtime harness sources match. The auditor
changes only its exact candidate graph pins and the graph-count label; its work,
source, quiescence and trace assertions remain intact.

Public Wire interfaces and memory-tool metadata are byte-identical per engine.
The latter includes static boundaries and startup/admission configuration;
unchanged application memory fields are established separately by the pinned
source verifier. Source review also expands imports to compare all Operations,
Rules and Flows bodies. Raw JSON hashes intentionally differ: schema links,
module bindings, enum stage arrays and explicit operation ports changed. All
fourteen ordered graphs and persisted payload contracts retain their business
meaning. Generated definition signatures change with the new authoring inputs;
no compatibility reader or old-format adapter is retained.

Complete instructions include page fees and the ordinary publication/maintenance
tail. Discarded query instructions stay separate. Scheduler-only costs and
aborted DTS attempts are absent from this finished-execution metric. This is
one matched run per arm, not a statistical or mainnet-throughput claim; host
wall time is not used to establish nonregression.

## Validation and evidence

Both full native workspaces pass: 275 RRT tests and 264 RRts tests, including
38 compiler fixtures across the workspaces. They cover carrier coverage and
payloads, private schemas, escaped borrows, participant safety, reused handlers,
planner request/action types, name resolution and authoring diagnostics.
The source verifier rejects nineteen forbidden mutations. Real project-check
smokes validate a complete app, remap a deliberately missing Operations name
to its JSON field, and pass after restoration. Repeated scaffolding preserves
all existing files and leaves the memory contract explicitly handwritten.

[Compact evidence](evidence/2026-10-27-takt-ux/capture-index.json) preserves
exact manifests, results, audits, source archives, native checks and failure
logs with their original paths and hashes. Complete raw trace shards remain in
`/dev/shm/newstack-takt-ux-20261027/results/`; these compact copies are not a
standalone build or raw replay bundle. The
[frozen baseline review](../../experiments/2026-10-27-takt-ux/baseline-review.md)
and [final independent review](../../experiments/2026-10-27-takt-ux/final-review.md)
separate source equivalence from measured execution evidence.
