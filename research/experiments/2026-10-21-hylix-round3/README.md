# Hylix Round 3: matched workload and populated-map screens

21 October 2026. Actual MAIN remains runtime `3e3215de`, qualified at **391,405,250,500 instructions /66 rounds**. The later repository HEAD records host/docs work separately. Nyxus stays protected at **105,264,785,076 /49**, with both actual MAIN artifacts passing all five lifecycle gates and 340 fresh native/doc checks.

The complete Heavy16 instruction priority retains two qualified alternatives: bottom-up insertion saves **2.400%**, while shape-preserving search saves **1.704%**. Their latency and memory tradeoffs remain explicit. Dense slots and leaf-prefix nodes have useful ordinary-map evidence but no Heavy16 instruction improvement; dense-fast also remains above MAIN. These are separate measured candidates; savings cannot be added.

## Complete matched Heavy16

All six runs use 16 canisters, 30 arrival rounds at 1,000 roots/s, 600ms rounds, a 500M instruction budget, concurrency 4,096, 1,024-item/1.9MB batches and 40 callbacks on pinned PocketIC `1fc9e6f5`. All perform 18,000 roots +1,200 children, 594,000 steps, 202,800 attempts, 180,000 endpoint messages, 27,600 dispatches and 360,000 Wire items; 1,024 canonical blocks verify, with zero traps/reoffers.

| Complete metric | Actual MAIN removal | Bottom-up + removal | Shape-preserving search | Dense cache slots | Dense-fast | Leaf-prefix nodes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Runtime commit | `3e3215de` | `5a9cee40` | `64a273ae` | `8313ac1e` | `82cb9ca3` | `24055b00` |
| Wasm SHA-256 prefix | `98597273` | `a44ffb6d` | `49ae9c84` | `0aeaf52a` | `0875cce6` | `dce44cbb` |
| Instructions | 391,405,250,500 | 382,011,879,541 | 384,735,669,266 | 396,576,860,072 | 393,455,396,610 | 391,533,655,485 |
| Change vs removal | +0.0000% | -2.3999% | -1.7040% | +1.3213% | +0.5238% | +0.0328% |
| Rounds, including maintenance | 66 | 66 | 68 | 69 | 69 | 68 |
| Admission p50 / p95 / max, s | 20.4 / 28.8 / 31.8 | 21.0 / 29.4 / 33.0 | 21.6 / 28.8 / 30.6 | 22.2 / 30.0 / 32.4 | 24.0 / 30.0 / 32.4 | 21.6 / 28.8 / 32.4 |
| Receipt p50 / p95 / max, s | 22.2 / 29.4 / 33.0 | 22.2 / 30.0 / 34.8 | 22.8 / 29.4 / 31.8 | 23.4 / 30.6 / 33.0 | 25.2 / 31.2 / 34.2 | 22.8 / 30.0 / 33.6 |
| Workflows/s over complete simulated time¹ | 484.85 | 484.85 | 470.59 | 463.77 | 463.77 | 470.59 |
| Physical calls | 2,069 | 1,995 | 2,070 | 2,123 | 2,111 | 2,045 |
| Included heap-page instructions | 62,318,560,000 | 61,634,880,000 | 62,019,760,000 | 61,182,480,000 | 60,666,800,000 | 62,092,800,000 |
| Grown stable capacity, bytes | 279,511,040 | 285,736,960 | 279,445,504 | 282,918,912 | 282,066,944 | 280,952,832 |
| Exact-artifact lifecycle | PASS 5/5 | PASS 5/5 | PASS 5/5 | NOT RUN | NOT RUN | NOT RUN |

¹Derived as 19,200 workflows divided by complete simulated duration, including maintenance. Heap capacity is **269,484,032 bytes** in every run. Instructions include normal maintenance and memory fees; aborted DTS attempts and scheduler-only accounting are absent. Grown capacity is not live payload or resident RAM. Receipt latency excludes the IC ingress queue.

Shape saves 6,669,581,234 instructions and 65,536 stable bytes, with two extra rounds, p50 +1.2s, equal p95 and maximum −1.2s. Bottom-up saves 9,393,370,959 instructions at equal rounds, with admission +0.6/+0.6/+1.2s and 6,225,920 extra stable bytes. Both remain alternatives pending their own actual MAIN integration/Nyxus qualification; ordinary-map regressions do not reject these Heavy16 savings.

