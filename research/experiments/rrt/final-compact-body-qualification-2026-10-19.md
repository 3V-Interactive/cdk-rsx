# Final compact-value and Reactor body qualification

Frozen composition `623f8d6b` passes the matched Four8/16 and Chat gates, the exact populated SDK screen, focused native tests and the actual IC lifecycle cases. Whole instructions improve by **21.11% in Four8, 21.15% in Four16 and 10.05% in Chat** relative to selected `8b239b71`. These are measurements of the combination; component gains are not added together.

The composition keeps pooled Takt outcome maps, gives native `ValueSlot` heads a compiled buffer choice, inlines Reactor bodies up to 256 bytes while keeping route/operation slots at 32, and stores widened private Incoming/Completion/Publication records behind the existing typed `IndirectMap`. Public wire bytes, admission limits, budgets, scheduling, zero-timer continuation, ACK prefixes, retry identities, callback permits and ownership semantics are unchanged. Changed persisted layouts reject the former root contracts before typed interpretation; there is no legacy reader or migration for these development formats.

## Matched complete workloads

| Workload | Whole instructions, control → candidate | Change | Ordinary cycles change | Ordinary rounds | Ordinary p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Four8 | 900,225,108,868 → 710,154,671,751 | −21.1137% | −19.2435% | 174 → 149 | 98,400 → 83,400 ms |
| Four16 | 897,359,452,401 → 707,559,999,015 | −21.1509% | −19.1865% | 141 → 116 | 78,600 → 63,600 ms |
| Chat, 100k users | 1,545,769,574,020 → 1,390,344,540,736 | −10.0549% | −6.3728% | 129 → 129 | 2,400 → 2,400 ms upper bound |

Each Four population performs exactly 19,200 workflows, 594,000 visits, 202,800 task attempts, 180,000 deliveries, 27,600 blocks and 360,000 frames. All expected prefixes, per-canister sums, callback/executor closure, errors and tails pass. The eight-canister observer perturbs placement: 150 rounds and 2,924 batches versus the ordinary 149 and 2,938. Sixteen-canister placement matches. Throughput and latency claims use ordinary runs; instruction totals include all returning entries and matched observer overhead.

Chat uses the same 100,000-user population, 8 subnets × 8 canisters, fixed offered load, 40 warmup plus 80 measured 333 ms rounds and full drain. It commits and completes exactly 79,920 messages, with 323,676 visits, 83,916 attempts, 157,352 frames and 9,037 evictions; all tails and errors are zero. Its 15 correctness checks pass. Drain remains 9 rounds. Ordinary all-load mean latency increases from 777.5875 to 778.225 ms (**+0.6375 ms, +0.0820%**), while percentile bounds remain unchanged. The measured-window sample count changes from 53,226 to 53,232; observer packing and window placement differ and are preserved in the raw comparison.

The standalone body-only [tiny screen](reactor-body-inline-tiny-ic-2026-10-19.md) still limits generalization: 128-frame 32-byte bodies regress by 10.4–12.5%, 304-byte bodies by 4.7–5.3% and 65 KiB bodies by 0.18–0.29%. The 48- and 198-byte cases improve materially. Those cases remain visible alongside this real-workload selection. The isolated body short also took one extra round despite lower instructions; its [separate full8 result](reactor-body-inline-fourcans-2026-10-19.md) is recorded without inferring a size histogram from successful counts.

## Size and logical high-water

Ordinary canonical Four Wasm shrinks from **6,090,791 to 6,061,972 bytes** (−28,819); Chat shrinks from **4,061,822 to 4,029,809 bytes** (−32,013). Fresh native-generated interfaces equal the selected controls.

These are the existing ordinary `canister_status` values after drain. Wasm memory lengths are logical allocated high-water, include fixed reserved space, and are not live retained-payload or resident-memory measurements. Stable memory stays **64 KiB per canister** in every arm.

