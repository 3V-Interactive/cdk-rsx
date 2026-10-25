# RRT and HRRT page profiling, 19 October 2026

For the source-level explanation, logical first-read owners and per-entry
64 KiB counts, see [what the workload reads](page-access-hotspots-2026-10-19.md).

The opt-in profiler completed the matched heavy workload on both implementations with all coverage flags zero. It substantially changes execution: RRT took **8.64×** the selected control’s instructions and HRRT **4.35×**. These are **profiler perturbations**, not production runtime regressions. The corrected disabled builds passed separately; HRRT’s costs exactly match its selected control and RRT’s instructions differ by −0.000305%.

Both implementations completed 18,000 starts, 19,200 workflows, 594,000 steps, 202,800 attempts, 180,000 endpoint deliveries, 27,600 blocks and 360,000 wire frames. Each arm passed 1,024 canonical block checks and final certificate checks through block 1,724 on all 16 canisters. No traps, failures, reoffers or remaining application/transport tails were accepted. The original 500M cooperative budget, 1.9MB/1,024-frame batch caps, 40 callback units, 4,096 concurrency, deadlines, retries and 600ms ticks stayed unchanged. Primary and ordinary scheduled publication tails remain separate.

Complete instructions below come from the unchanged outer observer; rounds, latency and batching use its separately run ordinary partner. Memory inspection occurs after both measured intervals and may execute further management rounds. It measures logical Wasm allocation, not live payload or RSS. RRT’s post-tail logical allocation was 17,790,140,416 bytes with profiling versus 17,827,889,152 in the control; HRRT’s was 388,890,624 versus 239,861,760. The normal page-instrumented Wasm sizes were 9,428,372 bytes for RRT and 4,574,211 for HRRT.

| Implementation | Mode | Complete instructions (B) | Primary + tail rounds | Batches | p50 / p95 / max latency (s) |
| --- | --- | ---: | ---: | ---: | --- |
| RRT | Selected control | 528.372160621 | 84 + 2 | 2,530 | 31.8 / 43.8 / 47.4 |
| RRT | Profiler disabled | 528.370551261 | 84 + 2 | 2,530 | 31.8 / 43.8 / 47.4 |
| RRT | Page diagnostic | 4565.204795537 | 716 + 0 | 15,549 | 295.2 / 416.4 / 426 |
| HRRT | Selected control | 149.790695594 | 52 + 0 | 2,379 | 4.8 / 13.8 / 23.4 |
| HRRT | Profiler disabled | 149.790695594 | 52 + 0 | 2,379 | 4.8 / 13.8 / 23.4 |
| HRRT | Page diagnostic | 651.646469321 | 102 + 2 | 2,350 | 46.8 / 57 / 60 |

Counts are globally deduplicated **within each successful physical execution**, then accumulated across the workload. Read, accessed (read/write union) and dirty (written) events are tracked separately at 4KiB and 64KiB. Consequently a page touched in 100 messages contributes up to 100 events. Query, initialization and trapped-attempt accesses are excluded. All eight stable logical/model columns were zero in these retained/ordinary heap workloads; the separate [actual calibration](../../research/page-profiling/calibration-followup/README.md) proves positive stable coverage.

Physical entry averages below describe this **instrumented** execution. Extra scheduler turns and changed packing make workload totals alone misleading. A workflow can execute within start, receive, reply or timer contexts; entry names are not exclusive semantic work categories.

| Physical entry | RRT count | RRT mean 4KiB R / A / D | HRRT count | HRRT mean 4KiB R / A / D |
| --- | ---: | --- | ---: | --- |
| Start | 18,000 | 67.71 / 73.33 / 51.48 | 18,000 | 38.89 / 43.91 / 26.74 |
| Receive | 15,549 | 56.76 / 62.72 / 46.23 | 2,350 | 321.98 / 330.84 / 321.61 |
| SDK reply/reject | 23,427 | 43.98 / 46.68 / 32.49 | 3,093 | 257.29 / 301.69 / 287.54 |
| Workflow self-turn | 7,878 | 353.24 / 373.01 / 282.29 | 743 | 2144.84 / 2199.87 / 2064.39 |
| Timer executor | 846 | 96.47 / 103.24 / 54.22 | 181 | 233.88 / 238.61 / 222.15 |
| Global timer | 3,441 | 6.59 / 6.81 / 5.02 | 435 | 7.75 / 8.41 / 6.37 |
| Timer reply/reject | 846 | 6.82 / 7.52 / 5.78 | 181 | 6.93 / 7.76 / 5.94 |

