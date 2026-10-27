# Final independent Takt authoring review — 27 October 2026

**PASS for the reviewed source changes and matched Heavy16 instruction,
latency, work and capacity comparison.** Both engines have exactly zero change
in those recorded metrics. Hylix's recorded complete cycle charge increases by
11 cycles; it is disclosed separately and its cause is unidentified.

Before source is `0363af02fc721e1b8fa19994e9f7add22d0a50cc`; both after
artifacts identify `b746e1f44c2368ae806c5112f688e68d74e617e9`. The independent
review read the frozen campaign under `/dev/shm/newstack-takt-ux-20261027` and
the report/evidence draft in its apps worktree. No Cargo, Rust compilation,
Wasm build, PocketIC call, server change or app edit was performed by this lane.
The [baseline review](baseline-review.md) remains unchanged.

## Exact matched comparison

Each before/after value below is independently checked against the saved result
and audit. Raw trace totals are independently reconciled as described below.

| Metric | Nyxus RRT before → after | Hylix RRts before → after |
| --- | ---: | ---: |
| Complete replicated instructions | 91,484,715,478 → 91,484,715,478 | 369,549,382,483 → 369,549,382,483 |
| Included Wasm-page instructions | 47,676,720,000 → 47,676,720,000 | 51,906,080,000 → 51,906,080,000 |
| Complete simulated duration | 29,400 → 29,400 ms | 39,000 → 39,000 ms |
| Workflow median / p95 / maximum | 4,800 / 11,400 / 18,600 ms, unchanged | 19,800 / 27,000 / 31,200 ms, unchanged |
| Root median / p95 / maximum | 4,800 / 12,600 / 19,200 ms, unchanged | 21,000 / 28,200 / 33,000 ms, unchanged |
| Physical peer calls | 2,434 → 2,434 | 2,009 → 2,009 |
| Grown fleet Wasm capacity | 269,484,032 → 269,484,032 bytes | 269,484,032 → 269,484,032 bytes |
| Grown fleet stable capacity | 0 → 0 bytes | 273,940,480 → 273,940,480 bytes |
| Recorded complete cycles | 364,676,342,956 → 364,676,342,956 | 915,498,713,832 → 915,498,713,843 |

The Hylix cycle difference is entirely in the primary charge:
915,478,000,922 → 915,478,000,933. Its ordinary tail remains 20,712,910 cycles.
No causal claim about binary size or another fee follows from this observation.

Primary and complete replicated/discarded instruction totals, all per-function
totals, page counts, three-row ordinary tails, arrival/drain rounds, complete
duration, complete recorded latency summaries and work populations match exactly
within each engine. Query/discarded instructions also match, while remaining
separate from the complete replicated metric. RRT's primary/tail rounds remain
48/1; Hylix's remain 64/1.

All four arms complete 18,000 roots and 1,200 children, 594,000 steps, 202,800
attempts, 180,000 endpoint messages, 27,600 dispatches and 360,000 Wire items.
There is no failed work, rejected ingress, trap or reoffered frame. Final saved
queues, callbacks/physical slots and scheduler permits are empty, retry bytes
match, and every final certification cursor is 1,724. The harness reports 1,024
sampled canonical blocks. Latency summaries cover all 19,200 workflows and
18,000 roots; this review does not reconstruct workflow percentiles from the
physical trace alone.

## Raw evidence and controls

| Capture | Raw shards | Finished rows | Archived source files |
| --- | ---: | ---: | ---: |
| before-rrt | 1,648 | 44,272 | 906 |
| after-rrt | 1,648 | 44,272 | 954 |
| before-rrts | 1,904 | 43,463 | 812 |
| after-rrts | 1,904 | 43,463 | 860 |

All **7,104 shards and 175,470 finished rows** reconcile. Python checked gzip
and exact raw hashes/lengths, unique increasing sequence identities, primary
prefixes, exact installed Wasm hashes, completed attempts, available details,
and the absence of dropped/truncated/incomplete data. Shard, canister, phase and
function sums match every frozen receipt. Accessed/dirty ranges are valid,
dirty ranges are subsets of accessed ranges, and every row's captured page
ledger equals `80,000 × (accessed pages + dirty pages)` and is already included
in its instruction total. Attempt instruction totals equal their execution
rows. Subtracting primary from complete reproduces the ordinary tails.

All output artifact bytes, manifest/result hashes, source-archive contents and
launch source guards match. All process receipts return zero with unchanged
sources and no changed inputs. Each before/after pair has identical runtime
control arguments, runner, dependencies and all 23 recorded harness source
files. Its 366 archived SDK source files are also byte-identical. All captures
use the same PocketIC binary:
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.

