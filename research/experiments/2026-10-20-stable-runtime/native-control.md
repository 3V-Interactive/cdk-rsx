# Retained control after stable integration

The matched native Heavy16 control passes after integrating the stable arena,
same-tree module adapter and collections. This verifies that the new shared
infrastructure does not regress this complete native workload. It does not
measure RRts or qualify every stable collection operation.

| Complete workload | Previous qualified native | Current native |
| --- | ---: | ---: |
| Replicated instructions, including maintenance | 107,757,066,864 | 105,190,232,802 |
| Included heap-page tracking instructions | 63,962,320,000 | 61,361,120,000 |
| Instructions after those heap fees | 43,794,746,864 | 43,829,112,802 |
| Completion rounds | 49 | 49 |
| Admission latency p50 / p95 / max | 4.8 / 11.4 / 18.6 s | 4.8 / 11.4 / 18.6 s |
| Workflows / visits / blocks | 19,200 / 594,000 / 27,600 | 19,200 / 594,000 / 27,600 |
| Physical peer calls | 2,434 | 2,434 |
| Fleet grown heap / stable capacity | 269,484,032 B / 0 B | 269,484,032 B / 0 B |

Total instructions decrease 2.38%. Page fees fall 2.601B; remaining instructions
increase 34.366M. Native collection algorithms were not changed. Do not attribute
the net result to faster tree algorithms: layout and charged-region effects
dominate this difference.

Source is `8d3eecfb7760e9ed7fe44cab7e06731116a03b4f`; Wasm SHA-256 is
`43b05e7f583ef3da099df4df96f4ec8dd18ac64ed041f6d9bd5f22150f0b89c0`.
The canonical builder pins 619 inputs. The runner verifies all outputs, unchanged
inputs through the run, seven identical JSON graphs, exact work, empty transport
tails, all 16 certified tips and 1,024 typed block samples. The audit sums 44,272
trace rows, separating replicated executions from discarded queries. Both runs
use the pinned PocketIC 16.1.0 binary `1fc9e6f5…` and identical Heavy16 settings.

[The compact receipt](native-control.json) preserves totals, identities, compiler
information and the 129.54-second host execution time. Reproduce using the
canonical `rrt/tools/build.py` and `rrt/tools/run-heavy.py` from that commit.
Reusable artifacts and full traces remain under gitignored
`rrt/tmp/stable-round1/native-control-{build,heavy16}/`.

The complete SDK native run passes 282 checks with nine ignored documentation
examples; the native RRT workspace passes 176. Those runs precede the final
stable range/split follow-up, whose own complete Collections run passes 19 tests
and two compile-fail documentation checks. These overlapping cohorts are not a
unique combined test count.