| Population | Control sum MiB | Candidate sum MiB | Change MiB | Control per-canister MiB range | Candidate per-canister MiB range |
| --- | ---: | ---: | ---: | ---: | ---: |
| four8 | 8,844.50 | 8,817.50 | -27 | 1,100.81–1,108.81 | 1,099.81–1,104.81 |
| four16 | 17,092.00 | 17,058.00 | -34 | 1,066.56–1,070.56 | 1,064.56–1,066.56 |
| chat | 66,415.00 | 66,438.00 | +23 | 1,036.31–1,049.31 | 1,036.31–1,049.31 |

The Chat high-water increase of 23 MiB across 64 canisters is retained as a tradeoff. The populated SDK screen is a separate result: all **288 complete samples across 96 cases and 2,568 calls** are exactly equal to the selected SDK control, including instructions, actions, state and memory. It adds no new SDK residual; see the [SDK packet](qualification/final-compact-body-sdk-2026-10-19/README.md).

## Safety and provenance

The merged focused subset passes 62 tests: byte policy 4, compact inline values 14, IndirectMap 7, NativeMap 3 and Reactor 34. It covers invalid policy/layout admission, exact aliases and last detachment, fallback sizes, rollback, checked first-entry access and paged recovery. This reuses the unchanged component suites rather than repeating the broad gate.

Actual IC qualification uses fresh canonical binaries and existing source-identical clients. Reactor's 15 lifecycle flags and Takt's 16 checks pass, including saved 1,800,001-byte completion rollback/retry/KEEP, 1,950,001-byte owed output, callback failure isolation, unresolved-address pinning and typed migrations. Owed-output scenarios intentionally retain two publication frames and one reply, with zero physical permits; they are not drain claims. Ten compact-value checks cover live aliases, late traps, changed binaries and full fallback. The large partial-join gate passes ten checks: two stored siblings and one waiting child survive KEEP with original deadline and exact 60,000-byte owning payloads; success and first-error order, terminal KEEP, forgetting and budget-one cleanup pass.

The physical format negatives are attributable separately. Two compact ABI1 roots reject the current small/medium buffers, and the old programs remain writable. A Reactor-only root without `ValueSlot` fields rejects the old 32-byte body/map layout and preserves its old module hash, logical memory size and public snapshot; it then queues another body successfully. Four additional host-only checks exercise a newly inline 198-byte body through a post-scope trap, partial publication/outbox, publisher KEEP, recipient completion KEEP and exact consume-once. These assertions do not compare every raw memory byte.

The final Four canonical native and Wasm stages overlap in **149.646 s wall**; Chat overlaps in **57.302 s**. Both use the pinned toolchain, 16 jobs per stage, checksum freshness and content fingerprints with exclusive target leases. All 565 Four and 521 Chat source/build inputs remain unchanged. Ordinary and observer PIC instances run independently and concurrently; their host wall times are not a sequential performance comparison. No cached interface or saved memory image crosses the new layout.

Production is exactly `623f8d6b`. A fixture-only child adds the already reviewed compact ABI canister (`bb88020c`), and `31cd0987` updates one standalone fixture lock from the superseded const-SHA dependency to the selected local crate. The first attempt failed before compiling that fixture because its lock was stale. Its failure and worker-reap evidence are retained compactly. **`cargo metadata --no-deps --locked --offline` does not establish complete lock resolution**; the corrected preflight resolves full locked offline metadata for each standalone consumer. No production change or performance rerun resulted from this repair.

The [qualification receipt](qualification/final-compact-body-2026-10-19/receipt.json) pins new raw results, canonical metadata, source guards, commands and independent reviews. Unchanged controls are referenced by exact hash. The reusable [body lifecycle runners](experiments/reactor-body-lifecycle/README.md) preserve the qualified call sequences with runtime path arguments. The final packet distinguishes frozen qualification sources from these reusable path-only copies.
