# SDK composition cleanup qualification — 27 October 2026

The cleanup keeps complete Heavy16 work, recorded latency summaries and grown
memory capacity unchanged. Nyxus RRT saves 41.6M page-access instructions
(0.045% of its complete total); Hylix RRts has identical instructions. This is
a boundary and authoring cleanup, not a significant throughput optimization.
The [experiment](../../experiments/2026-10-27-sdk-composition/README.md) owns
the implementation decisions and qualification failures.

| Metric | Nyxus control → candidate | Hylix control → candidate |
| --- | ---: | ---: |
| Complete replicated instructions | 91,484,715,478 → 91,443,115,478 | 369,549,382,483 → same |
| Included Wasm page instructions | 47,676,720,000 → 47,635,120,000 | 51,906,080,000 → same |
| Complete simulated duration | 29.4 s → same | 39.0 s → same |
| Root p95 latency | 12.6 s → same | 28.2 s → same |
| Workflow p95 latency | 11.4 s → same | 27.0 s → same |
| Grown fleet Wasm capacity | 269,484,032 B → same | 269,484,032 B → same |
| Grown fleet stable capacity | 0 B → same | 273,940,480 B → same |
| Prepared artifact size change | +61,150 B | +34,041 B |
| Management-reported module memory change, per canister | +12,592 B | +735 B |

All work, final state and recorded round-series objects match: 18,000 roots,
1,200 children, 594,000 steps, 202,800 attempts, 180,000 endpoint messages,
27,600 dispatches and 360,000 Wire items. There are no rejected ingress,
failed workflows, reoffered frames or traps; queues and physical slots drain.
The auditor verifies 1,024 sampled canonical blocks. Physical calls remain
2,434 / 2,009 for Nyxus / Hylix.

Nyxus has 520 fewer accessed 64 KiB heap regions and the same dirty-region
count across complete executions. Its remaining instruction total is identical.
The result establishes a page-fee difference for these artifacts, not a general
layout improvement. Hylix cycles change by +123 while its instruction/page
ledgers are identical; that small cycle difference has no established cause.
Nyxus cycles decrease by 83,200,000, matching its recorded page-fee reduction.

Latency equality covers scope, counts and p50/p95/maximum summary objects,
not separately retained individual latency distributions. Root latency starts
at durable request receipt, excluding the IC ingress queue; workflow latency
starts at admission. Grown memory is capacity, not live payload or resident RAM.
The module overhead above is separate from Wasm/stable capacity.

## Exact inputs and scope

Candidate SDK: `931f8c8087fa15cfeab56eb2f3979f7010e3f06d`.
Candidate harness: `4c91209e5d87503079b728e98dfcabe0a194378e`.
Controls are the unchanged binaries from the
[prior SDK cleanup](bench-2026-10-27-sdk-cleanup.md), SDK `65ea04622ab5eff96363deb167dad74b20bcdf95`.
Their original hashes and paths remain attached to that evidence; they were
not rebuilt or relabelled.

Both candidates use the same physical build paths, pinned compiler/flags,
canonical wasm64 preparation and measured PocketIC SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`
as the controls. Generated public Wire JSON and TypeScript are byte-identical.
All canonical artifact/source outputs are verified. Both guarded processes
exit successfully with unchanged captured inputs.

Topology and workload remain sixteen same-subnet canisters, thirty 600 ms
arrival rounds at 1,000 roots/s, 500M turn budget, concurrency 4,096, forty
callbacks and 1,024-item / 1,900,000-byte batches. Complete finished replicated
entries include the normal maintenance tail and page fees; discarded queries
remain separate. Aborted DTS attempts and scheduler-only accounting are absent
from this metric. Host wall time is not used as IC latency.

The new immutable interpretation metadata adds static bytes within the existing
64 KiB static region count. Bootstrap/control/catalog addresses, initial/grown
memory and startup ordering are unchanged. Physical binding keeps its existing
digest; the separate interpretation digest is evaluated only for admission.
Source-policy identities deliberately change. These runs do not establish KEEP
from an older SDK image or compatibility with abandoned prototype formats.

## Correctness and evidence

- Final SDK suite: 978 passing tests, ten existing ignored tests. Fixture native
  suite: 15 passing tests. Full RRT / RRts suites: 275 / 264 passing tests.
- Final focused checks cover native/unused-codec isolation, erased Hylix payload
  policies, recursive metadata, private descriptor linking and root lifecycle.
- Actual compiled source-policy mutation tests cover declared helpers,
  comparators and destructors, including equal-size/old-mtime edits. Unlisted
  modules, comments and test-only changes preserve their selected identities;
  missing declared sources fail compilation.
- Actual root-authoring checks verify constructor caps, populated exact-image
  KEEP, policy/source rejection before restore, post-save failure rollback,
  explicit owner conversion, downgrade rejection and writable target KEEP.
- Actual RRT and RRts checks verify populated heavy graph/block state, drained
  KEEP, fresh work afterward, pending-work rejection without state loss and
  completion of the original wait before a successful KEEP.
- Harness graph follow-up `5a32b65c` passes native Nyxus / Minima suites (3 / 5),
  seventeen host tests and three option tests against fresh Wire metadata.
  Actual Nyxus covers three shapes at 1,000 vertices / 10,000 seeded edges,
  twelve operation cases and fifteen lifecycle checks. Actual Minima covers all
  four layouts at 128 vertices with sparse edges and every adjacency checked,
  fifty-five operation cases and thirty-three lifecycle checks, including
  pending BFS KEEP. These bounded one-sample cases qualify functionality, not
  performance against the larger historical graph populations.

The [independent numeric review](../../experiments/2026-10-27-sdk-composition/reviews/final-numeric.md)
owns raw ledger/artifact reconciliation. The
[IC source review](../../experiments/2026-10-27-sdk-composition/reviews/ic-source.md)
distinguishes current replica-source reasoning from the frozen measured binary.
The [boundary review](../../experiments/2026-10-27-sdk-composition/reviews/final-boundaries.md)
also identified stale graph benchmark policy oracles; their subsequent removal
and graph-specific qualification use the separate follow-up above, with the SDK
unchanged. They do not relabel the frozen Heavy16 images.

[Compact receipts](evidence/2026-10-27-sdk-composition/capture-index.json)
preserve exact source archives, manifests, results, lifecycle checks and diagnostic
logs. [Control references](evidence/2026-10-27-sdk-composition/control-references.json)
hash the unchanged previous evidence. Full raw trace shards and executable
binaries remain local under `/dev/shm/newstack-sdk-composition-20261027/`;
the compact copies are not a standalone replay bundle. One matched run per arm
supports the observations above, not a statistical or mainnet throughput claim.
