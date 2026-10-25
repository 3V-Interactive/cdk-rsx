# Minima access and scratch, 2026-10-22

The selected source is `614c714fa372e48132ecf85006ccd43f056f3110`, compared with qualified `6ad75439` (the implementation under `93b6d778`). It keeps three changes: Aeris streams complete mutation decoding through one workspace, dense Counting Bloom uses one block's touched-counter mask and initialized reusable proposals, and singleton sorted batches avoid a heap permutation. Ownership, generations, fixed encodings, complete Aeris backing validation, unchanged-Full behavior and statistical models are preserved.

The [all-26-family table](../../experiments/2026-10-22-minima-access-scratch/comparisons/family-comparison.md), [every function](../../experiments/2026-10-22-minima-access-scratch/comparisons/all-functions.csv), [capacity accounting](../../experiments/2026-10-22-minima-access-scratch/comparisons/capacity-comparison.csv) and [raw-audit summary](../../experiments/2026-10-22-minima-access-scratch/comparisons/full-audit-summary.json) retain exact labels and regressions. The complete comparison separates cohorts; it does not use an aggregate to claim every family improved.

| Selected cohort | Cases | Instructions lower / equal / higher | Heap fees lower / equal / higher |
| --- | ---: | --- | --- |
| Existing reads, estimates and mixed operations | 426 | **6 / 415 / 5** | **0 / 426 / 0** |
| Default complete write lifecycles | 156 | **10 / 146 / 0** | **7 / 149 / 0** |
| Separate Slot supplement | 8 | **0 / 8 / 0** | **0 / 8 / 0** |
| New sorted singleton supplement | 4 | **4 / 0 / 0** | **0 / 4 / 0** |

The eight Slot rows include four cases overlapping default writes. The four singleton rows are additional scenarios, with 128 matched calls. Each scenario warms once and captures 32 fresh awaited calls; complete instructions include preparation, verification, cleanup and all attempts. Body Counter0 and diagnostic I/O companions remain separate. Qualified baseline artifacts/results were reused by exact hash.

| Complete operation | Baseline mean instructions | Selected mean | Change | Heap-fee mean before → after |
| --- | ---: | ---: | ---: | ---: |
| Aeris scalar insert/remove/refine, 32 keys, preparation/verification/drop included | 171,310,593 | 88,930,893.5 | **−48.0879%** | 1,200,000 → 1,040,000 |
| Counting Bloom batch insert/remove, 256 keys, complete lifecycle | 2,558,446.0625 | 2,415,501.4375 | **−5.5872%** | 1,040,000 → 1,040,000 |
| Counting Bloom batch insert/remove, 1,024 keys, complete lifecycle | 5,306,519.875 | 4,693,737.375 | **−11.5477%** | 1,040,000 → 1,040,000 |
| Sorted singleton grouped lookup, distant | 834,079 | 833,267 | **−812 instructions** | unchanged |

Aeris improves all eight measured write cases. Its canonical decoder removes 82,944 bytes of simultaneous temporary backing by retaining compact metadata and streaming slots instead of keeping a padded image plus a decoded-slot vector. That byte figure is source arithmetic; the measured page reduction is reported independently. Counting Bloom replaces a whole-filter bitmap with an eight-word block mask; after accounting for larger linked-list heads, declared fixed bookkeeping falls by 3,616 bytes. Its measured gains occur without a heap-fee reduction.

All four singleton patterns save exactly 812 complete instructions on every matched call, with unchanged pages and one committed attempt. The selected core artifact is `4edf71221ad311767a1fb86dc767ae06d8c7a3bca002a63f8b0c536507c01f22`; the unchanged frozen host and reused baseline are pinned in the supplement receipts. Existing grouped sorted repeat/neighbor rows add **6–9 instructions**; one sorted build row adds **11**. These are the only five selected regressions, at most **0.001054%**, with no page-fee increase. Other sorted rows save small amounts. Every exact delta stays in the function table.

