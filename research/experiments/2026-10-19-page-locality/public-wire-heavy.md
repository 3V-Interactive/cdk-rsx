# Public Wire: first full Heavy16 qualification

The ordinary public endpoint replacement uses bounded `ic-wire` 0.5.0 and the
single-pass encoder. It is merged. Internal Reactor payloads and Rechain blocks
already used Wire in the control. This comparison changes the remaining public
endpoint protocol and related SDK wrappers, with the same workload and limits.

| Metric | Combined ten control | First public Wire |
| --- | ---: | ---: |
| Finished replicated instructions | 426,824,884,238 | 422,412,084,249 |
| Included heap-page instructions | 117,049,360,000 | 114,645,280,000 |
| Primary + maintenance rounds | 69 + 2 | 68 + 2 |
| Cycles including maintenance | 1,035,131,069,160 | 1,023,099,513,645 |
| Latency p50 / p95 / max, seconds | 24.6 / 33.0 / 38.4 | 22.8 / 33.6 / 36.6 |

Total instructions fall **1.03%** beyond the ten-item batch. The result completes
19,200 workflows, 594,000 visits, 202,800 attempts, 180,000 endpoint messages,
27,600 blocks and 360,000 frames. The 1,024 typed block samples pass; all final
certified tips are 1,724, with zero traps, failed calls or unfinished tails.
Primary endpoint throughput is 4,411.76/s versus 4,347.83/s. P95 latency increases
by 0.6 seconds while median and maximum fall; this is one matched run, not a
variance estimate.

The source snapshot is `371591f8…`, Wasm `396d8865…` (4,670,955 bytes), custom
PocketIC `1fc9e6f5…`. The guarded build and workload inputs remain unchanged.
Finished replicated execution totals include heap-page fees; query/setup and
subsequent management inspection are excluded. The residual is not pure CPU
because the trace does not separately export stable-memory charges.

This artifact precedes the subsequently merged Store cache/header removals,
public protocol memory marker rename, bulk-byte DTO fixes and revised default
Wire budgets. It also predates the dynamic shared-page allocator. Do not
attribute these results to those later changes. The run uses fresh installs;
the separate app lifecycle packet qualifies typed Wire calls and KEEP upgrades.

Evidence: [matched summary](public-wire-heavy-comparison.json),
[raw run](runs/rrt-public-wire-first-complete-server-1fc9), and
[exact source/build packet](../2026-10-19-public-wire/heavy16).
