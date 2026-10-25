# Allocation-locality comparison

Primary values are mean complete synchronous endpoint metered instructions. Same Candid wire/checks, same app inputs and state; cycles are separate in the JSON. The independent upstream control uses wasm32, while all RSX controls use wasm64.

| Backend | Operation | Original 32-call trace baseline | Selected 32 KiB / call | Change | Long 1,024-call baseline | Selected / call | Change |
|---|---|---:|---:|---:|---:|---:|---:|
| rsx-retained | transfer | 1,821,762.97 | 1,822,623.84 | +0.05% | 1,784,364.19 | 1,785,151.08 | +0.04% |
| rsx-retained | checkout | 2,408,153.34 | 2,409,913.62 | +0.07% | 2,376,846.11 | 2,378,555.35 | +0.07% |
| rsx-retained | preview | 1,678,105.78 | 1,681,064.06 | +0.18% | 1,672,882.65 | 1,675,803.24 | +0.17% |
| rsx-stable | transfer | 2,189,849.41 | 2,204,516.34 | +0.67% | 2,278,756.90 | 2,293,611.56 | +0.65% |
| rsx-stable | checkout | 3,148,890.16 | 3,167,611.97 | +0.59% | 3,195,906.51 | 3,214,894.62 | +0.59% |
| rsx-stable | preview | 833,152.28 | 848,037.50 | +1.79% | 838,398.35 | 853,735.76 | +1.83% |
| rsx-heap | transfer | 8,679,062.91 | 1,704,404.00 | -80.36% | 8,639,189.68 | 1,720,667.16 | -80.08% |
| rsx-heap | checkout | 8,877,936.12 | 2,526,916.91 | -71.54% | 8,963,960.74 | 2,552,194.71 | -71.53% |
| rsx-heap | preview | 7,175,316.28 | 2,176,955.72 | -69.66% | 7,211,185.21 | 2,196,552.91 | -69.54% |
| upstream-stable | transfer | 2,487,449.03 | 2,487,449.03 | +0.00% | 2,297,945.73 | 2,297,945.73 | +0.00% |
| upstream-stable | checkout | 3,652,282.62 | 3,652,282.62 | +0.00% | 3,413,633.72 | 3,413,633.72 | +0.00% |
| upstream-stable | preview | 2,699,909.50 | 2,699,909.50 | +0.00% | 2,684,006.83 | 2,684,006.83 | +0.00% |

The 32-call columns average all 96 actual calls across three identical-input trials; the long columns include all 1,024 calls in one trial. Each trace has one untimed no-op before it, none inside. Repetitions do not increase input diversity. The full32-call matrix covers all three sizes and twelve scenarios, including success, duplicate and business rejection.

Worst selected regression across the 144 normal rows: 1.79%. Worst among the 12 long rows: 1.83%. Every tested post-population main/stable capacity is unchanged; this does not establish internal allocator headroom.

Rejected alternatives remain visible: [terminal-first general allocation](frontier-comparison/comparison.md) improved the large heap but regressed retained calls and lost contiguous capacity in native pressure tests. The [256KiB codec domain](codec-comparison/comparison.md) added roughly 160–179k instructions to durable calls. Reducing only the domain size to 32 KiB removed that large penalty; no codec/parser simplification was used.

All exact totals, remaining costs and separate cycle deltas: [selected 144 rows](codec32-comparison/comparison.json), [long 12 rows](long-comparison/comparison.json). These are endpoint totals, not an attribution of all remaining instructions to Candid, allocation or business logic. [Source hashes, artifact proofs, raw data and reproduction](README.md).