The paired ordinary/observer page tables and placement match exactly in both ON diagnostics. Their page commit counts close with the complete-entry counters: **69,987 RRT** and **24,983 HRRT**. The complete disabled RRT pair has a small placement difference, also present in its reused control; aggregate completion, latency, work and publication remain equal.

The following table groups **exclusive first-event owners**, using the innermost active lexical scope. Each accessed and dirty event has its own owner; a later first dirty/read event can belong to another scope. Per-scope dirty/read ownership can therefore exceed accessed ownership. Ancestor rows attribute the same first events to enclosing scopes, overlap, and are never added as independent page-use unions.

| First-owner region | RRT 4KiB A / D | RRT modeled tracking (B) | HRRT 4KiB A / D | HRRT modeled tracking (B) |
| --- | ---: | ---: | ---: | ---: |
| Store API regions | 4,606,208 / 3,090,728 | 165.787 | 0 / 0 | 0.000 |
| Heap allocator | 831,408 / 921,541 | 19.368 | 1,770,835 / 1,773,252 | 67.417 |
| Wire codec | 1,822 / 850 | 0.000 | 62,462 / 12,812 | 0.238 |
| Public Candid codec | 90,223 / 17,984 | 4.320 | 106,434 / 34,274 | 2.884 |
| Reactor regions | 130,437 / 60,574 | 1.819 | 915,553 / 828,029 | 31.554 |
| Takt regions | 52,846 / 46,804 | 1.462 | 579,362 / 537,094 | 5.942 |
| Application regions | 227,008 / 192,159 | 9.699 | 340,772 / 132,575 | 15.683 |
| Unscoped | 504,612 / 367,835 | 40.609 | 408,248 / 386,259 | 26.421 |

Store read/write regions include the application callbacks passed through those APIs. This table does not isolate internal Store instructions or establish a “Store tax.” Allocation and release can first-touch bookkeeping, payload and shared pages; assigning an event to a region does not establish that it can be avoided. START_BODY and other source labels are lexical regions, not complete wrapper/argument teardown. All unscoped touches remain in the physical-entry totals. A low codec first-owner row does not mean little codec work: allocation inside it belongs to the allocator region, and later accesses to already touched pages add no new first events.

The pinned IC model projects **80,000 instructions per first 64KiB access plus 80,000 per first dirty region**. It is not 5,000 multiplied by logical 4KiB counts. ON workload totals are RRT 6,444,564 accessed / 4,698,475 dirty 4KiB events and 1,726,833 / 1,311,462 64KiB events; HRRT 4,183,666 / 3,704,295 and 1,010,574 / 866,156. The heap projections are **243.064B RRT** and **150.138B HRRT** in these profiled executions only. Stable modeling separately includes the first-read helper exemption.

These projections are not exact telemetry: actual calibration found identical-source/destination memory.copy logically writes while the engine avoids the dirty charge. Do not subtract the projection from Counter0 as an ordinary-code remainder, or divide it by an unprofiled control as a production fee share. The 2MiB-plus-alignment private reservation, source marker spills, injected helper instructions/tracking and changed scheduling remain real diagnostic costs; private helper accesses are excluded from logical application counters. See [IC charging and conditional host effects](../../research/page-profiling/README.md).

Frozen source is `da571347bfbe8a8ba549edd74e3218c1e7de775f`: selected main `81534536`, SDK direct-block scopes `e70195cc`, promoted tool `7f4e4ae7`, and explicit canonical/plain-builder wiring. RRT froze 955 inputs; HRRT froze 346. Fresh public Candid interfaces equal the selected controls. Observer audits byte-checked original function bodies and memory/data/import/table sections against each page-instrumented input. The profiler is opt-in and fresh-install-only.

The initial closure-based disabled candidate is retained as superseded evidence: it grew RRT by 195,363 bytes and inhibited projection specialization despite passing the workload. Direct cfg-disabled block expansion restored the original projection bodies. Both corrected disabled artifacts were freshly built and tested because complete code/data hashes still differed. Small 4-canister feasibility probes preceded the ON workloads. Missing sparse-document/tool-lock and module-resolution preflights were preserved; none relaxed workload limits or reran a failed business workload.

All four final pairs passed independent source, artifact, callback and workload audits; the ON pairs additionally passed full page-table audits. [Compact qualification data](../../research/page-profiling/rrt-hrrt-qualification-2026-10-19/README.md) includes raw reports, content-deduplicated counter snapshots, build/source pins, comparison details and the superseded/failure records. Selected controls are reused by hash, without duplicate binaries or control rebuilds.
