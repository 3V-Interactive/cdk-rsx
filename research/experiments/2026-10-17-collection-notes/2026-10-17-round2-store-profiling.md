# Current Store profiling: large scans, mutations and sequence reads

The current bottlenecks are different enough to need different fixes. RTree full scans repeatedly admit blocks through a small ordered cache; NodeStore mutations touch scattered allocator metadata; indexed sequence reads repeatedly fetch the same header and upper radix slots. The fresh evidence supports the queued private-descendant, allocator-locality and scoped-sequence candidates. It does not establish their performance before their ordinary benchmark gates.

Instrumentation adds **19.5–109.2%** over prepared controls in this campaign. Treat the phase costs as gross instrumented intervals, never production cost percentages. Source paths, operation counts and address order explain the targets; ordinary candidate screens establish their performance. Prepared controls remain within about −0.60% to +0.49% of the accepted baseline.

This profile is of `d8635bfe951e98561d0b25703155a030d6e7054d`, matching the accepted [005041 benchmark](../../archive/benchmarks/reports/bench-2026-10-17-005041.md). It does not reuse attribution from the older `acbb2d7` profile. The [raw results](../../archive/artifacts/2026-10-17-round2/profile/results.json) contain 117 verified samples, 39 workload/mode groups and three exact instruction repeats. Full RTree scans and 32-entry removals have phase attribution only; bounded companion operations have ordered access traces.

## RTree: redundant admission is a concrete target

At 100,000 records, scanning the complete tree in pages of up to 256 results and 128 node loads takes 391 page calls and 38,922 actual node loads. Both placements produce the same admission counts:

| Operation | Node loads | Block-cache lookups | Hits | Misses | Evictions |
|---|---:|---:|---:|---:|---:|
| Full paged scan | 38,922 | 38,923 | 951 | 37,972 | 37,844 |
| Point hit | 52 | 53 | 23 | 30 | 0 |
| One-node page | 1 | 2 | 0 | 2 | 0 |

The extra lookup belongs to the owning module field. The full scan also performs 37,972 live-allocation authority checks and 38,922 node decodes. Its cache evicts the smallest key with `pop_first`; this is not LRU. DFS reloads suspended parents, while a cache of 128 admitted blocks quickly churns during the full walk.

In the **gross instrumented** full scan, cache-miss exclusive work is about 193 million instructions, eviction 119 million and lookup 57–58 million. Copied backend reads account for 47 million retained / 57 million stable instructions in the same instrumented operation; retained lends add another 29 million exclusive instructions. These lend intervals exclude their nested decoder phases. These numbers are not ordinary execution shares: inserting the many phase spans raises full-scan cost substantially, as the control table below shows. The stronger evidence is the repeated admission, eviction and decode counts, coupled with the actual ordinary candidate comparisons.

The [RTree descendant-access candidate](../2026-10-17-round2-rtree/README.md) targets this repeated admission while retaining checks at roots, decoded cursors and revision boundaries. The [four-inline-entry cache candidate](../2026-10-17-round2-cache/README.md) must be assessed separately: avoiding cache allocation and changing which entries survive are distinct effects. Smaller inlined read helpers reduce per-admission work but do not remove tens of thousands of admissions. Node decode and rectangle traversal remain collection-level work after these Store improvements.

## NodeStore: allocator locality, then mutation work

A 32-entry removal at 100,000 records performs 62 rebalances, 340 complete node decodes, 93 direct branch-save passes, 93 frees and 1,491 backend writes. It has only two block-cache misses and 62 hits. This workload therefore does not have the RTree scan's cache-miss problem. The map algorithm still does considerable mutation work, but scattered bookkeeping is also visible in the single-remove trace.

Both placements show four small writes with an additional 160,000 instructions relative to warm writes of the same width:

| Current logical offset | Bytes | Meaning | Retained event/cost | Stable event/cost |
|---:|---:|---|---:|---:|
| 1,101,876 | 1 | Buddy state | 46 / 161,078 | 45 / 160,999 |
| 10,228,768 | 8 | Previous pointer of old free-list head | 50 / 161,085 | 49 / 161,006 |
| 10,350,112 | 8 | Previous pointer of another old free-list head | 82 / 161,085 | 81 / 161,006 |
| 5,317,152 | 8 | Previous pointer of next resource-list allocation | 103 / 161,085 | 102 / 161,006 |

These are zero-based ordered events in the bounded `remove-single` trace. Each target region has no earlier observed backend access. The same-width warm event costs are 1,078/1,085 retained and 999/1,006 stable; the exact 160,000 delta is consistent with the pinned IC tracking model's first access plus first write of a 64 KiB region. This is corroborated interpretation, not an exposed replica per-event counter. The stable live-start bit at offset 2,957 costs 80,999 because its region was already mapped by the earlier overlapping header/payload read. The older profile's five expensive-write explanation does not describe this baseline.