The setting is unchanged: sixteen same-subnet canisters, thirty 600 ms arrival
rounds, 1,000 roots/s, 500M turn budget, concurrency 4,096, forty callbacks,
and 1,024-item / 1,900,000-byte batches. Auditor source changes only its exact
family-specific graph pins and renames the count to `pinned_workflow_graphs`.
Its source, work, quiescence and trace checks are retained. HRRT's original graph
pins remain a separate heap-control policy.

## Source and artifact boundaries

The [strict verifier](verify_authoring.py) passes against the frozen integration
checkout: 30 pinned baseline files, fourteen complete ordered graph rewrites,
fourteen memory transformations and forty-four operation-port additions, with
61 files guarded. All nineteen forbidden mutations are rejected. Baseline hashes
remain fixed. The helper accepts only the reviewed standalone/merged appended
derive and narrow rustfmt forms; no arbitrary import/attribute sorting or graph
field omission is used. All JSON raw hashes intentionally change. Business
equivalence is established separately from the auditor's fresh raw pins.

The carrier expansion adds traits/associated types and implementations only.
The final `self::` qualification is a compile-time name-resolution correction.
It adds no value, function, persisted field, allocation or registry. Full memory
token comparisons retain fields, payloads, representations, discriminants,
codecs and size-function bodies. The include macro preserves the original
generated module/include operation. Fourteen deleted data facades contain only
V1 reexports; the current selectors resolve to that same V1. Thirty complete
Operations/Rules/Flows files retain their bodies after exact import expansion
and narrow formatting comparison. Chat's declared Operations path resolves to
its existing scoped view and retains its operation bodies.

Public Wire metadata is byte-identical in all four artifacts, SHA-256
`b9febfa857ebfd62d1236c66b8dea4db0c45b96a317ae4b2534ce1ab688e3d88`.
Memory-tool metadata is byte-identical per engine, including static data/heap
boundaries, startup span, segment count and bootstrap/admission configuration.
This metadata does not enumerate every application field layout; the unchanged
payload declarations are checked separately by the pinned source comparison.

Installed Wasm sizes change by −36 bytes for RRT (3,333,805 → 3,333,769), and
+23 bytes for Hylix (3,594,891 → 3,594,914). Size alone is not an execution-cost
argument. The actual matched traces establish the measured zero instruction,
page, latency, capacity, call and work deltas.

Definition, payload-source and root catalog fingerprints deliberately change
with authoring source. Equal payload meaning/layout does not make those old
and new identities equal. No old-format adapter or compatibility admission path
is introduced, and no arbitrary pending-work KEEP/migration qualification is
claimed.

## Report and compact evidence review

The updated `bench-2026-10-27-takt-ux.md` report matches the reviewed metrics and
correctly discloses the Hylix +11-cycle exception, memory-metadata scope,
source/graph identity changes, and measurement limits. Its compact capture
index contains 64 exact copies; all declared lengths and SHA-256 values match.
Index SHA-256:
`c864b270031e29e5d6064d34cab478b9e50c8fc6884016e7d8c5a4db426a9264`.

Independent log sums confirm 275 RRT and 264 RRts passing native tests, zero
failed/ignored tests, and 38 compiler fixtures. Real author-check logs show
the successful app, a failing misspelled Operations import mapped to
`local.takt.json:17:19: /Types/Operations`, and success after restoration.
Scaffolding's repeated invocation preserves its existing file bytes and leaves
an explicit handwritten-memory compile-time TODO. Historical failures remain
in the evidence directory. These are preserved root-run results; this reviewer
did not execute Cargo or the authoring CLI.

Complete raw traces and executable artifacts remain in the original campaign;
the compact copies are not a standalone build/raw replay bundle. This is one
matched run per arm. Finished replicated instructions include ordinary
maintenance and page fees, while query work, scheduler-only costs and aborted
DTS attempts stay separate. Grown capacity is not live payload/RAM, and host
wall time supplies no mainnet-throughput claim.

## After-capture identities

| Capture | Installed Wasm SHA-256 |
| --- | --- |
| after-rrt | `92fdef22050c7ef9ddb9c51986e86e08dc03f0820875d4d9540e142dd4a90e12` |
| after-rrts | `5757570425fd150799d4c2cb0ed7dda52b5835e36cf1bb99a6d15394169e0ed2` |

After audit SHA-256 values:

- RRT: `8be3d1ac360c9c33259ef81662e85267f5e3d072c6a9d37b8f4798742ff958de`.
- RRts: `f74500970843ffcb69a8f213a74280a4113e76a990dc8f53a5b855d117065fdb`.

After result SHA-256 values:

- RRT: `19abb82a5950bf97eb066f790e9e3fca8f285012d1348e04c94a4e5914f78c45`.
- RRts: `52e15d0024dc1772acdd1d5d5ebe9644511b1e1cd58d975e76e9499b3049e86a`.
