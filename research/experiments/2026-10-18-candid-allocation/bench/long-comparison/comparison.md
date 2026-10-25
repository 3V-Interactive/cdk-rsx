# Matched current wasm64 application comparison

Whole generated synchronous endpoint instructions are primary. Means include every call; cycles and capacities remain separate. Trials share the same inputs and population history; the recorded trial and actual-call counts define each denominator. All baseline/candidate actions, outcomes and inspected state match. Upstream remains the independent wasm32 control.

| Control | Population size | Trace | Calls | Baseline instructions/call | Candidate instructions/call | Change |
|---|---:|---|---:|---:|---:|---:|
| rsx-heap | 100,000 | checkout-distributed1024 | 1024 | 8,963,960.74 | 2,552,194.71 | -71.53% |
| rsx-heap | 100,000 | preview-distributed1024 | 1024 | 7,211,185.21 | 2,196,552.91 | -69.54% |
| rsx-heap | 100,000 | transfer-distributed1024 | 1024 | 8,639,189.68 | 1,720,667.16 | -80.08% |
| rsx-retained | 100,000 | checkout-distributed1024 | 1024 | 2,376,846.11 | 2,378,555.35 | +0.07% |
| rsx-retained | 100,000 | preview-distributed1024 | 1024 | 1,672,882.65 | 1,675,803.24 | +0.17% |
| rsx-retained | 100,000 | transfer-distributed1024 | 1024 | 1,784,364.19 | 1,785,151.08 | +0.04% |
| rsx-stable | 100,000 | checkout-distributed1024 | 1024 | 3,195,906.51 | 3,214,894.62 | +0.59% |
| rsx-stable | 100,000 | preview-distributed1024 | 1024 | 838,398.35 | 853,735.76 | +1.83% |
| rsx-stable | 100,000 | transfer-distributed1024 | 1024 | 2,278,756.90 | 2,293,611.56 | +0.65% |
| upstream-stable | 100,000 | checkout-distributed1024 | 1024 | 3,413,633.72 | 3,413,633.72 | +0.00% |
| upstream-stable | 100,000 | preview-distributed1024 | 1024 | 2,684,006.83 | 2,684,006.83 | +0.00% |
| upstream-stable | 100,000 | transfer-distributed1024 | 1024 | 2,297,945.73 | 2,297,945.73 | +0.00% |

Every ordinary scenario, separate cycle debit and post-population capacity is retained in [comparison.json](comparison.json). Improvements and regressions must be assessed across the complete rows; no no-op subtraction or body-only inference is used.
