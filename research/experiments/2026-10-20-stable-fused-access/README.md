# Fused stable Arena read experiment

The isolated candidate reduces complete Heavy16 instructions by **3.5867%**, but
has mixed latency and is **not selected standalone**. The next authorized screen
combines this change with the separately qualified CellLoan inline experiment;
their savings must be measured together, not added.

Runtime source is frozen at `4c7e9c210b48264bb9c3337a21fb7006f9898d52`, based on
dense control `259047365d51268f2a37f70466d904b6f6638d48`. Only Arena production code
changes. An active `read_with` whose header and requested range fit one segment
uses one initialized pinned visit for header validation and the payload callback.
The existing decoder and shared logical-range check retain address, generation,
liveness, class and capacity validation. Crossing and inactive accesses retain
their normal checked path. WorkingSet, writes, Plain, collection algorithms,
context/provider borrows, memory layouts and public interfaces are unchanged.

The ordinary artifact is
`72bcbc25d107379aa71c017ae6cf15e55ffcdf3555e11fcd4e2022c258ea3dcd`.
Its manifest records a dirty `25904736` snapshot: all 596 archived build inputs
match the runtime source committed at `4c7e9c21`. It was not rebuilt from that
clean commit. The later whitepaper edit is outside its source closure. Canonical
build guards and full ordinary public Wire equality pass. Host clients and the
PocketIC `1fc9e6f5` binary remain pinned. Source and host hashes stay unchanged
through both runs.

| Complete ordinary workload | Dense control | Fused candidate |
|---|---:|---:|
| Small instructions | 2,004,780,470 | 1,947,104,297 |
| Small rounds | 13 | 13 |
| Small heap page instructions | 462,880,000 | 462,880,000 |
| Heavy16 instructions | 653,114,199,925 | 629,688,851,502 |
| Heavy16 rounds | 105 | 105 |
| Heavy16 admission p50/p95/max, seconds | 43.8/55.2/58.2 | 46.8/55.8/57.6 |
| Heavy16 receipt p50/p95/max, seconds | 45.0/56.4/58.8 | 48.6/56.4/59.4 |
| Heavy16 heap page instructions | 72,279,600,000 | 72,078,160,000 |
| Heavy16 physical calls | 3,218 | 3,173 |
| Heavy16 fleet grown heap, bytes | 269,484,032 | 269,484,032 |
| Heavy16 fleet grown stable, bytes | 295,043,072 | 292,814,848 |

Both full runs complete 19,200 workflows, 594,000 visits, 202,800 attempts,
180,000 endpoints, 360,000 frames and 27,600 blocks. Each verifies 1,024 sampled
canonical blocks and seven unchanged graphs. Rejections, traps, reoffers and
maintenance tail are zero. Small work and admission latency match exactly.
Canonical build time is 127.708 seconds; full benchmark host time is 177.235
seconds, separate from its 63 simulated seconds.

The stable package passes 57 native tests including four compile-fail doctests,
using the pinned compiler, locked offline metadata and content freshness. New
checks cover one cache lookup per same-segment visitor, malformed headers,
logical bounds, empty reads, stale reuse, exact/crossing boundaries, nested
pinning and callback/fill failure or unwind. The existing provider RefCell borrow
still rejects mutable reentrancy. Independent source and IC small reviews pass.
The independent full audit also verifies all 596 archived/current inputs, 18
outputs, 20 host inputs and 47,143 raw rows, including page-fee equations and
complete function/work totals. The maximum whole reactor turn is 508,674,752
instructions, including finalization beyond the cooperative 500M threshold.
No standalone lifecycle or retained RRT full run was performed: parent steering
defers those promotion gates to the combined artifact.

The change removes duplicate cache/pin/header-copy work, not repeated physical
stable mapping charges. The small run keeps heap charges identical. Heavy16 also
changes scheduler grouping and call count, so its small page-fee delta is not
evidence of avoided physical header reads.

Exact commands, source/build identities, source and native receipts, canonical
artifacts, raw traces, audits and hash-pinned comparison data are under
[`rrt/tmp/stable-round5/fused-access/`](../../../rrt/tmp/stable-round5/fused-access),
especially `summary.json`. The unchanged small helper requires its fresh output
under [`stable5-fused-access-small`](../../../rrt/tmp/stable-round4/stable5-fused-access-small).
No runtime source changed after the artifact snapshot.
