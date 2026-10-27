# RRT parity qualification — 27 October 2026

The selected Nyxus RRT adds recovery and history capabilities with **0.3832%
fewer complete Heavy16 instructions**, unchanged simulated latency and unchanged
grown Wasm/stable capacity. Hylix RRts uses **0.7776% fewer instructions** and
improves root p95, with a one-round completion tradeoff. This report qualifies
these frozen artifacts; the [current guide](../../../docs/rrt.md) describes APIs.

| Family / variant | Complete replicated instructions | Against own control | Complete simulated time | Workflow p95 | Root p95 |
|---|---:|---:|---:|---:|---:|
| RRT: control | 91,836,626,419 | — | 29.4 s | 11.4 s | 12.6 s |
| RRT: selected inline | 91,484,715,478 | -0.3832% | 29.4 s | 11.4 s | 12.6 s |
| RRT: pointer experiment | 91,572,569,588 | -0.2875% | 29.4 s | 11.4 s | 12.6 s |
| RRts: control | 372,445,287,439 | — | 38.4 s | 27.0 s | 28.8 s |
| RRts: inline experiment | 370,937,483,345 | -0.4048% | 40.2 s | 28.8 s | 30.0 s |
| RRts: selected boxed bounds | 369,549,382,483 | -0.7775% | 39.0 s | 27.0 s | 28.2 s |

The RRT pointer experiment costs 0.0960% more than selected inline state and is
not selected. RRts boxes its optional sizing state: its initial inline candidate
finishes in 40.2 s, versus 39.0 s for the selected variant. These are separate
complete runs, not operation-cost extrapolations or repeated-sample averages.

| Selected metric | RRT control → selected | RRts control → selected |
|---|---:|---:|
| Included Wasm heap page instructions | 48,035,680,000 → 47,676,720,000 | 53,295,120,000 → 51,906,080,000 |
| Workflow median / maximum | 4.8 / 18.6 → 4.8 / 18.6 s | 19.2 / 30.6 → 19.8 / 31.2 s |
| Root median / maximum | 4.8 / 19.2 → 4.8 / 19.2 s | 20.4 / 32.4 → 21.0 / 33.0 s |
| Physical peer calls | 2,434 → 2,434 | 2,103 → 2,009 |
| Fleet grown Wasm bytes | 269,484,032 → 269,484,032 | 269,484,032 → 269,484,032 |
| Fleet grown stable bytes | 0 → 0 | 272,236,544 → 273,940,480 |

RRts completion increases 0.6 s (+1.56%); workflow p95 stays 27.0 s, root p95
falls 0.6 s, and medians/maxima increase 0.6 s. Its stable capacity grows
1,703,936 bytes (1.625 MiB). This is an explicit tradeoff, not a claim that every
latency/memory metric improved. Capacity is neither live payload nor resident RAM.

## Matching and evidence

Every arm uses sixteen same-subnet canisters, thirty 600 ms arrival rounds,
1,000 roots/s, a 500M turn budget, concurrency 4,096, forty callbacks and
1,024-item / 1,900,000-byte batches. All seven workload JSON graphs are byte
identical. Each completes 18,000 root and 1,200 child workflows, 594,000 steps,
202,800 attempts, 180,000 endpoint messages, 27,600 dispatches and 360,000 Wire
items. Audits check 1,024 sampled canonical blocks, final certification and empty
queues. All six arms pass without traps, rejected ingress or reoffered frames.

Complete finished replicated executions include the ordinary maintenance tail
and their page fees. Query/discarded work, aborted DTS attempts and scheduler-only
accounting are separate. The trace's page column is Wasm heap tracking; do not
reinterpret it as a stable-page ledger or add it again to the full total.
Simulated IC time is manually advanced; concurrent host jobs make wall time
diagnostic. No mainnet-throughput claim follows.

All arms use SDK `33f54b62b46a6693ff6e193a752e052eaa124884`, the pinned compiler,
wasm64, identical harness/auditor inputs and PocketIC 16.1.0 SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
Fresh controls are used; older published measurements are different artifacts.
Source/artifact identities remain distinct, including their recorded source paths.

| Capture | Source commit | Wasm SHA-256 |
|---|---|---|
| baseline-rrt | `15b4a116ad86` | `537d5ecbd20d8b3b291f002e50109447ce5edc4e3d33af7a860a60360b148a0a` |
| candidate-rrt | `1fd67d8dea15` | `6f212c6951956700468a45cf0ec495c940c189d6dc2de74486ba41ae545c4ca7` |
| compact-rrt | `3fd63dfb19d7` | `e208ff312f1c4a8bfcd918c09a003cd6ac6fe0cdf1a3616b81858fc640fc3c45` |
| baseline-rrts | `15b4a116ad86` | `563e876c943dbac00a3c53ef01b601c0671c39e8a80c2195665d0db7b4d4bf73` |
| candidate-rrts | `1fd67d8dea15` | `8c66b58ee4fff2d3da29659510170c92c809b2e15f0a71e99a521afe7afe95cc` |
| compact-rrts | `3fd63dfb19d7` | `4e927d24ecbd7d3cc5295f85fae89e644de287b2c26bb701067865a8e54e36f8` |

The [receipt index](evidence/2026-10-27-parity/index.json) contains exact compact
copies of all audits, build manifests, launch/process receipts, native logs,
IC lifecycle results and independent numeric reviews. Original full artifacts,
source archives and raw trace shards remain under
`/dev/shm/newstack-rrt-parity-20261027`; compact copies are not a standalone replay
package. Independent reviews reconcile all six complete raw traces, including
per-row fees, exact work and artifact/harness/graph hashes.

The final selected runtime combines RRT source from `1fd67d8d` and RRts source
from `3fd63dfb`; [selection](evidence/2026-10-27-parity/selected-source.json)
records the integrated source and separate cold test fixture. Final workspace
gates pass **244 RRT + 234 RRts tests**, none ignored. Actual IC probes pass
future-reader storage/promotion/replay and restore rollback, plus a typed cold
u64→u128 definition upgrade, original wait deadline, result expiry, same-target
KEEP and rejected-downgrade rollback. The latter starts with a V1 catalog that
knows no future graph or converter. See the
[scope and remaining work](../../experiments/2026-10-27-rrt-parity/README.md).