The [side-predecessor candidate](../2026-10-17-round2-allocator/README.md) relocates these four writes; it does not remove them. Its source layout maps the buddy write to 1,314,356 and resource-list predecessor to 1,345,280, sharing logical region 20. The two free-list predecessors move to 1,662,608 and 1,666,400, sharing region 25. The predecessor read for the current block also moves into region 20. Thus four distinct old regions can become two for this exact case. That is a precise geometry hypothesis, not a measured candidate saving; extra capacity, other workload locality and remaining forward-link writes still require the ordinary gate.

The single insertion performs two group allocations, two leaf repacks and one direct branch save. Its trace also contains a cold remote predecessor write. Allocation locality can therefore affect insertion as well as removal; removal-only measurements cannot establish the overall tradeoff.

## Sequence: repeated reads are visible before algorithm changes

The stable Deque's 32 distributed reads perform 32 sequence-header reads, 152 nested radix-lookup calls and 159 backend-read spans inside the operation. The ordered trace includes 160 reads across the complete endpoint. The same 56-byte header at offset 25,152 is read 32 times. Four upper radix slots at 189,448, 189,456, 189,464 and 189,472 are read 5, 10, 10 and 5 times respectively.

Nine stable reads cost about 81,000 instructions each. Every one overlaps an earlier observed 4 KiB page: first the module header/payload pair at 25,600/25,664, then eight pairs of small same-page accesses. This matches the IC stable-read rule in which an already-accessed source page can select the native-copy path and incur a newly mapped 64 KiB source region. A first slice read and a later read from the same page need not have the same cost. The trace cannot reconstruct all preceding stack, SDK and scratch accesses.

The [scoped sequence candidate](../2026-10-17-round2-sequence/README.md) directly targets repeated header and upper-radix reads. A cached header removes repeated work; reading/caching radix windows also changes access order. Neither fact proves that all nine expensive reads disappear. Measure the resulting ordinary calls, including stable memory and initialization costs.

## Perturbation and provenance

All values below are complete endpoint-body instructions. The experiment's ordinary endpoint is the same operation without profiler preparation, in a control artifact that still reserves the fixed profiler buffers. The accepted production benchmark remains the performance reference. Full [paired costs](../../archive/artifacts/2026-10-17-round2/profile/report/paired-costs.csv) include the bounded companion cases.

| Workload, 100k records | Accepted ordinary | Experiment ordinary | Prepared control | Instrumented | Increase over prepared control |
|---|---:|---:|---:|---:|---:|
| RTree retained full scan | 462,714,413 | 462,628,399 | 462,633,280 | 967,822,126 | 109.2% |
| RTree stable full scan | 489,241,614 | 489,155,600 | 487,297,045 | 880,975,311 | 80.8% |
| NodeStore retained remove32 | 25,136,485 | 25,132,149 | 25,124,621 | 33,417,136 | 33.0% |
| NodeStore stable remove32 | 23,803,037 | 23,798,701 | 23,790,720 | 32,034,655 | 34.7% |
| NodeStore retained insert | 856,512 | 856,317 | 855,808 | 1,083,020 | 26.5% |
| NodeStore stable insert | 954,516 | 954,321 | 955,438 | 1,181,315 | 23.6% |
| Deque stable get32 | 913,262 | 913,257 | 914,445 | 1,448,480 | 58.4% |

The phase ledgers reconcile exactly: exclusive operation totals equal the single Operation inclusive interval, and whole-body exclusive totals equal EndpointBody. There are no overflowed stacks, unfinished spans or dropped trace events. The [trace-only footprint CSV](../../archive/artifacts/2026-10-17-round2/profile/report/observed-footprints.csv) excludes calls with tracing disabled; missing observations are not zero touched pages. Lend events include their callback and requested ranges can exceed actual dereferences. Event intervals overlap and must not be summed as exclusive costs.

The [final source manifest](../../archive/artifacts/2026-10-17-round2/profile/source-manifest.json) and source archive cover 225 inputs. All 106 unique local compiler dependencies in ten Wasm dep-info files belong to that freeze, as recorded in the [compiler-closure audit](../../archive/artifacts/2026-10-17-round2/profile/report/compiler-closure.json). Reversing instrumentation recovers the committed baseline exactly. Independent source review covered collector reentrancy, allocator hooks, lending callbacks, mode gating and independent benchmark oracles. The old collector bug is absent: snapshot arrays leave global phase state before output allocation.

[Execution receipts](../../archive/artifacts/2026-10-17-round2/profile/execution.json) pin the ten executed Wasms, runner and PocketIC 16.0.0 server, and verify unchanged inputs plus owned-process/temp cleanup. All 117 requests and outputs and 234 before/after memory snapshots match the corresponding accepted baseline cases. The separately hashed [post-run helper](../../archive/artifacts/2026-10-17-round2/profile/report/provenance.json) produces presentation tables without changing any measured input. No profiler code is part of a production artifact or performance candidate.
