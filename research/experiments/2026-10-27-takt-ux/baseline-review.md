# Frozen baseline and source review — 27 October 2026

Independent read-only review of `results/before-rrt` and `results/before-rrts`
under `/dev/shm/newstack-takt-ux-20261027`. Both captures identify factory
`0363af02fc721e1b8fa19994e9f7add22d0a50cc` built at the integration path. This
note freezes their baseline checks before candidate comparison. No Cargo, Rust
compilation, Wasm build, PocketIC call, server action or app edit was performed
by this reviewer. Python read and reconciled the saved files only.

## Exact baseline metrics

| Metric | Nyxus RRT | Hylix RRts |
| --- | ---: | ---: |
| Complete finished replicated instructions | 91,484,715,478 | 369,549,382,483 |
| Included Wasm-page instructions | 47,676,720,000 | 51,906,080,000 |
| Primary replicated instructions | 91,482,580,359 | 369,546,686,528 |
| Ordinary replicated tail instructions | 2,135,119 | 2,695,955 |
| Complete simulated duration | 29,400 ms | 39,000 ms |
| Primary / ordinary tail rounds | 48 / 1 | 64 / 1 |
| Workflow median / p95 / maximum | 4,800 / 11,400 / 18,600 ms | 19,800 / 27,000 / 31,200 ms |
| Root median / p95 / maximum | 4,800 / 12,600 / 19,200 ms | 21,000 / 28,200 / 33,000 ms |
| Request-to-start median / p95 / maximum | 600 / 600 / 1,200 ms | 600 / 1,800 / 3,000 ms |
| Physical peer calls | 2,434 | 2,009 |
| Grown fleet Wasm capacity | 269,484,032 bytes | 269,484,032 bytes |
| Grown fleet stable capacity | 0 bytes | 273,940,480 bytes |
| Complete recorded cycles | 364,676,342,956 | 915,498,713,832 |

Page instructions are already included in the complete total. Root latency
starts at durable request receipt and excludes the IC ingress queue; workflow
latency starts at admission. Each distribution contains the whole relevant
population: 19,200 workflows and 18,000 roots. The review checks these latency
summaries against the saved workload result; physical execution traces alone
do not reconstruct individual workflow latencies. Grown capacity is not live
payload or resident RAM. Simulated duration is not mainnet throughput, and host
wall time is not used to claim a performance change.

Both arms use sixteen same-subnet canisters, thirty 600 ms arrival rounds,
1,000 roots/s, a 500M turn budget, concurrency 4,096, forty callbacks, and
1,024-item / 1,900,000-byte batches. Each admits and completes 18,000 roots plus
1,200 children: 594,000 steps, 202,800 attempts, 180,000 endpoint messages,
27,600 dispatches and 360,000 Wire items. Summing the sixteen saved workflow
owners independently yields 19,200 admissions/successes, 594,000 entered and
completed steps, and no failed steps or executions. The results report 1,024
sampled canonical blocks. Both finish without traps, rejected ingress or
reoffered frames, with all final certification cursors at 1,724 and all saved
application/transport/scheduler queues and physical slots empty.

## Raw reconciliation

| Checked raw evidence | RRT | RRts |
| --- | ---: | ---: |
| Gzip trace shards | 1,648 | 1,904 |
| Finished trace rows | 44,272 | 43,463 |
| Complete replicated rows | 25,091 | 24,057 |
| Complete discarded query rows | 19,181 | 19,406 |
| Separate discarded instructions | 8,744,036,313 | 16,941,601,396 |
| Archived build-source files | 906 | 812 |

All 3,552 compressed and uncompressed shard hashes/lengths match their indexes.
Every row uses its exact qualified installed-uncompressed Wasm hash. Sequence
identities are unique and increase within each canister's archived stream;
primary shards are exact prefixes of the completed archive. Every row has a
completed attempt with available instruction/memory detail; trace, runtime-cost
and subtotal truncation/incompleteness flags are false, with no dropped rows or
instructions.

