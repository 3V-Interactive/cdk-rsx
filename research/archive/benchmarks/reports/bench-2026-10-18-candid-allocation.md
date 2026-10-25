# Runtime allocation locality — 2026-10-18

The selected SDK change directs ordinary Candid transport allocations into a reusable 32 KiB area within the existing runtime heap. It preserves Candid, its validation, the persistent Store layout and ordinary allocation lifetimes. Allocations that do not fit fall back to general memory. No per-message arena reset or application annotation is introduced.

## Complete endpoint instructions at 100k

Each canister contains 100,000 accounts, 100,000 stock records and 10,000 receipts populated in earlier committed calls. These rows average **1,024 distinct calls** per operation, including every call. One untimed no-op precedes each sequence; no diagnostic calls interrupt it. There is one long-run trial. These are metered instructions through the generated endpoint, not cycle prices or body-only counters.

| Operation | Storage | Before/call | After/call | Change |
|---|---|---:|---:|---:|
| Transfer | RSX retained | 1,784,364 | 1,785,151 | +0.04% |
| Transfer | RSX stable | 2,278,757 | 2,293,612 | +0.65% |
| Transfer | Ordinary heap | 8,639,190 | 1,720,667 | -80.08% |
| Transfer | Upstream stable | 2,297,946 | 2,297,946 | +0.00% |
| Three-item checkout | RSX retained | 2,376,846 | 2,378,555 | +0.07% |
| Three-item checkout | RSX stable | 3,195,907 | 3,214,895 | +0.59% |
| Three-item checkout | Ordinary heap | 8,963,961 | 2,552,195 | -71.53% |
| Three-item checkout | Upstream stable | 3,413,634 | 3,413,634 | +0.00% |
| Preview | RSX retained | 1,672,883 | 1,675,803 | +0.17% |
| Preview | RSX stable | 838,398 | 853,736 | +1.83% |
| Preview | Ordinary heap | 7,211,185 | 2,196,553 | -69.54% |
| Preview | Upstream stable | 2,684,007 | 2,684,007 | +0.00% |

RSX uses wasm64; the unchanged upstream control uses wasm32. Every matched before/after pair keeps its target, public API, values and operation trace. The instrumentation adds a small fixed wrapper-observer cost and excludes scheduler-only accounting. No no-op subtraction or cycle-to-instruction conversion is applied.

## What changed, and what the experiments establish

The earlier historical wasm32 [phase profile](bench-2026-10-18-candid-cost.md) located most ordinary-heap endpoint costs inside Candid construction/destruction, including allocation and memory-tracking charges. The request/reply sizes are small; the maps are never serialized through Candid. The new wasm64 experiments measure complete endpoints and do not establish a new decode/encode percentage.

Changing only the general allocator to prefer its terminal free extent reduced heap endpoint costs substantially, establishing allocator policy as a major cost driver. That policy was **rejected**: retained calls became slower, and a matched 10,000-call native allocation model reduced the largest free extent from 8.29 MB to 0.43 MB despite similar total free space. Nearby-reuse variants still lost headroom.

A separate 256 KiB codec area also improved heap calls, but added roughly 160–179k instructions to durable-control calls. The selected 32 KiB area shares the first 64 KiB runtime region with the beginning of general memory and removes most of that penalty. This is consistent with better memory-region locality; these counters do not identify exact faults or separate every allocator instruction from memory-tracking charges.

The general heap gives up exactly 32 KiB of contiguous capacity. Total runtime capacity and the retained-arena boundary stay unchanged. Pointer-origin free/realloc preserves escaped allocations and values held across asynchronous suspension. The header-cache implementation merged in earlier research is still isolated from SDK dependencies: all these controls use the same registry Candid implementation. See the [dependency audit](../../../experiments/2026-10-18-candid-allocation/cache-location.md).

## Qualification and evidence

The standard application matrix covers 100, 10,000 and 100,000 sizes, all four controls, three trials and the original cases including 32-call distributed traces. Each full variant executes 3,852 business calls in 432 observer intervals. Across the 144 matched baseline/selected rows, outcomes and inspected state agree. The largest complete-endpoint increase is +1.79%; all post-population IC memory capacities match. Capacities do not measure allocator fragmentation or temporary peaks.

The long baseline and selected variant each execute 12,288 business calls. All actions, replies and affected state match, as do the original 32-action prefixes. Source, binary and PocketIC hashes are frozen before and after. The independent IC review recomputes counter deltas and comparisons.

- [Complete benchmark packet and reproduction instructions](../../../experiments/2026-10-18-candid-allocation/bench/README.md).
- [All standard comparison rows](../../../experiments/2026-10-18-candid-allocation/bench/codec32-comparison/comparison.json) and [long-run rows](../../../experiments/2026-10-18-candid-allocation/bench/long-comparison/comparison.json).
- [Rejected allocator policies](../../../experiments/2026-10-18-candid-allocation/allocator-locality.md).
- [Independent IC review](../../../experiments/2026-10-18-candid-allocation/ic-review.md).
- [Runtime memory guide and limits](../../../../docs/runtime-memory.md).

The [native/static check](../../../experiments/2026-10-18-candid-allocation/native-check.json) passes 1,513 Rust test executions across 275 groups, with zero failures and three ignored cases; repeated feature configurations count separately. Authoring, build tooling, codec contracts and actual wasm64 compile probes also pass.

The [actual IC lifetime qualification](../../../experiments/2026-10-18-candid-allocation/codec-lifecycle.md) passes with two freshly built, different V1/V2 binaries. It holds a decoded compact allocation across await while other calls exhaust the compact area, checks query discard and traps both inside and after allocation scopes, grows into general memory, verifies free/reuse, and performs KEEP with root preservation and transient reset.

The [broad collection gate](../../../experiments/2026-10-18-candid-allocation/api-qualification/README.md) covers all thirteen encoded families in retained and stable placements at size 100: **1,024 cases and 1,026 measured update messages per variant**, one trial. All outcomes, original/observer identity checks and reported memory counters match. Summed complete-endpoint instructions rise from 1,256,125,948 to 1,259,408,203 (**+0.2613%**); this is the sum of that catalog, not an application-weighted average. There are 933 small increases, five above 1%, two above 2%, and none above 5%. The largest is stable RadixMap's 32-entry new-insert batch, 2,434,938 to 2,490,034 (**+2.2627%**). The fixed 32 KiB general-capacity cost remains even though IC memory counters match. This small collection regression is accepted alongside the measured application gains; it is not a claim that every operation improves.
