# Independent frozen-artifact and numeric review — 2026-10-27

PASS for this matched Heavy16 qualification. No measured execution, latency, work, final-state or grown-capacity regression was found. RRT records fewer page-access instructions; RRts instruction totals are unchanged. Code/module storage increases, and RRts cycles increase by 123, as detailed below. This is one matched run per engine and revision.

Candidate SDK is `931f8c8087fa15cfeab56eb2f3979f7010e3f06d`, with harness `4c91209e5d87503079b728e98dfcabe0a194378e`. Control SDK is `65ea04622ab5eff96363deb167dad74b20bcdf95`, with recorded harness `21d4c05815378e47b70d3fd9c4c1b32c6f680e10`. All four captures use the same physical source path, pinned compiler, wasm64 target, release profile, target flags, empty features, benchmark configuration and frozen PocketIC binary: SHA-256 `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.

| Installed artifact | SHA-256 |
| --- | --- |
| RRT control | `2d433cc9aa553282ed63a8a4fcf1cf8a831f431014d55b711ac08474ba99bd4a` |
| RRT candidate | `e70307d724167c8a96d246ab6e770276be342e782e3080c6e8654763cc4b33b8` |
| RRts control | `9bf789ab4b2f4ac64fb2444f877c98ca008a827fdba85eccc6d3957c6868ac65` |
| RRts candidate | `ea7689766e09eaee559edcf46504d59bb3bb09b756c3dc8b9732c6c67f32e082` |

The independent Python checker rehashed all 72 packaged output files and all 3,634 archived source records. Every captured source record also matches its exact frozen SDK/harness Git commit; candidate source files match the measured checkout. Build and successful process receipts report unchanged sources, and every captured build input appears in the launch source guard. Raw result and launch-manifest hashes agree. No Cargo, build, test suite or IC process was invoked by this reviewer; source checkouts were untouched.

The checker independently processed 7,104 compressed trace shards and 175,470 execution rows using Python integers, without importing the JS summarizer. Compressed/raw hashes, unique sequence IDs, shard prefix membership, row ordering, page bounds, dirty-page coverage, artifact identities, completion/commit dispositions, and the exact 80,000-instruction page-fee identity hold. No trace truncation, dropped execution or incomplete-total flag is set. Recomputed shard, canister, primary, complete, tail and function totals agree with indexes and audits. RRT has 1,648 shards/44,272 rows per capture; RRts has 1,904/43,463.

| Complete metric | RRT control → candidate | RRts control → candidate |
| --- | ---: | ---: |
| Replicated instructions | 91,484,715,478 → 91,443,115,478 | 369,549,382,483 → same |
| Included page-access instructions | 47,676,720,000 → 47,635,120,000 | 51,906,080,000 → same |
| Replicated executions | 25,091 → same | 24,057 → same |
| Accessed / dirty 64-KiB regions | 319,362 / 276,597 → 318,842 / 276,597 | 346,216 / 302,610 → same |
| Maintenance-tail instructions | 2,135,119 → 2,055,119 | 2,695,955 → same |
| Discarded/query instructions | 8,744,036,313 → 8,719,716,313 | 16,941,601,396 → same |
| Simulated completion | 29,400 ms / 49 rounds → same | 39,000 ms / 65 rounds → same |
| Physical calls | 2,434 → same | 2,009 → same |
| Cycles | 364,676,342,956 → 364,593,142,956 | 915,498,714,717 → 915,498,714,840 |

RRT saves 41,600,000 complete replicated instructions (0.04547%), exactly its 520 fewer accessed regions at 80,000 instructions each. Non-page instructions are unchanged. The discarded/query reduction is likewise entirely page fees. RRts instructions and page counts match exactly; its +123 cycles are approximately +0.0000000134%, with no cause assigned here. Host process durations are 537.053→546.105 seconds for RRT and 690.106→691.736 seconds for RRts; these host timings do not establish product latency.

Both engines perform exactly 18,000 roots, 1,200 children, 594,000 steps, 202,800 task attempts, 180,000 endpoint deliveries, 27,600 dispatches and 360,000 Wire items, with 1,024 sampled canonical blocks and zero rejections, traps, failed workflows/calls, duplicate or reoffered frames. The seven workload graph identities, full per-canister final-state objects and full primary round-series objects match their controls. Retry-byte flags are true; queues, waits, physical calls, permits and ready work drain; certified prefixes reach 1,724.

All three complete recorded latency objects match, including scope, sample counts, p50, p95 and maximum. Workflow/root p95 remain 11,400/12,600 ms for RRT and 27,000/28,200 ms for RRts. Full latency sample distributions were not retained.

Grown fleet Wasm/stable capacity remains 269,484,032/0 bytes for RRT and 269,484,032/273,940,480 for RRts. Full management `memory_size` does increase: RRT 281,505,600→281,707,072 bytes (+201,472 fleet; +12,592/canister), RRts 558,016,080→558,027,840 (+11,760 fleet; +735/canister). Only `wasm_binary_size` changes within those management metrics. Packaged Wasm grows by 61,150 bytes for RRT and 34,041 for RRts. Static data-end/heap-base and startup reset span increase by 31,056 and 9,808 bytes respectively, within the existing static 64-KiB regions; the other recorded startup geometry is unchanged. Thus memory-capacity equality is not a claim of identical module storage or live allocation/RSS.

Public Wire JSON, generated TypeScript and both runtime sidecars are byte-identical to controls. Archived JS transport and harness logic match after the required relative import/path relocations; their raw source bytes differ at those paths. Candidate root-authoring and both actual RRT/RRts lifecycle receipts each pass five checks. Their saved runner identities and installed Wasm hashes were checked against the current runner/frozen artifacts. These qualify matching-candidate KEEP, drain/rejection/continuation and fixture conversion/rollback; they make no old-SDK-image compatibility claim.

`../comparison.json` contains control/current metrics, identities, exact deltas, source guards and lifecycle receipt hashes. `final-numeric-comparison.json` and `qualification_numeric.py` retain the detailed independent proof. Comparison scope is finished replicated entries plus the ordinary maintenance tail; aborted/restarted DTS attempts and scheduler-only charges remain outside this instruction total. Simulated IC time is not mainnet throughput, and this single pair establishes neither statistical equivalence nor a general performance improvement.