The earlier combined `8f8ea9d8` screen, which also included static-builder scratch drops, passed 590 saved-row comparisons and raw audits. It is experiment evidence, not the selected Main artifact. Removing those drops restores every Ribbon/ZOR/PHOBIC write row to the baseline. The fresh selected captures/raw audits match 13,600 existing business replies, 4,992 write replies and 256 Slot replies, with zero aborted work. All seven final artifacts have their own source/build identities; no combined artifact is relabeled as selected Main. Wasm/stable capacities remain unchanged; binary/accounting bytes change by +308 for core cohorts, −415 for papers and −333 for writes/Slot. These are not live/peak scratch figures.

| Rejected or deferred variant | Measured result or deciding limitation |
| --- | --- |
| Inline the papers scratch Box into service storage | All 32 steady rows tie exactly; guest install/KEEP instructions increase by 31,965 / 39,482, with no fee saving. |
| Construct papers scratch on the stack per call | All 32 rows are slower; 1,024 calls add 4,417,600 instructions (0.3819%), including a new 4,096-byte clear, with identical heap region ranges/fees. |
| Release Ribbon/PHOBIC/ZOR builder scratch earlier | ZOR adds 820–848 instructions and most PHOBIC writes regress; tiny Ribbon savings have no fee reduction. Excluded from selected source. |
| Slot last-node preflight view | Deferred: dense reuse reduces calls, but six interleaved headers change 96 copied bytes to 17,720. No general IC win was established; the selected Slot supplement remains unchanged. |

The [experiment notes and patches](../../experiments/2026-10-22-minima-access-scratch/README.md) retain these failures. The baseline papers pool already initializes its Global buffers once per bind and reuses them without clearing per loan; merely moving that pool cannot remove a nonexistent per-loan initialization.

First-read eligibility is preserved without a persistent cache. Aeris metadata remains separate from payload source nodes, and each streamed source window lives only inside its synchronous workspace loan. A direct stable read still copies bytes and can charge its heap destination. Tracking resets at each physical execution/callback; repeated native calls are not fresh IC epochs. The [permanent tree-get profile](../../experiments/2026-10-22-minima-access-scratch/profile/README.md) and maintained [entry-path guide](../../../docs/initpath.md) distinguish request/scratch work from executor statics, MethodContext, Store borrow metadata and boxed descriptors. Fewer scratch bytes alone do not predict fewer charged regions.

Native validation passed **382 tests**, with one pre-existing ignored test, plus **16 Node tests**; see [final native review](../../experiments/2026-10-22-minima-access-scratch/reviews/native-final.json). Tests cover stale/poisoned scratch, complete encodings and backing validation, first read/write traffic, overflow/underflow before mutation, Full, backend fault traps and durable fixture progress. The [evidence verification record](../../experiments/2026-10-22-minima-access-scratch/evidence/verification.json) pins canonical artifacts, host/source receipts, raw compressed/decompressed traces, attempt ledgers and actual lifecycle assertions. Source-derived contract hashes still change; equal payload encodings are not baseline-to-candidate KEEP admission proof.

All 159 core, 150 sketch and 32 paper-operation correctness/oracle replies match, and their complete instruction and heap-fee statistics tie the baseline, including the ordinary native/Hylix controls and HLL. The [RRT/RRts closure review](../../experiments/2026-10-22-minima-access-scratch/reviews/rrt-runtime-reuse.json) establishes that Minima is outside their actual dependency closures and that the shared qualified dependency trees/artifact identities remain unchanged. This reuses prior qualification by hash; it is **not a fresh Heavy16 run**. No shared allocator/executor, protocol or Store code changed. Shared entry-path changes require their own complete RRT/recovery qualification.

These results belong to pinned PocketIC 16.1, binary SHA-256 `2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f`, and its recorded 80,000-instruction access/dirty region charges. Wasm/stable capacities, live owner reservations and host RSS are distinct quantities. Native traffic, bounded profiles, same-Wasm KEEP, setup/cold lifecycle costs and steady endpoint totals establish different scopes; no unmeasured operation, live/peak scratch bound or universal mainnet price is inferred.
