# Independent NativeTable Heavy16 review

**Negative performance screen.** The ordinary integer-table candidate completes
the matched workload correctly, but increases instructions by **5.65%**, takes
more rounds and grows more logical Wasm memory than qualified ordinary af2.
This result does not select NativeTable for integration. Actual lifecycle
qualification is separate and need not delay selecting a faster candidate.

Frozen source `a6bce022effbdded08197fee3d84f3ff30a325cd`; Wasm
`e5f5fd23550dbfd6a35a1bf02a3a929f273b122cea3f6d86249daae1ed04143f`.
The 717 captured input files and their archived bytes validate. Changed source
introduces NativeTable, its typed Store arena-mutation capability and Takt
execution/node table adoption. Workflow graphs, Reactor/controller, admission
code and settings match af2. The expanded source inventory additionally pins
workspace member manifests; added pins alone are not a claim of new dependencies.
This candidate does not contain the derived-index scheduler optimization.

| Complete ordinary Heavy16 | af2 control | NativeTable |
| --- | ---: | ---: |
| Instructions | 386,486,115,834 | 408,303,900,646 |
| Included heap-page charges | 69,843,600,000 | 75,690,640,000 |
| Remaining instruction charges | 316,642,515,834 | 332,613,260,646 |
| Complete rounds / simulated time | 64 / 38.4s | 77 / 46.2s |
| Workflow latency p50 / p95 / max | 19.8 / 27.6 / 31.2s | 26.4 / 36.6 / 38.4s |
| Peer batches | 2,396 | 2,500 |
| Fleet logical Wasm capacity | 656,867,328 B | 701,956,096 B |
| Fleet logical stable capacity | 1,048,576 B | 1,048,576 B |

Instructions rise 21,817,784,812; heap charges rise 8.37% and remaining charges
rise 5.04%. Logical Wasm capacity rises 45,088,768 bytes (6.86%). These are grown
capacities and IC instruction charges, not resident RAM or pure CPU time.
The candidate's primary is 408,298,245,085 instructions over 76 rounds, followed
by 5,655,561 normal-tail instructions in six entries over one round.

The [independent audit](native-table-audit.json) passes exact 19,200 workflows,
594,000 visits, 202,800 attempts, 180,000 deliveries, 360,000 accepted frames,
27,600 blocks, 1,024 sampled blocks and all sixteen certified tips 1724. No
rejected work, reoffered frames, observed error/trap or pending workflow,
transport, callback, permit, runnable state or Store debt remains. Retry bytes
match. All 44,961 raw rows and per-file/fleet primary/complete totals validate,
including hashes, page bounds/subsets/charges and tail subtraction. The run
receipt records 167.3357s wall time and unchanged inputs. Result SHA256:
`4202a3ea7a17e9bdd48b7a90a604833e2faeccc08a5ea742243a91e06258103a`.

Reproduce with the [same trusted-loader auditor](scheduler-audit.mjs):

```sh
node research/experiments/2026-10-20-compute-reset/scheduler-audit.mjs \
  research/experiments/2026-10-19-page-locality/runs/rrt-native-table-500m-complete \
  research/experiments/2026-10-20-compute-reset/native-table-build
```

An archived build-evidence directory can replace the last argument. This is one
ordinary full run per artifact, with all finished replicated entries through
normal maintenance included. It does not attribute the regression to one helper
or predict interaction with other candidate changes.
