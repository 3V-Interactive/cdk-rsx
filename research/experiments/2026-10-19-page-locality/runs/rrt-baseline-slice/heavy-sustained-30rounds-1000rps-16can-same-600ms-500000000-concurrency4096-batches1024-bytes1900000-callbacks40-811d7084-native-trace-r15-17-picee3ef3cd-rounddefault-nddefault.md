# 16-canister Reactor workload

Replica execution simulation, not a mainnet TPS prediction. No consensus/network simulation. 16 cells, seven definitions each, running the heavy mix; 1/15 root workflows await block notifications.

Implementation: cdk-rsx. Raw Wasm SHA-256: `811d70843042233753aa5a170f6ac488e9bb60f73c7debdcf732fa034588eaab`. Exact build identity is retained in the JSON manifest.

PocketIC: pocket-ic-server 16.1.0; DTS enabled; benchmarking instruction limits disabled; one application subnet.
One tick = one execution round; rates below assume 600 ms per round. Includes both request and result batches.

Reactor instruction budget: 500000000; batch byte limit: 1900000; callback units: 40 (four reserved for control); workflow concurrency: 4096.

| Ingress/s offered | Batch items | Processed endpoint messages | Endpoint messages/s (whole run) | Blocks/s (whole run) | Endpoint messages/s (after warm-up, during arrivals) | Blocks/s (after warm-up, during arrivals) |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1000 | 1024 | 180000 | 3571.43 | 547.62 | 4212.50 | 429.31 |

Completed Reactor router request/notification deliveries, counted by receivers. Excludes response/event frames, expired requests, deferred attempts, wire duplicates and physical batch envelopes.

A step is one completed graph-state visit, including control and terminal nodes. Parallel branches and child workflows count separately; retries remain attempts of the same visit. Engine counters exclude Reactor delivery, cleanup and scheduler bookkeeping.

| Ingress/s offered | Ingress total | Batch items | Completed steps | Steps/s (whole run) | Steps/s (during arrivals) | Ingress queued at feed end | Workflows pending at feed end | Drain after arrivals (s) | Rejected ingress |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1000 | 18000 | 1024 | 594000 | 11785.71 | 6070.61 | 321 | 15973 | 32.4 | 0 |

Arrival-period rates include warm-up. Whole-run rates include the final drain. Per-round completion rates and backlog are retained in JSON; latency percentiles run from workflow admission to completion, excluding ingress queue time. They cover retained executions only, with sample/total counts reported when result retention has pruned older executions.

| Batch items | Trace start rounds | Complete entries in cohort | Cohort instructions (B) | Cohort heap-page component (B) | Completed steps during window |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1024 | 15–17 | 2120 | 21.500568 | 9.467760 | 6977 |

Native host traces cover entries selected at execution start during the bounded round window; the final export includes selected DTS entries that finish later. These are cohort instruction totals, not whole-workload totals. Fixed rounds can complete different work across candidates; boundary counters remain in JSON. Query, inspect and composite-query callback rows are excluded from replicated totals. Heap page charges are included in complete instructions. No Wasm observer is installed.

| Roots | Batch items | Dispatches | Rounds | Cross-canister calls | Messages (requests + acks) | Calls saved vs one-item protocol | Workflow/s (simulated) |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 18000 | 1024 | 27600 | 84 | 2530 | 5060 | 357470 | 380.95 |

Logical requests count selector requests, dispatch requests and child starts. Physical messages count cross-canister batch calls and their acknowledgements, including reverse result batches. Lower physical msg/s can accompany higher useful throughput because batching removes messages.

| Roots | Batch items | Logical requests/s | Physical IC msg/s | Dispatches/s | Cycles charged |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 18000 | 1024 | 3571.43 | 100.40 | 547.62 | 1244066746430 |

The tables above preserve the primary workload boundary. The separate tail below uses ordinary 600 ms ticks until all committed blocks are certified and scheduled app/transport/region maintenance is quiet. It makes no forced collector or publication calls. Subthreshold region debt is retained in JSON.

| Batch items | Tail completed | Extra rounds | Extra cycles | Extra complete-entry instructions | Primary + tail rounds | Primary + tail cycles | Primary + tail complete-entry instructions |
| ---: | :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1024 | true | 2 | 101090456 | unavailable | 86 | 1244167836886 | unavailable |

| Roots | Batch items | Total allocated Wasm before (MiB) | Total allocated Wasm after tail (MiB) | Total stable after tail (MiB) |
| ---: | ---: | ---: | ---: | ---: |
| 18000 | 1024 | 16437.00 | 17002.00 | 1.00 |

The final management memory snapshot is sampled after the measured maintenance tail. Management inspection can execute further replica rounds, outside both timed intervals. These are logical allocation totals across canisters, including any runtime address reservation, not live payload or resident RAM.

The weighted root mix is recorded in the manifest; child executions are included in Workflow/s. Setup/queries, management calls, self async launchers and timers are excluded from cross-canister calls. Source, binary hashes, counters and per-round samples are in the JSON beside this report.

This uses fixed-rate arrivals followed by a drain; growing backlog means the offered rate is not sustainable. PocketIC does not model consensus, network latency, competing canisters or production hardware. Mainnet load validation is still required.
