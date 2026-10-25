# Experimental typed regions: actual sixteen-canister screen

The combined allocation/access change cuts complete instructions by **24.30%**
from the first dynamic-region implementation. It still costs **2.3873×** the
selected Store runtime and remains unselected. This is the unchanged heavy
workload with normal Reactor maintenance included, not a collection microbenchmark.

| Runtime | Complete instructions, including normal tail | Primary + tail rounds | p50 / p95 / max latency |
| --- | ---: | ---: | ---: |
| Selected Wire + cached Wake | 534,809,567,869 | 85 + 1 | 32.4 / 44.4 / 47.4 s |
| First dynamic region `51756ba9` | 1,686,605,790,584 | 270 + 0 | 79.8 / 132.0 / 138.0 s |
| Allocation + access `643736b1` | 1,276,731,405,427 | 224 + 0 | 54.0 / 95.4 / 99.0 s |

Each ordinary/complete-entry-observer pair has identical work, placement rounds
and latency. All six runs finish 19,200 workflows, 594,000 visits, 202,800 attempts,
180,000 endpoint deliveries, 27,600 blocks and 360,000 frames, with zero traps.
Every run verifies 1,024 canonical block samples. The measured publication tail
finishes every canister at certified block 1,724. Global offered load remains
1,000 roots/s for thirty 600 ms rounds, with the original budgets and limits.

`643736b1` combines kernel metadata batching from `d21de28b` and callback-free
Takt head access from `9dab3e1a`; this is the selection unit. Kernel/value/
collection gates pass 7 + 5 + 3 tests. The 46 Engine tests include callback
querying and same-engine growth. Its initial new-test failure was the correct
64-execution admission limit; `d3726116` raises only that fixture's limits to
128. No runtime admission or callback policy was relaxed. Neither constant
hoisting nor the later slab layout is in these artifacts.

The combined run retains 196,784 allocated/not-fully-swept local objects and
19,655,296 payload bytes, with a retained inventory of 2,701,449 object headers.
All 112 engine regions are Idle and report `needs_collection=false`. Forty-eight
unused bootstrap regions still report subthreshold allocation debt (`pending=true`),
so this is a pressure-policy stop, not a claim that all possible garbage is gone.
`live_bytes` excludes headers, foreign lists and pool slack. Logical Wasm growth
across sixteen canisters is 1,098,907,648 bytes, versus 1,088,421,888 for the first
region and 594,542,592 for selected Store, from the same initial reservation.
Management memory inspection follows both measured intervals; these are logical
lengths, not RSS. Store retirement backlog is not exposed by the region query.

The combined complete-entry total includes 1,113,463,315,466 instructions in
`reactor_turn`, 108,177,197,018 in public `start`, and 30,951,489,370 in
`reactor_receive`. These entries are not an isolated storage attribution. A
separate source-profile sibling will measure a few complete region boundaries;
it is not part of this performance comparison. Dynamic-region KEEP, rollback,
general safe app publication, generational tracing and stable paging are not
established by this heavy-load screen. Internal Wire bytes, exact retries and
workflow behavior stay unchanged; no legacy layout or protocol reader is added.

The [compact comparison](qualification/typed-region-heavy16-2026-10-19/comparison.json)
pins the six raw files and records exact placement, debt and memory scopes.
Builds used pinned checksum/content freshness, complete locked offline metadata,
fresh native Candid and 580 unchanged source inputs. The combined canonical build
took 409.56 host seconds, separately from benchmark execution. Commands, canonical
receipts and immutable raw data remain under `rrt/tmp/perf-round8/`:
`typed-region-batched-driver`, `typed-region-batched-fourcans-canonical`, and
`typed-region-batched-full-{ordinary,observer}-16`. No unchanged control was rebuilt.

Independent source/artifact/counter/callback and tail accounting also passes.
The [read-only audit receipt](../tmp/perf-round8/typed-region-batched-heavy16-independent-review.json)
is pinned as SHA-256 `cf92590b0be22dd0b2aef5ee8aaac4743d82b4249d5dc7f8cbee2d549c7068f7`;
it confirms the regression and the debt/memory scope, not adoption.
