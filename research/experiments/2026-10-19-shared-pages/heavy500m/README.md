# Heavy16: shared pages, transport and deferred admission

The combined shared-page runtime, send/receive and deferred-admission changes reduced complete-workload instructions by **6.07%**, from **422.412 B to 396.789 B**. Primary completion took **68 → 62 rounds**; including ordinary publication/maintenance, completion took **70 → 63 rounds**. Both artifacts completed the same business work. This first comparison is one matched run per artifact at the fixed **500,000,000-instruction Reactor turn threshold**. The later, separately matched **1.5B** pair is reported below with its own control; the first tables and per-function breakdown remain the original 500M comparison.

The change is a combined result. Moving work from ingress into scheduled turns explains part of the per-function redistribution; these measurements do not isolate allocator, codec, transport or admission effects. The 500M setting is a cooperative application threshold, not a hard IC message limit or a guarantee that each entry ends below it.

| Complete workload, including normal maintenance | First public-Wire control | Combined candidate | Change |
|---|---:|---:|---:|
| All finished replicated entry instructions | 422.412 B | 396.789 B | -6.07% |
| Included heap page-access component | 114.645 B | 76.647 B | -33.14% |
| Residual after that component | 307.767 B | 320.142 B | +4.02% |
| Primary rounds / simulated seconds | 68 / 40.8 | 62 / 37.2 | -8.82% |
| Full rounds / simulated seconds | 70 / 42.0 | 63 / 37.8 | -10.00% |
| Whole-workload cycle debit | 1,023,099,513,645 | 976,870,821,371 | -4.52% |

Heap page-access charges fell by 37.998 B instructions, while the residual rose by 12.375 B. Residual means total minus the reported heap-page component; it includes other metered execution and system-call work and is **not pure CPU**. The page component is already included in the total. These complete native traces include successful replicated updates, timers and callbacks; they exclude setup, later management inspection, query/inspect executions, scheduler-only overhead and aborted DTS attempts. Discarded query rows remain in the exact raw archives.

Both runs submitted 18,000 roots, completed 1,200 children and 594,000 workflow steps, made 202,800 task attempts, processed 180,000 endpoint deliveries and committed 27,600 blocks. Both offered/accepted 360,000 frames with zero reoffers, ingress rejections or traps; workflow/transport queues and physical calls drained. The harness checked 1,024 canonical blocks, retry-byte identity and all 16 published tips through block 1,724. The maintenance tail was 2 → 1 rounds and 22,657,503 → 3,467,355 instructions.

| Function, full trace | Entries: control → candidate | Control instructions | Candidate instructions | Change |
|---|---:|---:|---:|---:|
| `reactor_turn` | 585 → 642 | 282.600 B | 314.554 B | +11.31% |
| `start` | 18,000 → 18,000 | 81.028 B | 26.253 B | -67.60% |
| `timer_executor` | 268 → 283 | 28.544 B | 25.055 B | -12.22% |
| `reactor_receive` | 2,127 → 2,560 | 20.813 B | 22.191 B | +6.62% |
| `all reply callbacks` | 2,980 → 3,485 | 9.040 B | 8.463 B | -6.38% |
| `global timer` | 430 → 427 | 0.387 B | 0.272 B | -29.64% |

Callback table indices differ between binaries, so reply callbacks are grouped by API rather than assigned invented matching symbols. Physical application calls increased **2,127 → 2,560 (+20.36%)** and scheduler turns **693 → 733**. The ingress gain is not the whole-workload gain: all 18,000 `start` entries averaged **4,501,566.42 → 1,458,519.61 instructions (−67.60%)**, while `reactor_turn` totals rose as deferred work executed there. [summary.json](summary.json) contains exact counts, page/residual components and ingress quantiles.

Candidate latency from **request receipt to root completion**, including its durable queue but excluding the IC ingress queue, is **21.0 s p50 / 27.0 s p95 / 33.0 s maximum** over all 18,000 roots. Queue delay alone is **0.6 / 1.8 / 2.4 s**. The old control did not archive the same root-only distribution, so an exact matched root-latency percentage cannot be recovered. Its older 19,200-root-and-child workflow-admission metric was 22.8 / 33.6 / 36.6 s; the candidate’s corresponding metric is 19.8 / 26.4 / 31.8 s, but that candidate metric excludes the durable queue and is not the user-latency headline.

Logical Wasm memory after drain across all 16 canisters fell **17,698,914,304 → 620,363,776 bytes**. Stable memory was 1,048,576 bytes in both. These are committed capacities, not live payload or resident RAM; the control reserves a large fixed runtime range, while the candidate grows shared pages on demand. The configured per-canister Wasm memory limit remains 3 GiB.

Configuration is matched: 16 canisters on one application subnet, 1,000 root requests/s for 30 × 600 ms arrival rounds, concurrency 4,096, batches up to 1,024 frames / 1,900,000 bytes, and 40 callback units. Both use the same immutable PocketIC 16.1 binary `1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c`, complete host memory tracing, DTS and default replica round limits. This simulates replica execution; it is not a mainnet throughput estimate. Host wall time is not the simulated completion time.

