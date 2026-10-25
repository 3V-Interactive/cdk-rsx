# Region-owned slabs: actual sixteen-canister screen

The slab selection unit `655e538f` reduces complete instructions by 19.88% from
`643736b1`, but remains **91.27% above selected Store** and uses more logical
memory. It is unselected. The [preceding region screen](typed-region-heavy16-2026-10-19.md)
records the earlier allocation/access change.

| Runtime | Complete instructions including normal tail | Primary + tail rounds | p50 / p95 / max latency |
| --- | ---: | ---: | ---: |
| Selected Store + Wire + Wake | 534,809,567,869 | 85 + 1 | 32.4 / 44.4 / 47.4 s |
| Region allocation/access `643736b1` | 1,276,731,405,427 | 224 + 0 | 54.0 / 95.4 / 99.0 s |
| Region slabs `655e538f` | 1,022,912,955,277 | 153 + 0 | 39.0 / 72.0 / 76.8 s |

Both slab placements complete exact 19,200 workflows, 594,000 visits, 202,800
attempts, 180,000 deliveries, 27,600 blocks and 360,000 frames, with zero traps.
All 1,024 canonical samples pass and all sixteen certified prefixes reach 1,724.
Offered load, budgets and limits are unchanged. The observer has 3,497 physical
calls against ordinary's 3,508; 134 round-series rows differ. Final rounds and
latencies agree, but packing is not identical. The initial derived exact-call
assertion is preserved in `typed-region-slabs-driver/comparison-first-failure.json`;
it was an analysis assertion, not a failed workload. Instructions come from the
complete returning-entry observer; ordinary throughput/latency are kept separate.

Logical Wasm growth is 1,137,704,960 bytes ordinary and 1,138,753,536 observer,
versus 1,098,907,648 for the prior region and 594,542,592 for selected Store.
Initial reservation is equal. Management inspection follows the measured work
and normal tail; these are logical lengths, not RSS. Slabs retain page capacity
until anchor retirement, so free slots can be reused without reducing this length.

All 112 regions finish Idle with `needs_collection=false`; 48 unused bootstrap
regions retain 126,336 bytes of subthreshold allocation debt (`pending=true`).
The regions have 196,784 allocated/not-fully-swept objects in aggregate
and 19,655,296 payload bytes. `allocated_objects` now means **reserved slab slot
capacity**, including free slots: 2,703,804. It is not the old header inventory or
current root reachability. These endpoints do not expose all Store retirement
backlog or prove complete floating-garbage elimination. No forced collector ticks
were appended to the measured workload.

The source combines the prior Takt access path with kernel slab commit
`bcad2040` and exact-hash constant hoisting `8a34dc11`. Region-owned nonmoving
pages coallocate local headers/payloads; occupied bitmaps skip freed slots during
sweep. FORMAT2 is incompatible and has no previous-layout reader. The kernel
passes focused 7 + 5 + 3 tests; the unchanged Engine has its prior 46-test proof.
The public API and internal Wire protocol do not change. Consumer/API cleanup
`4cc88afa` is not included. A fresh native DID and 580 unchanged inputs guard the
canonical build, which takes 342.73 host seconds separately from execution.

The [compact comparison](qualification/typed-region-slabs-heavy16-2026-10-19/comparison.json)
pins raw hashes, source, scopes and the independent accounting review
`c112ab394ca332164576ff6e597e590e486eedb616211b5364dce70fe2662d25`.
Commands and immutable artifacts remain under `rrt/tmp/perf-round8/` in
`typed-region-slabs-driver`, `typed-region-slabs-fourcans-canonical`, and
`typed-region-slabs-full-{ordinary,observer}-16`. The review passed source,
complete counters/callbacks, work, publication and debt accounting. It does not
qualify dynamic FORMAT2 KEEP/rollback or select the implementation.
