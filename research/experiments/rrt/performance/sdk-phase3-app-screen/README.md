# Phase-three SDK subset: populated application gate

The SDK subset through `218c0136` is tested in phase-three checkout `18d0ee5d`.
It adds unchanged-reference proofs and direct control refresh, without the later
Store cache reuse. The checkout differs from measured RRT source `8dc4eeae` only
by the already-qualified build cache path fix.

All **2,568 calls across 96 rows**, N=100/N=100,000 and three trials, preserve
identical actions, outcomes and inspected state. Source guards and independent
original/observed endpoint checks pass. **No measured case regresses.**

| Control | Summed whole endpoint instructions |
| --- | ---: |
| RSX native retained | −0.5382% |
| RSX stable | exactly unchanged in every case |
| Heap | exactly unchanged in every case |
| Upstream stable | exactly unchanged in every case |

Distributed retained transfer/checkout cases improve 0.625–1.180%; previews are
unchanged. Means include every call, with no no-op subtraction. This qualifies
this populated-app screen, not every possible workload or later cache changes.

The later [inline cache](../sdk-app-cache-screen/README.md) and
[boxed cache](../sdk-app-cache-screen/layout-candidate/README.md) regressions are
absent here. That isolates their introduction to the subsequent cache-reuse
candidate; it does not yet identify its allocation/access mechanism.

[Every case and memory/cycle measurement](comparison.json),
[distributed-operation tables](comparison.md), [source and raw-data receipt](receipt.json).
