# Independent initial Heavy16 reconciliation — 2026-10-27

The initial candidate's performance regression is confirmed. Rejecting this
cohort is supported by matched work and the recorded instruction/latency
ledgers. This review does not select or measure the compact Store directory or
Hylix writeback changes now being developed.

The independently recomputed details and sampled raw shard identities are in
[initial-performance.json](initial-performance.json). No Cargo, builds, tests,
canister calls or server operations were run by this reviewer.

## Frozen cohort identity

Controls are the exact prior artifacts/results in
`/dev/shm/newstack-sdk-composition-20261027`. Initial candidates are in
`/dev/shm/newstack-kernel-prep-20261027`. Candidate runtime is SDK `d922af8` and
paired harness `f90b228eba1a33effbd6b37a6f408f963c849d5f`; subsequent SDK
documentation changes do not change its implementation. Controls retain their
original harness `4c91209e5d87503079b728e98dfcabe0a194378e` and archived source
closure. Later source changes cannot inherit these measurements.

| Cohort | Prepared Wasm SHA-256 |
| --- | --- |
| RRT control | `e70307d724167c8a96d246ab6e770276be342e782e3080c6e8654763cc4b33b8` |
| RRT initial candidate | `eb90e0905fd333bb0fae34dba89c4efa016d4391d4ace5c4e3c786e2cff5ef19` |
| RRts control | `ea7689766e09eaee559edcf46504d59bb3bb09b756c3dc8b9732c6c67f32e082` |
| RRts initial candidate | `d0c4ef7c9e9bc1acd7f932f2d197d816b900c9ad00410f5d07141db4ef9f7da0` |

All four result packets, build manifests, launches, process receipts and audit
hashes join their exact selected artifacts. Prepared Wasm bytes were rehashed.
Source-before maps match manifest maps; archived source bytes were independently
decoded/hashed. Recorded runtime harness source strings match their hashes and
launch guards. Process return codes are zero, source_unchanged is true and
changed_inputs is empty. Auditor and archived loader identities match all four
cohorts. Seven workflow-definition hashes match control/candidate within each
engine. Full benchmark configuration and harness hashes match across all four.

All identify frozen PocketIC
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
Its actual executable was independently rehashed in the preceding lifecycle
review. This does not attribute current dirty IC-source costs to that binary.

## Scope of independent raw verification

Recomputed every per-shard-summary → canister → fleet ledger for primary and
completed phases, including the exact primary-prefix relationship and tail.
All **7,488 indexed shards** reconcile with the audit/result ledgers. Existing
full auditor proof covers **177,580 rows**, all output bytes and no omitted
executables. This review read that audited proof and independently sampled the
first, middle and last completed shard for every one of 16 canisters in each
cohort: **192 raw shards / 3,751 rows**. It did not rehash every raw shard.

For every sampled shard, checked gzip/raw SHA-256, raw size, server generation
and binary hash, no truncation/dropped entries, row sequence order, exact
installed module hash, available instruction/memory detail, sorted bounded
heap-page ranges, dirty-range inclusion and the recorded page-component rule.
Every sampled row's page component is no larger than its instruction total.
Sampled replicated/discarded sums match each shard's recorded ledger. All
sampled file identities and counts are retained in the JSON review.

| Cohort | Indexed shards | Full-auditor rows | Independently sampled rows |
| --- | ---: | ---: | ---: |
| RRT control | 1,648 | 44,272 | 1,145 |
| RRT initial candidate | 1,648 | 44,272 | 1,145 |
| RRts control | 1,904 | 43,463 | 735 |
| RRts initial candidate | 2,288 | 45,573 | 726 |

Measured totals include finished replicated primary entries plus the ordinary
maintenance tail. Query/inspect/composite observations are preserved in a
separate discarded bucket. They are excluded from the comparison's instruction
totals. Aborted DTS attempts and scheduler-only accounting are outside this
finished-entry metric. Setup and later management inspection are also outside
the stated capture scope. The recorded 80,000-per-access/dirty 64-KiB-region rule
was checked against sampled rows; it is not a general future IC pricing claim.

## Work and latency populations