Dense slots add 1.3213% instructions, three rounds and 3,407,872 stable bytes; all admission quantiles rise. Dense-fast recovers **0.7871% versus its dense parent** but still adds **0.5238% versus MAIN**, three rounds and 2,555,904 stable bytes; admission p50/p95/max rise 3.6/1.2/0.6s versus MAIN. Leaf-prefix adds 0.0328%, two rounds and 1,441,792 stable bytes, with p50/maximum +1.2/+0.6s. These three screens have no lifecycle qualification. This records workload tradeoffs without treating every individual regression as a blanket rejection gate.

Source/native review: shape retains preemptive split shape while reusing insertion search indices, ends immutable comparison loans before writes, preserves raw owner transfers and traps persistent errors. The 348-check suite passes; 188 image comparisons retain hashes/logs, but deleted raw images cannot be re-audited. Dense slots preserve stable controls/pins, FIFO/refill behavior and initialized buffers (345 checks). Leaf-prefix separates leaf/branch extents with checked initialized prefix loans and matching allocations (377 checks); it intentionally changes allocation classes. These native counts include docs and are distinct from IC qualification. Dense-fast source/native review and 346 checks also pass; copied-read pin updates and a duplicate mutable-byte check are removed. Its [sealed full screen](../../../rrt/tmp/hylix-round3-20261021/dense-cache-fast-sealed-summary.json) is complete and unselected, with lifecycle and populated-map checks NOT RUN.

## Three populated maps

Three interleaved `u64/u64` maps hold **100k or 1M entries per map** (300k/3M total), populated in ascending order during earlier committed calls. Each result retains 16 hashed raw shards /768 committed rows: **753 measured calls** plus **15 loading noops**. The primary totals below exclude those separately reported noops (7,249,095 instructions per run); the full 768-row ledgers differ by exactly that amount.

Complete public-call instructions include SDK/Wire, API/copy work and heap/stable fees, with no noop subtraction. One untimed noop precedes each uninterrupted sequence; capacity/trace observers occur only between groups, exhaustive final-content queries after tracing. All request/results and final digests agree within each population. Observed cycles remain cycles; concurrently collected client wall times do not establish replica latency.

| Variant | 300k instructions, 753 calls | Change | 3M instructions, 753 calls | Change | 3M grown stable bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| Removal | 2,345,461,273 | +0.00% | 3,181,219,348 | +0.00% | 409,665,536 |
| Bottom-up | 2,418,038,149 | +3.09% | 2,039,048,378 | -35.90% | 384,040,960 |
| Shape | 2,360,789,257 | +0.65% | 3,195,051,154 | +0.43% | 409,665,536 |
| Dense | 2,246,343,724 | -4.23% | 3,082,675,777 | -3.10% | 409,665,536 |
| Leaf | NOT RUN | — | 2,972,883,741 | -6.55% | 217,645,056 |

All map variants grow **16,842,752 heap bytes**. Bottom-up 300k stable capacity is 38,469,632 bytes versus removal/shape/dense 41,025,536. Leaf-prefix saves **192,020,480 stable bytes (46.87%)** at 3M; no 300k leaf-prefix measurement is claimed. The distinct map diagnostic server is `2e1dae35`, not the complete-workload server.

At 3M rows, means below are complete instructions per public call, rounded to the nearest integer; a batch row measures the whole batch. Distant single calls are a sequence mean, not one first lookup. Alternating maxima use keyed `remove_entry`, including its search cost, because no public `pop_last` exists.

| 3M measured case | Removal | Bottom-up | Shape | Dense | Leaf-prefix |
| --- | ---: | ---: | ---: | ---: | ---: |
| Distant lookups ×32 | 2,925,026 | 3,166,287 | 2,955,026 | 2,816,778 | 3,135,422 |
| Distant lookup, separate calls | 1,227,790 | 1,252,553 | 1,359,040 | 1,199,780 | 1,302,007 |
| Scan 4,096 rows | 7,480,124 | 7,276,872 | 7,480,124 | 7,297,386 | 6,939,116 |
| Single transfer | 1,690,837 | 1,727,190 | 1,851,188 | 1,694,091 | 1,842,769 |
| Transfers ×32 | 10,751,058 | 11,191,418 | 10,762,269 | 10,693,906 | 10,539,510 |
| Single insertion | 1,738,335 | 1,647,151 | 1,729,926 | 1,579,372 | 1,496,015 |
| Distributed single removal | 2,771,315 | 1,796,069 | 2,771,315 | 2,612,328 | 2,560,896 |
| Distributed removals ×32 | 23,155,399 | 9,158,228 | 23,155,399 | 23,027,088 | 20,746,721 |
| Absent removals ×32 | 2,193,529 | 2,240,331 | 2,193,529 | 2,058,459 | 2,274,227 |
| Alternating edge, single | 1,664,678 | 1,700,864 | 1,664,678 | 1,505,329 | 1,695,980 |
| Alternating edges ×32 | 3,100,273 | 3,043,804 | 3,100,273 | 2,963,437 | 2,954,990 |