The Python reconciliation independently sums raw decimal counters by shard,
canister, API population, phase and replicated function. Those sums match the
shard receipts, both phase indexes and the frozen audit. For every row it checks
sorted/disjoint ranges inside the recorded Wasm size, dirty ranges contained
in accessed ranges, the captured page ledger
`80,000 × (accessed pages + dirty pages)`, page charge at most full instructions,
and attempt totals equal to the row total. Subtracting primary replicated totals
from completed replicated totals reproduces each three-row ordinary tail.

Query/discarded work stays separate. Scheduler-only costs and aborted DTS
attempts are not added to this finished-execution instruction metric. No stable
page fee is inferred from its Wasm-page column. Canonical-block verification is
the preserved harness result; this review does not claim to reconstruct block
payload proofs from physical traces.

Both process receipts have return code zero, `source_unchanged: true` and no
changed inputs. All artifact output bytes, build-manifest/result hashes and
recorded harness source hashes were checked. The complete archived source
closures match their source-before lists and launch guards, including exact
paths and byte counts. The recorded PocketIC binary hash matches every trace:
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
This uses frozen measured evidence, without assuming current source or SDK
performance.

## Frozen identities

| Capture | Installed Wasm SHA-256 |
| --- | --- |
| before-rrt | `d502ff4f0654959530af9061a6b927103f083ead2019fc2060f7ec61bc2c7d68` |
| before-rrts | `dfde3cad760b342b8ea30e3923323f0b30987533041dd2639efbfaed8d8ceff2` |

The exact `heavy16-audit.json` SHA-256 values are:

- RRT: `aa2978b02594008f4186bf371625f7e3ea90c98b801db111fb66e4fae2fe3342`.
- RRts: `0031616415a00f4c813cd6db5c82f4a8d915cf077daf6b4635a2b7a545f71ba0`.

Their workload-result SHA-256 values are:

- RRT: `985c63d954795c169793ff3fb5d6a9e7ef504ee8c80846446f981153d121c666`.
- RRts: `9b743921988ac173e3c9189349e22324fe6614d66beee278a6d87c2bc581d020`.

The frozen auditor source hash is
`e640e18909ed60c18f40502d0622d445aadb3b635fd97704ea922fa620a1963a`.
Later candidate pin changes do not rewrite these original receipts or turn a
new auditor into the auditor that produced them.

## Final app-source cleanup review

The root-owned apps worktree removes fourteen `data.rs` files, each containing
only a reexport of its selected V1 contract. Fourteen memory selectors add exactly
`pub use v1 as current`. The replacement imports therefore select the same
concrete types. All thirty complete Operations/Rules/Flows files were compared
to `0363af02` after exact path substitution and expansion of the seven checked
`*_mem` aliases, with only rustfmt's derive-list/generic/self-parameter comma
formatting normalized. No business-body difference remains. Forty-four candidate
files were guarded against changes during this comparison. Test-file diffs keep
their assertions and cases, changing type paths, import order and formatting.

The strict authoring verifier passes fourteen ordered JSON transformations,
fourteen memory transformations and forty-four explicit operation nodes.
It preserves all behavior properties and state/branch/policy order, and checks
every field/discriminant/codec/size-function token in the memory sources after
the specifically reviewed derive, obsolete reexport and formatting changes.
Nineteen forbidden mutation checks pass. See
[the source review](ic-review.md) and [verifier](verify_authoring.py).

Removing the facades adds no runtime owner, callback, timer, request identity,
registry, saved field or metadata container. The generated include macro retains
the same compiled include operation. Source fingerprints deliberately change;
source equivalence does not establish byte-identical artifacts or automatically
qualify KEEP from an older artifact. This note qualifies the frozen baselines
and source review only. Candidate performance requires its fresh complete
matched runs and independent after-trace reconciliation.
