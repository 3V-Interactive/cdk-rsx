# Native Nyxus useful graph work

The [shared graph guide](https://github.com/Neutrinomic/cdk-rsx/blob/4af0ec83b12d107dfc9ac77462767faf2fe83959/docs/graphs.md) owns application usage and API
scope. This fixture documents its workload and qualification commands.

This standalone wasm64 fixture owns a `NyxusGraph` in a private lab memory beneath
one generated actor root. Root code handles attachment and restoration; graph
behavior remains in the owning service. The collection uses native Nyxus
allocations, without a stable-memory provider, encoded retained values, or
per-entry Store objects. Its explicit graph contract and complete physical
certificate participate in KEEP admission.

Three deterministic shapes contain 10,000 logical vertices and 100,000 exact
directed labelled edges: regular sparse neighborhoods, sixteen broad hubs with
sparse background, and a deep narrow dependency path with ten labelled edges per
step. Population commits in earlier calls. Work endpoints perform 64 candidate
intersections, eight bounded k-hop impact searches (one complete deep path), 128
overlapping neighborhood reductions, and 1,024 sequential mutations followed by
32 neighborhood reductions. Repeated edge identities retain all intermediate
previous-value and revision semantics. Input generation, sorting, frontier and
visited preparation, reverse maintenance, reply checksums and cleanup count in
complete IC costs.

The independent JavaScript oracle uses ordinary Maps and a queue. Every measured
result's exact counts, labelled/weighted checksum, work, prior-value checksum and
revision must match it. These count/checksum reductions are benchmark diagnostics,
implemented by this fixture's [diagnostics module](src/diagnostics.rs) over the
SDK's public adjacency API. They do not provide ID-returning intersection,
traversal, top-K or path APIs. Native `neighbors`
returns actual sorted edge/vertex IDs. Native tests compare every retained edge
and reverse list against an independent std model. Wire options use `null` and `{some:value}`;
the actual paginated endpoint exercises None and Some(0), preserving zero. Its
explicit validation page maximum is 128 edges, inside the bounded Wire reply
node/allocation budgets.

The fixture owns the `GraphDiagnostics` extension, `Reduction` and
`TraversalScratch`, including their native oracle tests. Intersection budgets
count consumed comparisons; candidate budgets apply to each candidate. Neighbor
reductions use one shared edge budget. Impact is unweighted BFS through the
requested hop range, including its source, with edge and discovered-vertex limits.
Exhaustion returns `complete=false`, which is inconclusive. Each call finishes
synchronously and saves no resumable position.

Impact scratch uses an exact dense-ID bitset and current/next level frontiers.
Backing is reused between searches within a synchronous caller scope, and every
search resets membership. `capacity_bytes` counts bitset/frontier element backing,
excluding container headers, allocator overhead and other caller temporaries.
Historical baseline scratch reports were queue-only and excluded visited B-tree
nodes; they are explicitly partial. The IC's observed heap regions remain a
separate complete-execution metric.

Build primary and `reject-contract` companions through the pinned canonical
builder, offline and locked, while holding the agreed shared target lease.

```sh
source tools/env.sh
python3 cdk-rsx/ver1/tools/build-app.py --manifest-path bench/nyxus-graph/Cargo.toml \
  --out-dir /absolute/new/primary --offline --locked
python3 cdk-rsx/ver1/tools/build-app.py --manifest-path bench/nyxus-graph/Cargo.toml \
  --out-dir /absolute/new/reject --features reject-contract --offline --locked
node --test bench/nyxus-graph/oracles.test.mjs bench/minima-graph/artifacts.test.mjs
node bench/nyxus-graph/run.mjs --artifact /absolute/primary \
  --reject-artifact /absolute/reject \
  --out /absolute/new/results --samples 8 --vertices 10000 \
  --pocket-ic /qualified/frozen/path/pocket-ic
```

The runner owns a new auto-port PocketIC server and no viewer. The
[measurement helper](../minima-graph/measurement.mjs) pins the binary and records
its exact identity with each run.
It warms each lane once before consecutive measured calls and preserves raw
execution traces, exact complete instructions, heap access/dirty regions, body
Counter0, cycle debits, source receipts and memory snapshots separately. No no-op
subtraction is used. Scratch byte fields estimate reported backing and do not
claim allocator overhead or live canister allocation. Grown Wasm capacity and
IC status memory are distinct from live graph payload and native host RSS.

Lifecycle checks cover populated same-artifact KEEP, edge and allocator mutation
trap rollback, drop/replacement trap rollback, graph contract rejection before
opening retained pointers, and append-only vertex-domain growth. The bounded
impact API owns no resumable state, so the fixture makes no pending-cursor KEEP
claim. Benchmark records qualify only their exact source/artifact identities.

The loader verifies every canonical output and matches the embedded source
archive to its original receipts, including exact bytes and unique paths. Active
host sources have a separate receipt and must stay unchanged throughout a run.
The guest's fixed `GRAPH_POLICY` is recorded in the populated graph status as a
diagnostic identity. The wrong-contract KEEP companion exercises root catalog
admission before retained state opens.