Each cohort submits and accepts 18,000 ingress requests, completes 18,000 root
and 1,200 child workflows, executes 594,000 workflow steps and 202,800 task
attempts, processes 180,000 endpoint messages, commits 27,600 dispatches and
handles 360,000 wire items. There are no traps, rejected ingress or reoffered
frames; 1,024 selected canonical blocks are verified. Per-canister counters sum
to these values, saved retry bytes match, and final transport/scheduler/event
queues are drained. Certification reaches the expected 1,724 prefix per cell.
No reduced work or relaxed workload/budget is responsible for the difference.

Root latency retains all 18,000 observations and measures request receipt to
completion, excluding the IC ingress queue. Workflow latency retains all
19,200 executions from admission to completion. Queue-delay populations match.
Durations/latencies are simulated IC time, not mainnet throughput or network
latency. Host wall-clock time is separate.

## Reconciled results

| Metric | RRT control | RRT candidate | Change |
| --- | ---: | ---: | ---: |
| Complete instructions | 91,443,115,478 | 91,477,362,068 | +0.03745% |
| Included heap-page component | 47,635,120,000 | 47,668,240,000 | +33,120,000 |
| Remaining instructions | 43,807,995,478 | 43,809,122,068 | +1,126,590 |
| Complete simulated duration | 29.4 s | 29.4 s | unchanged |
| Root p95 | 12.6 s | 12.6 s | unchanged |
| Physical calls | 2,434 | 2,434 | unchanged |

RRT grows accessed/dirty heap-region counts by 201/213. Their recorded component
accounts for 96.71% of the 34,246,590-instruction increase. Grown Wasm capacity
stays 269,484,032 bytes and stable capacity remains zero. This is a small measured
regression, not a demonstrated catastrophic Nyxus defect.

| Metric | RRts control | RRts candidate | Change |
| --- | ---: | ---: | ---: |
| Complete instructions | 369,549,382,483 | 500,999,899,017 | +35.57049% |
| Included heap-page component | 51,906,080,000 | 61,576,960,000 | +18.63150% |
| Remaining instructions | 317,643,302,483 | 439,422,939,017 | +38.33849% |
| Complete simulated duration | 39.0 s | 53.4 s | +36.92308% |
| Root p95 | 28.2 s | 45.6 s | +61.70213% |
| Workflow p95 | 27.0 s | 44.4 s | +64.44444% |
| Physical calls | 2,009 | 2,684 | +33.59881% |
| Grown stable bytes | 273,940,480 | 252,248,064 | −7.91866% |

RRts adds 131,450,516,534 instructions: 9,670,880,000 in the recorded heap-page
component and 121,779,636,534 remaining. It adds 74,082 accessed and 46,804 dirty
heap-region counts. Grown stable capacity falls by 21,692,416 bytes (20.6875 MiB);
grown Wasm capacity is unchanged. These are physical high-water capacities, not
live payload or RSS, and the capacity benefit does not offset the instruction
and latency regression under the stated selection priority.

The named `reactor_turn` ledger increases from 468 entries / 222,410,263,220
instructions to 704 / 347,714,568,876. Its +125,304,305,656 instructions are 95.32%
of the net RRts increase. Other categories partly offset each other. This
localizes the regression to work under controller turns; it does not by itself
prove that any one allocator helper caused it. Callback table indices renumber
between artifacts and must not be treated as a stable function identity.

## Decision and subsequent work

The initial candidate remains rejected for performance. Its positive lifecycle
results remain valid for the exact artifact hashes; they do not qualify a later
directory layout or metadata-cache implementation. New source needs its own
targeted correctness/lifecycle checks and matched complete-workload evidence.

Per-allocation/free 64-byte descriptor writes versus the former batched anchor
are a source-supported optimization hypothesis, not a causal performance proof.
The extra RRts profile uses a lower 20-million turn budget and four attempts;
it is algorithmic diagnostic evidence only and is excluded from this comparison.
No numeric result from that profile is substituted for this full Heavy16 cohort.
The source freeze may advance now: every initial-cohort live-checkout check
needed by this review is complete, and original archives/guards remain pinned.
