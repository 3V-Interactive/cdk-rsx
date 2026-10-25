# Computation simplification batch

The user requested ten concrete removals before the next combined test round.
This changes the experiment cadence: finish measurements already running, edit
the batch, then run correctness, lifecycle and matched workload qualification.
The combined batch is selected for Heavy16. The broader SDK tradeoff is recorded below; the user explicitly prioritizes the measured Heavy16 gain.

| # | Target | Work removed |
| --- | --- | --- |
| 1 | Runtime allocator | Separate codec/general allocation engines, duplicate extent lookup/publication and unnecessarily segregated medium allocations. |
| 2 | Generated native writers | Overlapping whole-record clears and out-of-line lower/lift staging; active children initialize their complete slots once. |
| 3 | Immutable ValueSlot | Clearing a buffer before overwriting it, and clearing a destination before copying its already initialized bytes. |
| 4 | Takt task input | A second persisted copy of the node's immutable input, including its conversion and owning references. |
| 5 | Takt parallel join | Intermediate lifted outcome vectors and lifting successful payloads before discovering a failed child. |
| 6 | Reactor reply routing | Materializing saved route strings/byte vectors solely to compare short routes. |
| 7 | Store graph mutation | Repeated admission/decoding of the same current descriptors and full-descriptor publication for small field changes. |
| 8 | Store graph traversal | Heap-allocated ancestor paths; traversal needs only the current parent, grandparent and leaf. |
| 9 | Resource discovery | General resource-kind index and same-kind links maintained for every resource, although production discovery only needs the protected root anchor. |
| 10 | Native root access | Copied native root payload caches and forced refreshes after arena mutations; use bounded current-region loans. |

Root composition, private module access, explicit checked upgrades, ordinary
allocation lifetimes and actual workload behavior remain the product goals.
Internal representations and incidental prototype guarantees may change. No
old-format reader, alternative allocator backend or compatibility path is part
of this batch. Large reducer/business-map performance is outside Heavy16's
scalar-reducer coverage and must not be inferred from that workload alone.

Initial separate measurements establish leads, not additive predicted savings:
native writers lowered Heavy16 instructions by 2.38%; graph mutation lowered
instructions by 1.84% but worsened completion rounds. The first adaptive unified
allocator still regressed ordinary heap application instructions by 10.85%, so
it requires further simplification. Final selection uses the combined result.

The separately requested bounded Wire public-interface replacement is merged.
It replaces the application
protocol without a Candid fallback. IC-defined management protocols are an
external interoperability boundary and require separate treatment.

## Combined qualification and selection

All runs use the same input and completion checks. Finished replicated execution
instructions include the reported heap-page fees; the residual is not labeled
pure computation because stable-memory charges are not separately exported.

| Metric | Unchanged control | Combined ten |
| --- | ---: | ---: |
| Finished replicated instructions | 528,369,814,312 | 426,824,884,238 |
| Included heap-page instructions | 131,531,120,000 | 117,049,360,000 |
| Primary + maintenance rounds | 84 + 2 | 69 + 2 |
| Latency p50 / p95 / max, seconds | 31.8 / 43.8 / 47.4 | 24.6 / 33.0 / 38.4 |
| Cycles, including maintenance | 1,244,164,617,519 | 1,035,131,069,160 |
| Delivered endpoint messages / primary second | 3,571.43 | 4,347.83 |

This is a **19.22% instruction reduction**. Both complete 19,200 workflows,
594,000 visits, 202,800 attempts, 180,000 endpoint messages, 27,600 blocks and
360,000 transport frames. The 1,024 sampled block checks pass, all final tips
are 1,724, and traps, delivery failures and unfinished tails are zero. Independent
raw-trace review checks all 16 hashes, sequence ordering, prefix closure, dirty
pages as a subset of accessed pages, and 80,000 × (accessed + dirty) accounting.

Combined native qualification passes 887 SDK/Store/collection/platform tests
across 124 targets and 141 RRT tests across 17 targets. Obsolete assertions
about deleted payload caches, kind indexes and 240-byte descriptors were updated
to the new representation; ownership and lifetime checks remain. The actual
Wasm allocation/async/trap/query/changed-binary KEEP lifecycle suite passes all
65 cases. The pinned lifecycle server is PocketIC 16.0.0; Heavy16 and the matched
SDK performance screen use the independently calibrated 16.1.0 binary `1fc9e6f5…`.

The separate populated SDK screen passes all behavioral checks across 96
intervals and 856 measured updates, but has these summed instruction changes:

| Application backing | Change |
| --- | ---: |
| Ordinary Rust heap | +14.78% |
| RSX native retained | +1.80% |
| RSX stable | +2.34% |
| Unchanged upstream stable | 0.00% |

The user explicitly accepted the Heavy16 improvement despite this tradeoff.
Do not describe this as a universal SDK speedup or a failed selection. Trace the
heap regression and improve allocation placement next. A dynamic shared 64 KiB
page provider replacing the fixed 1 GiB runtime partition is now requested; it
is follow-up work, not part of these measured artifacts. Public Wire conversion
is measured separately in [its report](public-wire-heavy.md).

Evidence: `runs/rrt-simplification-ten-combined-server-1fc9/`,
`simplification-ten-trace-summary.json`, and `combined-ten-qualification/`.