Control Wasm: `396d8865875ab939a53f611ac022e9b40ef2613a3e1de34df91b11431f3b7b14`. Candidate Wasm: `e7ce653406253061a016abe08aa7d079c09efe220c819cffb50277196276e8f4`, built canonically from `be687a22` in 142.46 s. All 685 candidate input hashes match that Git revision and remained unchanged during the build. Both run receipts report unchanged guarded inputs and successful completion. [provenance.json](provenance.json) and [build/source-build-receipt.json](build/source-build-receipt.json) pin the original paths and identities. No binaries are duplicated here.

[Independent IC review](independent-review.json) passed the candidate source/build, all 16 raw traces, completed work, closure and accounting. The separate [lifecycle packet](../lifecycle/README.md) qualifies ownership, await, rollback, changed-binary KEEP and incompatible-profile rejection for the shared-page implementation. That correctness gate does not establish this performance result.

The compact packet contains source guards, canonical metadata/build logs, independent audits, run receipts and derived metrics. Each control/candidate folder's `raw-location.json` pins the original result path and hash plus its trace directory under `research/experiments/2026-10-19-page-locality/runs/`; those archives include exact harness source and raw trace payloads and are not duplicated here. The full source snapshot and immutable binaries remain at their recorded repository-local artifact paths. Recompute full totals, page charges, function counts, completed work and ingress distributions with `python3 summarize.py --source-root /path/to/icrustmem`. The script verifies each result/trace hash and archived aggregate before writing `summary.json`.

## Separate matched turn-budget comparison

Both budget pairs use the same two immutable Wasms and the same completed business work. Only the configured turn threshold changes between budgets; each row pair has its own measured control. The 1.5B traces and audit receipts are separate from the 500M evidence.

| Turn threshold | Artifact | Complete instructions | Included heap pages | Residual | Primary + tail rounds |
|---|---|---:|---:|---:|---:|
| 500M | control | 422.412 B | 114.645 B | 307.767 B | 68 + 2 |
| 500M | candidate | 396.789 B | 76.647 B | 320.142 B | 62 + 1 |
| 1.5B | control | 413.599 B | 103.124 B | 310.476 B | 69 + 0 |
| 1.5B | candidate | 380.982 B | 59.219 B | 321.762 B | 66 + 1 |

At 1.5B, the candidate reduces total instructions **7.89%**, the included page component **42.57%**, and complete cycle debit **6.39%** against its matched control; residual instructions rise **3.64%**. It completes in **66 + 1 rounds**, versus the control’s **69 + 0**. Both still complete all 19,200 workflows, 594,000 steps and 27,600 blocks without rejections or traps. This candidate excludes the later work-in-progress deferred Store reclamation changes.

Compared with its own 500M run, the 1.5B candidate uses **3.98% fewer instructions**, but full completion takes **67 rather than 63 rounds**. Candidate queue-inclusive root latency changes from **21.0 / 27.0 / 33.0 s** to **12.0 / 23.4 / 33.6 s** (p50/p95/max); queue delay changes from **0.6 / 1.8 / 2.4 s** to **1.2 / 3.6 / 9.6 s**. All distributions contain all 18,000 roots. The control still has no root-only samples; its 1.5B workflow-admission distribution is 15.6 / 24.0 / 35.4 s across 19,200 roots and children.

Every ingress entry is included in the means below; they do not substitute for the downstream complete-workload totals. Accessed and dirty region counts are distinct events, and the reported page component is included in entry instructions.

| Turn threshold | Artifact | `start` entries | Mean instructions | Mean heap-page instructions | Mean accessed / dirty 64 KiB regions |
|---|---|---:|---:|---:|---:|
| 500M | control | 18,000 | 4,501,566.42 | 3,758,693.33 | 25.95 / 21.03 |
| 500M | candidate | 18,000 | 1,458,519.61 | 1,428,791.11 | 10.24 / 7.62 |
| 1.5B | control | 18,000 | 4,595,345.26 | 3,896,813.33 | 26.91 / 21.80 |
| 1.5B | candidate | 18,000 | 1,423,248.79 | 1,393,493.33 | 10.02 / 7.40 |

| Function, separate 1.5B full trace | Entries: control → candidate | Control instructions | Candidate instructions | Change |
|---|---:|---:|---:|---:|
| `timer_executor` | 617 → 651 | 195.720 B | 214.416 B | +9.55% |
| `reactor_turn` | 101 → 107 | 107.828 B | 114.907 B | +6.57% |
| `start` | 18,000 → 18,000 | 82.716 B | 25.618 B | -69.03% |
| `reactor_receive` | 1,630 → 1,729 | 19.464 B | 19.363 B | -0.52% |
| `all reply callbacks` | 2,348 → 2,487 | 7.455 B | 6.316 B | -15.28% |
| `global timer` | 406 → 429 | 0.416 B | 0.361 B | -13.08% |

[1.5B summary](budget1500/summary.json), [control independent audit](budget1500/control/independent-review.json) and [candidate independent audit](budget1500/candidate/independent-review.json) preserve exact totals and scopes. Recompute this pair with `python3 summarize-budgets.py --source-root /path/to/icrustmem`. Its relative raw-run pointers refer to the separately archived 1.5B directories. No new Wasm build or lifecycle test was required to change this runtime threshold.