Bottom-up changes occupancy/tree shape: its 3M total improves 35.90% but its 300k total rises 3.09%; distributed batch deletion changes −60.45% /+29.66%, respectively. At 3M it still regresses distant lookup/transfer calls and absent/edge-single deletion. Shape keeps deletion/scan means equal but increases several access/transfer means. Dense improves most 3M cases while single transfer rises; its Heavy16 regression remains separate.

Leaf-prefix improves the 3M scan, insertion, distributed deletion and batch-transfer means, but distant lookups, single transfers, absent deletion and edge-single deletion regress. Its 6.55% total and 46.87% capacity savings describe this ascending `u64/u64` population, not arbitrary keys, population order or all workloads. Exact means and all earlier access cases remain in the linked raw results.

## Current bounded source profile

Runtime `3e3215de` has a separate optimized-DWARF diagnostic artifact `06179873`, distinct from release `98597273`. The capture retains eight rows/two profiles after a Heavy16 prefix. One **timer_executor** reconciles **415,498,841 instructions** with zero adjustment or unexplained debit:

| Selected executor ledger | Instructions |
| --- | ---: |
| Prepaid static Wasm | 295,230,587 |
| Dynamic bulk lengths | 92,246,025 |
| API | 5,965,207 |
| Stable API | 6,297,022 |
| Heap-page fees | 6,800,000 |
| Stable-page fees | 8,960,000 |

Exclusive flat allocations include WorkingSet `load` 25.795M, Arena `read_with` 22.708M, WorkingSet `write` 18.085M /`read` 14.244M, allocation 13.014M, Wake Map `read_encoded` 12.974M and release 12.741M. These point to cache access, checked reads, copying and allocation for further screens; they do not prove repeated payload materialization.

Only 300/11,796 charge blocks and 300/720 dynamic sites are source-symbolized; 854/900 queried points resolve to archived source. Origin dictionaries are omitted and stack detail truncated, despite complete retained-row ledgers. Prepaid block boundaries/inline frames are not exclusive line costs or dynamic caller stacks. Two continuation ticks retain 27 unique rows/10 profiles and **no `reactor_turn`**. No reactor hot-path attribution, complete-workload cost share or diagnostic before/after saving is inferred.

## Pending and failed scopes

- **Payload repetition `6baa5c62`:** ordinary 139 and profiling 149 native/doc checks pass; ordinary Common LLVM IR contains no observer state/code/labels. Actual within-frame repetition is **UNMEASURED** pending a feature-on canonical artifact/capture. The observer counts attempts by exact context/allocation identity, keeps direct-buffer/retirement reads separate, and can report lower bounds after overflow; it proves neither safe typed sharing nor cache savings.
- **Shuffled population:** the frozen ascending seed requires `len == start`; chunk 0 commits 1,000 rows, then shuffled start 59,000 traps before insertion. Tracing never starts and measured calls are **zero**. This is a fixture mismatch with no engine-bug inference. The separate [population fixture](../2026-10-21-hylix-map-population/README.md) still needs matched qualification; no shuffled measurement is claimed.
- **Shape + leaf /bottom-up + leaf:** separate source experiments are being prepared; no combined IC result or additive saving is claimed.

The [compact receipt](receipt.json) records exact source/artifact identities, metrics, paths and SHA-256 proofs without copying raw traces. All 25 hashes in the [reviewer handoff](../../../rrt/tmp/hylix-round3-20261021/independent-review-handoff.json) were checked against actual files, as were nine map result/index ledgers, 144 compressed/raw shard pairs and the profile trace hashes. Local report links are verified. No unchanged code tests or builds were rerun for this report.

See [actual MAIN qualification](../2026-10-21-hylix-encoded-removal/README.md), [prior mutation tables](../2026-10-21-hylix-map-mutation/results.md) and the parent-owned [optimization assessment](../2026-10-21-hylix-assessment/README.md). Raw evidence stays under ignored `rrt/tmp/hylix-round{2,3}-20261021/`; this report does not integrate a candidate.
