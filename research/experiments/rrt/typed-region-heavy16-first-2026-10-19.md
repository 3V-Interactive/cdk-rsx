# First integrated typed-region heavy16 result

Do not select the first integrated region implementation for main. It completes
the matched workload correctly but costs 3.15 times the selected RRT control.
This is an actual IC workload result, not an inference from the earlier native
scalar screen.

| Complete workload | Selected RRT | Region `51756ba9` |
| --- | ---: | ---: |
| Primary complete-entry instructions | 534,798,757,204 | 1,686,605,790,584 |
| Instructions including measured publication/maintenance tail | 534,809,567,869 | 1,686,605,790,584 |
| Primary rounds | 85 | 270 |
| Additional tail rounds | 1 | 0 |
| Endpoint deliveries / simulated second | 3,529.41 | 1,111.11 |
| Blocks / simulated second | 541.18 | 170.37 |
| Completion latency p50 / p95 / maximum | 32.4 / 44.4 / 47.4 s | 79.8 / 132.0 / 138.0 s |

Both arms use the [matched sixteen-canister workload and limits](heavy16-controls-2026-10-19.md).
The candidate finishes all 19,200 workflows, 594,000 visits, 202,800 attempts,
180,000 endpoint deliveries and 27,600 blocks, with zero traps. Its ordinary and
observer runs have the same 270-round placement. All final certified tips are
1,724, canonical samples pass, and normal region maintenance is drained before
the reported boundary. Physical peer batches increase to 5,797 as processing
and batch formation change under the same budgets.

The cost is concentrated in `reactor_turn`: 1,496,530,693,287 instructions over
2,993 entries. Admission costs 126,872,641,750 over 18,000 entries. These are
complete entry costs and do not isolate allocation or collection; those remain
profiling questions.

The region telemetry reveals an important separate memory cost. Across sixteen
canisters and seven engines each, the final inventory has 2,701,728 object-header
slots and 196,784 live objects. Live **payload** is 19,655,296 bytes. At 184 bytes
per header, the header inventory alone is 497,117,952 bytes, before payload,
allocator, page and Store overhead. One canister's Fanout engine has 158,889
header slots versus 9,010 live objects and 931,248 live payload bytes. Do not
present payload bytes as the complete retained footprint.

All engines report `needs_collection=false`. Only the unused Local/Parallel/
Sequence engines retain below-threshold lazy allocation debt: fleet-wide 576
objects / 130,944 bytes. No forced full collector was added to the benchmark.
The fleet's administrative post-tail Wasm memory capacity is 18,323,865,600
bytes versus 17,829,986,304 for the control. These capacities include the existing
heap address reservation and are not resident/touched-memory measurements.

The canonical build passed with 580 unchanged guarded inputs and a fresh native
interface. Independent artifact review verifies that all 5,343 original defined
Wasm function bodies remain byte-exact prefixes in the 5,359-body observer;
callback element redirection is deliberate. Existing 45 engine behavior tests
and focused region correctness tests pass. Dynamic region IC KEEP/rollback
qualification is still being prepared; the older fixed-size prototype's proof
does not qualify this representation.

Next changes are isolated experiments, not selected improvements:

- Combine fixed allocation/replacement metadata writes into short direct backing
  loans, preserving foreign-reference and allocator boundaries (`d21de28b`).
- Combine callback-free execution/node staging and fresh post-callback lookup
  within fewer region access sessions.
- Investigate region-owned slabs: Store allocates coarse extents, while local
  objects claim and reuse slots without per-object Store allocator publication.
  Co-locate headers and fixed payloads, preserve stale-handle generations and
  bounded collector continuation, and make unused-capacity costs explicit.

The actual heavy16 result will select these changes. Neither removing ownership
counts in source nor improving an isolated operation proves an application win.

Evidence: ignored `rrt/tmp/perf-round8/typed-region-full-{ordinary,observer}-16/`,
with launch/process receipts, raw result, logs and per-engine tail telemetry.
Observer raw JSON SHA-256:
`03ccf88195a9df1eeb65ca89fcf51ea8688e18dc441e9a7525c8a967e9fd0cb6`.
Canonical build: `rrt/tmp/perf-round8/typed-region-fourcans-canonical/`.
Independent artifact review: `rrt/tmp/perf-round8/typed-region-independent-artifact-review.json`.
