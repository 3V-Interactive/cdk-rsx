# Independent frozen-artifact and numeric review — 2026-10-27

PASS for the selected SDK cleanup and matched Heavy16 comparison. Complete replicated instructions, primary instructions, observer/discarded instruction buckets, heap-page buckets, work, final state, recorded latency summaries, simulated completion time, physical calls and grown memory capacity match exactly for each engine. RRT cycles also match; RRTS cycles increase by 874. This establishes unchanged results for these exact workloads and artifacts, without a performance-improvement claim.

Candidate SDK implementation is `65ea04622ab5eff96363deb167dad74b20bcdf95`; candidate application/harness commit is `21d4c05815378e47b70d3fd9c4c1b32c6f680e10`. Controls are the qualified after-Takt-UX artifacts recorded under application/harness commit `b746e1f44c2368ae806c5112f688e68d74e617e9`, with SDK source matching `33f54b62b46a6693ff6e193a752e052eaa124884`.

| Installed artifact | SHA-256 |
| --- | --- |
| RRT control | `92fdef22050c7ef9ddb9c51986e86e08dc03f0820875d4d9540e142dd4a90e12` |
| RRT candidate | `2d433cc9aa553282ed63a8a4fcf1cf8a831f431014d55b711ac08474ba99bd4a` |
| RRTS control | `5757570425fd150799d4c2cb0ed7dda52b5835e36cf1bb99a6d15394169e0ed2` |
| RRTS candidate | `9bf789ab4b2f4ac64fb2444f877c98ca008a827fdba85eccc6d3957c6868ac65` |

All four runs use the same frozen PocketIC binary, SHA-256 `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`. Source/build paths, compiler, wasm64 target, flags, release profile and empty feature selection match. The complete recorded benchmark configuration and archived host-harness source identities match across all four runs. The harness identity independently computed from sorted `(path, source SHA-256)` pairs is `93a98b4526c563ee37ac233e410e443ac745dce6e348995cca1479f028f814b2`.

The reviewer independently rehashed all 18 packaged output files for each case, validated archived source contents and source-row identities, checked raw result/launch-manifest hashes and successful unchanged-source process receipts, and processed the compressed/raw trace shards with Python integer arithmetic. This independently recomputed both primary and complete totals instead of using the existing JS summarizer. No compiler, Cargo, test suite or PocketIC process was invoked by the reviewer.

| Case | Archived source records verified | Shards verified | Execution rows verified |
| --- | ---: | ---: | ---: |
| RRT control | 954 | 1,648 | 44,272 |
| RRT candidate | 956 | 1,648 | 44,272 |
| RRTS control | 860 | 1,904 | 43,463 |
| RRTS candidate | 862 | 1,904 | 43,463 |

Every execution uses the expected installed artifact hash. Sequence IDs are unique; shard prefix membership, compressed/raw hashes, range bounds, dirty-subset coverage and exact page-fee identities hold. Trace truncation/drop/incomplete flags are false. All replicated rows are completed/committed; discarded rows are completed with a nonapplicable commit disposition. The recomputed row, shard, canister and fleet totals agree with both indexes and each root-owned audit. These checks cover 7,104 shards and 175,470 rows in total.

| Metric | RRT control and candidate | RRTS control and candidate |
| --- | ---: | ---: |
| Complete replicated instructions | 91,484,715,478 | 369,549,382,483 |
| Primary replicated instructions | 91,482,580,359 | 369,546,686,528 |
| Maintenance-tail replicated instructions | 2,135,119 | 2,695,955 |
| Complete replicated executions | 25,091 | 24,057 |
| Complete discarded instructions | 8,744,036,313 | 16,941,601,396 |
| Complete discarded executions | 19,181 | 19,406 |
| Complete recorded page-access instructions | 47,676,720,000 | 51,906,080,000 |
| Accessed / dirty 64-KiB heap regions | 319,362 / 276,597 | 346,216 / 302,610 |
| Complete simulated time | 29,400 ms / 49 rounds | 39,000 ms / 65 rounds |
| Physical calls | 2,434 | 2,009 |
| Workflow latency p50 / p95 / maximum | 4,800 / 11,400 / 18,600 ms | 19,800 / 27,000 / 31,200 ms |
| Root latency p50 / p95 / maximum | 4,800 / 12,600 / 19,200 ms | 21,000 / 28,200 / 33,000 ms |
| Queue delay p50 / p95 / maximum | 600 / 600 / 1,200 ms | 600 / 1,800 / 3,000 ms |
| Fleet Wasm / stable capacity after drain | 269,484,032 / 0 bytes | 269,484,032 / 273,940,480 bytes |

