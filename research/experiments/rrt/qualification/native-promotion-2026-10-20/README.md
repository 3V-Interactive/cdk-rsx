# Native runtime promotion

The selected runtime now lives in ordinary SDK/RRT packages. Its duplicate live
research workspace, old encoded engine, obsolete examples and launchers are
removed. Historical sources and result archives remain evidence, not alternate
application APIs.

| Evidence | Scope |
| --- | --- |
| [SDK and lifecycle](sdk-and-lifecycle/README.md) | 8 canonical artifacts; SDK3, nested13, callback11 and timer5 actual IC scenarios |
| [Heavy16 and composed root](heavy16/README.md) | exact workload, raw traces, app5 lifecycle and artifact/source receipts |
| [Chat and basic Rechain](examples/README.md) | 2 additional canonical canisters and public-business/drained KEEP smokes; no throughput claim |
| [Independent review](independent-review.md) | source/output identity and independent raw-trace recomputation |
| [Full RRT native receipt](native/rrt-workspace.json) | 176 pass; standalone 14 overlap 8 production cases; intended compiler rejections and generator freshness |
| [Full SDK native receipt](native/sdk-workspace.json) | 255 tests/doctests pass, zero failures, nine ignored documentation examples |

The promoted artifact uses **107.757B complete instructions / 49 rounds** versus
latest qualified Motoko **118.381B / 49 rounds**: **8.97% fewer instructions with
equal completion time**. p50/p95 admission latency is 4.8/11.4 seconds for both;
maximum is 18.6 seconds for Rust and 19.2 for Motoko. All 19,200 workflows, 594,000 visits,
360,000 frames, 27,600 blocks and certified maintenance finish. These are simulated
IC-time and artifact-specific results, not mainnet throughput or a universal
collection comparison.

The current [whitepaper](../../../../ver1/design/kernel.md),
[conventions](../../../../convention.md) and [status](../../../../ver1/docs/status.md)
explain the runtime and remaining stable-collection, pending-work upgrade and
catalog-generation limits. Native counts from overlapping cohorts are not summed.
Archived replay explicitly distinguishes copied metadata from omitted executables.
