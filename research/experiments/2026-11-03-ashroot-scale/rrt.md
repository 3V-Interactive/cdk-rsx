# Final ordinary RRT qualification

PASS for exact factory51b339/SDK481bafd, compared with the original current-round8038 artifact and successful run. All work, per-canister fairness, delivery and simulated latency match.

| Metric | Original8038 | Final481 | Change |
|---|---:|---:|---:|
| Uncompressed Wasm bytes | 3,706,537 | 2,386,863 | -1,319,674 |
| Code bytes | 2,011,066 | 1,949,896 | -61,170 |
| Data bytes | 720,277 | 343,933 | -376,344 |
| Complete replicated instructions | 91,990,893,178 | 91,511,933,178 | -478,960,000 |
| Included heap-page fees, instructions | 48,283,200,000 | 47,804,240,000 | -478,960,000 |
| Instructions excluding recorded heap fees | 43,707,693,178 | 43,707,693,178 | +0 |
| Complete cycles | 357,908,298,356 | 356,950,378,356 | -957,920,000 |
| Aggregate logical Wasm heap bytes | 269,484,032 | 504,365,056 | +234,881,024 |
| Aggregate stable memory bytes | 0 | 0 | +0 |

The instruction reduction is entirely explained by5,987 fewer recorded heap-page accesses; dirty pages and the remaining instruction total are unchanged. The logical heap increase is14MiB per canister, separate from module size.

| Latency definition | p50 ms | p95 ms | Max ms |
|---|---:|---:|---:|
| admission-to-completion | 4,800 | 11,400 | 18,600 |
| request receipt to completion; excludes IC ingress queue | 4,800 | 12,600 | 19,200 |
| durable request receipt to workflow start | 600 | 600 | 1,200 |

Every latency value above is identical to the control. Both runs complete19,200 workflows and594,000 steps in49 complete rounds/29,400 simulated ms, with2,434 physical calls, zero traps, zero reoffers and1,024 verified canonical blocks.

| Named API / callback group | Executions | Instruction change | Included heap-fee change |
|---|---:|---:|---:|
| canister_update start | 18,000 | -12,800,000 | -12,800,000 |
| canister_global_timer | 507 | +0 | +0 |
| canister_update <cdk-rsx internal> timer_executor | 858 | -76,720,000 | -76,720,000 |
| canister_update reactor_receive | 2,434 | -194,720,000 | -194,720,000 |
| callbacks (aggregate; table indices are image-specific) | 3,292 | -194,720,000 | -194,720,000 |

Callback table indices differ between images; only their aggregate is compared here. Named APIs retain exact execution counts. Final metrics also equal the prior D1 measured reference.

The strict underlying run returned0 and audit PASS. The outer reporting driver then failed on a Path/str check; that failure remains unchanged. Separate postcheck.json verifies all original source/artifact/private1,903-file/Node/Bun/reference hashes and confirms server closure plus empty owned-state cleanup. No workload rerun or audit waiver occurred.

comparison.json retains exact evidence hashes, work/delivery/fairness fields, all instruction phases, per-API counters and qualified host-wall observations. Later source successors are not relabeled as this measured image.