RRT complete cycles are exactly 364,676,342,956 in both cases. RRTS complete cycles change from 915,498,713,843 to 915,498,714,717: **+874 cycles**, approximately +0.0000000955%. The review does not assign a cause to that small cycle difference. Host process durations differ and are not a product-latency equivalence claim: RRT 535.573→537.053 seconds; RRTS 695.286→690.106 seconds.

Both engines perform exactly 18,000 accepted root workflows, 1,200 children, 594,000 steps, 202,800 task attempts, 180,000 endpoint messages, 27,600 dispatches and 360,000 Wire items. There are no ingress rejections, traps, failed workflows, failed calls, duplicate/reoffered frames or unresolved work at final drain. Per-canister final state is identical to its control. Every retry-byte flag is true; queues, event waits, transport callbacks, scheduler permits and ready work are empty; all certified prefixes reach 1,724. The seven workload graphs retain their pinned identities.

The archived raw result retains three latency summary objects (`latencyMillis`, `rootLatencyMillis`, `queueDelayMillis`) with scope/sample counts and p50/p95/maximum values. Those complete recorded objects match. The receipts do not retain full latency sample distributions, so the comparison must not claim distribution identity beyond these recorded summaries.

Public Wire JSON, generated TypeScript and both runtime sidecars are byte-identical to controls. WABT inspection verifies identical init and complete post-upgrade wrapper instructions, including bootstrap checks, marker validation/consumption, replay, admission and original lifecycle calls. Actual memory declarations remain `(memory i64 257 98304)`, with unchanged IC imports and exported method names. All captured application memory-directory Rust source records and workflow JSON records match their controls; the only changed application Rust source is the intended Reactor profiling-label owner.

Binary/static placement is not identical: RRT Wasm changes from 3,333,769 to 3,333,832 bytes (+63); RRTS changes from 3,594,914 to 3,594,900 bytes (−14). Both retain the same operator/SIMD-operator counts. Each candidate's data-end, aligned heap-base and startup reset span grow by 16 bytes within the original 64-KiB region; stack/control/bootstrap geometry and root marker/catalog addresses remain unchanged. Detailed source and emitted-guard review is in `ic-source.md`.

Both candidate-only fourcan lifecycle result files record all five checks true: populated history/replay/counter/peer restoration through drained KEEP, fresh work after KEEP, pending-work rejection without state loss, and continuation of the original wait before successful drained KEEP. Their recorded Wasm hashes equal the candidate artifacts above. Graph qualification records 12 operation cases and 15 populated KEEP/rollback/wrong-contract/growth checks passing across sparse, hub and path shapes. These are candidate qualification results; they do not establish control-SDK image compatibility with the candidate. Exact SDK source policies changed, and no old-image adapter or compatibility admission was added.

Comparison scope is complete finished replicated entries plus the separately captured normal maintenance tail, with observer/discarded work reported separately. Aborted/restarted DTS attempts and scheduler-only accounting are outside this selected instruction total. Logical/grown capacity is not live allocation or host RSS, and simulated IC time is not a mainnet throughput measurement. `comparison.json` agrees with this review for its selected metrics; its empty RRT difference map is not a claim that source files, artifact bytes, host durations or every raw result field are identical.

Raw evidence remains in `/dev/shm/newstack-takt-ux-20261027/{artifacts,results}/after-{rrt,rrts}` and `/dev/shm/newstack-sdk-cleanup-20261027/{artifacts,results}/{rrt,rrts}`. Candidate raw result SHA-256 values are `e2afc79f89521e9ea3d8792d829f4190adaecdc5038b210e75cef27faf7e3579` (RRT) and `0e540ebfd08f40541a418a7adea4748af4d6d030b5054e91f5c5cbdd6089d0a8` (RRTS).
