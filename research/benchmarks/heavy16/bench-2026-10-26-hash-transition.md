# RRT hash transition — 26 October 2026

The BLAKE3 application hashes and optimized compatible certification SHA-256
reduce complete Nyxus RRT Heavy16 instructions by **0.4276%** against a freshly
built control. Work, simulated latency, physical calls and grown memory are
unchanged. The [hash contract](../../../docs/rrt.md#hash-contracts) describes the
fresh installation format; no compatibility reader or migration was added.

All three ports completed their matched workload qualification:

| Implementation | Before instructions | After instructions | Change | Complete simulated time |
|---|---:|---:|---:|---:|
| Nyxus RRT | 91,486,388,703 | 91,095,186,419 | −0.4276% | 29.4 → 29.4 s |
| Hylix RRts | 370,896,649,021 | 372,445,287,439 | +0.4175% | 40.2 → 38.4 s |
| Heap-only HRRT | 155,603,779,633 | 155,651,224,510 | +0.0305% | 31.8 → 31.8 s |

These are within-implementation comparisons. HRRT uses immediate admission
and lacks the durable queue/Store fields, so this is not a storage-engine-only
cross-comparison. Hylix trades a small instruction increase for lower simulated
completion time: workflow p95 falls from 28.8 to 27.0 s, and root p95 from 30.0
to 28.8 s. Heap workflow p95 stays 13.8 s; its root/queue latency metrics are
unsupported. All arms complete the exact work listed below without failures.

[Hylix before](evidence/2026-10-26-hash-transition/rrts/before-audit.json),
[after](evidence/2026-10-26-hash-transition/rrts/after-audit.json) and
[comparison](evidence/2026-10-26-hash-transition/rrts/matched-comparison.json), plus
[heap before](evidence/2026-10-26-hash-transition/hrrt/before-audit.json),
[after](evidence/2026-10-26-hash-transition/hrrt/after-audit.json) and
[comparison](evidence/2026-10-26-hash-transition/hrrt/matched-comparison.json),
retain their separate source and artifact identities.

The heap pair applies identical prerequisites: bounded reply support and a
linker-reserved SDK executor control gap. Its previous raw layout overlapped
statics and trapped during init; that failed artifact is excluded. Corrected
layout guards and real four-canister callback smokes pass before the full runs.
Heap audits require absent queue/Store fields explicitly. A corrected host
verifier rechecks both immutable captures and records its identity separately
from the original capture auditor; no canister run or receipt was rewritten.

| Complete workload metric | Previous recorded main | Fresh control | Selected hash implementation |
|---|---:|---:|---:|
| Replicated instructions | 91,447,650,290 | 91,486,388,703 | **91,095,186,419** |
| Included heap-page instructions | 47,281,280,000 | 47,310,560,000 | 47,294,240,000 |
| Simulated completion including maintenance | 29.4 s | 29.4 s | 29.4 s |
| Workflow latency p50 / p95 | 4.8 / 11.4 s | 4.8 / 11.4 s | 4.8 / 11.4 s |
| Root receipt-to-completion p95 | 12.6 s | 12.6 s | 12.6 s |
| Physical calls | 2,434 | 2,434 | 2,434 |
| Fleet Wasm grown capacity | 257 MiB | 257 MiB | 257 MiB |
| Fleet stable grown capacity | 0 | 0 | 0 |

The selected build saves 391,202,284 instructions against its matched control.
Of that difference, 16,320,000 is included heap-page fees; the remainder is
other instruction charges. Against the separately recorded historical image,
the total reduction is 0.3854%. That historical comparison includes intervening
source/build changes; use the fresh pair to assess this transition.

Each arm completes the same 18,000 root and 1,200 child workflows, 594,000
steps, 202,800 task attempts, 180,000 endpoint messages, 27,600 dispatches and
360,000 Wire items. The audits verify all seven workload JSON graphs, 1,024
sampled canonical blocks, final certificates and empty delivery queues.
There are no traps, rejected ingress or reoffered frames. Primary processing
takes 28.8 simulated seconds, followed by one 600 ms publication/maintenance
round. Primary endpoint throughput remains 6,250 messages/s; these simulated
figures do not predict mainnet throughput.

## Source and measurement

The fresh control is source `4e732ecd`, Wasm `acbcfbcc6f75b04b…`; the selected
build is source `0fd5a99d`, Wasm `b416174e10a9df98…`. Both use SDK
`33f54b62b46a6693ff6e193a752e052eaa124884`, identical public Wire metadata,
the pinned compiler, wasm64, no features, and PocketIC
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
The earlier [Showtime record](bench-2026-10-24-showtime.md) pins its own sources.

Each arm uses sixteen same-subnet canisters, thirty 600 ms arrival rounds,
1,000 roots/s, a 500M turn budget, concurrency 4,096, forty callbacks and
1,024-item / 1,900,000-byte batches. Complete traces cover finished entries
through ordinary maintenance. Replicated totals include their page fees;
query/discarded executions, aborted DTS attempts and scheduler-only work are
separate. These are one complete run per arm, not extrapolated operation costs.
Parallel host jobs make wall times diagnostic; simulated IC time is manually
advanced. Capacity is neither live payload nor resident RAM.

[Before audit](evidence/2026-10-26-hash-transition/rrt/before-audit.json),
[selected audit](evidence/2026-10-26-hash-transition/rrt/after-audit.json),
[paired comparison](evidence/2026-10-26-hash-transition/rrt/matched-comparison.json),
[summary](evidence/2026-10-26-hash-transition/rrt/summary.json) and
[exact copy index](evidence/2026-10-26-hash-transition/rrt/index.json) preserve the
selected compact receipts. Original raw traces and full artifacts remain local;
these copies are not a standalone replay package. The
[qualification record](../../experiments/2026-10-26-takt-reactor-blake3/qualification/README.md)
separates source, native and actual runtime evidence.
