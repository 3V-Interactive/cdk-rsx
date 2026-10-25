# Shape-preserving search with kind-sized Map allocations

Isolated combination on `3e3215de`: preemptive one-search insertion from
`64a273ae` plus kind-sized leaves and the general allocation-prefix API from
`24055b00`. The Arena implementation and default wrapper semantics are unchanged
from the latter. Every Map read, including the recursive insertion search, uses
a validated bounded prefix and checks its declared kind's full allocation extent
before interpreting rows. All provider loans end before structural writes.

Capacity, packed codecs, owner moves and preemptive t−1/t−1 split geometry stay
fixed. For u64 pairs, leaves reserve 504 payload bytes and branches 1,016.
Exact older allocation/image fixtures are omitted because these extents change
intentionally; their standalone research proof remains frozen separately.

Fresh native evidence belongs in
`rrt/tmp/hylix-round4-20261021/shape-leaf-map/`: full locked/offline metadata,
CLI/shared-harness preflight, codec and capacity models, owning keys/values,
wrapper/pin boundaries, short descendant rejection before decode/write,
49,152 mixed model operations, insertion/removal fault rollback and full
SDK/RRts suites. Runtime source policies bind both changed source files.
The fresh native suites passed 246 SDK checks (45 docs) and 139 RRts checks
(five docs), with no failed or ignored checks. All source guards matched, full
SDK/RRT/RRts metadata and all three CLIs passed, and 85 shared-harness relative
imports resolved. Independent source review cleared the composition. No canonical
build, IC lifecycle or workload measurement runs in this lane.
Measured component gains cannot be added to predict this combination.
