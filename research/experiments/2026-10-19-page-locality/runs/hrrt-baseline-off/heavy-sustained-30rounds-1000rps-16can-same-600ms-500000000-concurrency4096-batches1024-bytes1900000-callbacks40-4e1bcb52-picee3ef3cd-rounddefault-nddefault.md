# 16-canister Reactor workload

Replica execution simulation, not a mainnet TPS prediction. No consensus/network simulation. 16 cells, seven definitions each, running the heavy mix; 1/15 root workflows await block notifications.

Implementation: hrrt-ordinary-heap. Raw Wasm SHA-256: `4e1bcb523e2d522717f003ad14c9195d5173bf3ece495de60c4db8d81d831883`. Exact build identity is retained in the JSON manifest.

PocketIC: pocket-ic-server 16.1.0; DTS enabled; benchmarking instruction limits disabled; one application subnet.
One tick = one execution round; rates below assume 600 ms per round. Includes both request and result batches.

Reactor instruction budget: 500000000; batch byte limit: 1900000; callback units: 40 (four reserved for control); workflow concurrency: 4096.

| Ingress/s offered | Batch items | Processed endpoint messages | Endpoint messages/s (whole run) | Blocks/s (whole run) | Endpoint messages/s (after warm-up, during arrivals) | Blocks/s (after warm-up, during arrivals) |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1000 | 1024 | 180000 | 5769.23 | 884.62 | 10108.26 | 1225.21 |

Completed Reactor router request/notification deliveries, counted by receivers. Excludes response/event frames, expired requests, deferred attempts, wire duplicates and physical batch envelopes.

A step is one completed graph-state visit, including control and terminal nodes. Parallel branches and child workflows count separately; retries remain attempts of the same visit. Engine counters exclude Reactor delivery, cleanup and scheduler bookkeeping.

| Ingress/s offered | Ingress total | Batch items | Completed steps | Steps/s (whole run) | Steps/s (during arrivals) | Ingress queued at feed end | Workflows pending at feed end | Drain after arrivals (s) | Rejected ingress |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1000 | 18000 | 1024 | 594000 | 19038.46 | 25546.89 | 0 | 6160 | 13.2 | 0 |

Arrival-period rates include warm-up. Whole-run rates include the final drain. Per-round completion rates and backlog are retained in JSON; latency percentiles run from workflow admission to completion, excluding ingress queue time. They cover retained executions only, with sample/total counts reported when result retention has pruned older executions.

Complete asynchronous workload instructions are unavailable for the Rust artifact. Update-export timers do not include all timer/callback executions; no cycle-to-instruction estimate is substituted.

| Roots | Batch items | Dispatches | Rounds | Cross-canister calls | Messages (requests + acks) | Calls saved vs one-item protocol | Workflow/s (simulated) |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 18000 | 1024 | 27600 | 52 | 2379 | 4758 | 357621 | 615.38 |

Logical requests count selector requests, dispatch requests and child starts. Physical messages count cross-canister batch calls and their acknowledgements, including reverse result batches. Lower physical msg/s can accompany higher useful throughput because batching removes messages.

| Roots | Batch items | Logical requests/s | Physical IC msg/s | Dispatches/s | Cycles charged |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 18000 | 1024 | 5769.23 | 152.50 | 884.62 | 484114070808 |

The tables above preserve the primary workload boundary. The separate tail below uses ordinary 600 ms ticks until all committed blocks are certified and scheduled app/transport/region maintenance is quiet. It makes no forced collector or publication calls. Subthreshold region debt is retained in JSON.

| Batch items | Tail completed | Extra rounds | Extra cycles | Extra complete-entry instructions | Primary + tail rounds | Primary + tail cycles | Primary + tail complete-entry instructions |
| ---: | :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1024 | true | 0 | 0 | unavailable | 52 | 484114070808 | unavailable |

| Roots | Batch items | Total allocated Wasm before (MiB) | Total allocated Wasm after tail (MiB) | Total stable after tail (MiB) |
| ---: | ---: | ---: | ---: | ---: |
| 18000 | 1024 | 22.00 | 228.75 | 0.00 |

The final management memory snapshot is sampled after the measured maintenance tail. Management inspection can execute further replica rounds, outside both timed intervals. These are logical allocation totals across canisters, including any runtime address reservation, not live payload or resident RAM.

The weighted root mix is recorded in the manifest; child executions are included in Workflow/s. Setup/queries, management calls, self async launchers and timers are excluded from cross-canister calls. Source, binary hashes, counters and per-round samples are in the JSON beside this report.

This uses fixed-rate arrivals followed by a drain; growing backlog means the offered rate is not sustainable. PocketIC does not model consensus, network latency, competing canisters or production hardware. Mainnet load validation is still required.
