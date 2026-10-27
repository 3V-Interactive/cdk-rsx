# Exact Minima graph fixture

The [shared graph guide](https://github.com/Neutrinomic/cdk-rsx/blob/931f8c8087fa15cfeab56eb2f3979f7010e3f06d/docs/graphs.md) owns application usage and storage
contracts. This fixture documents its workload and qualification commands.

This standalone wasm64 canister compares the frozen CSR/CSC reference and three
mutable graph layouts through the same labelled, weighted directed-edge contract.
One private root-attached lab owns the actual Minima descriptors and the retained
BFS cursor. The root only wires startup, restoration and the sole physical Arena.
Graph payloads use the existing exclusive whole-block authority. A transient
borrowed node buffer is rebuilt at binding and dropped before KEEP.

`oracles.mjs` reconstructs sparse, degree-skewed, dense-ish, disconnected and
cyclic graphs independently with ordinary JavaScript Maps. Labels and weights
include zero, self edges are valid, identity excludes weight, and the final vertex
is isolated. Full neighbor pages and incoming projections are checked against
that exact model. BFS answers use an independent queue oracle; weights are edge
payloads and do not change unweighted distances. Exhausted bounded progress is
inconclusive until a later call finishes.

Build with the pinned compiler and canonical builder. Each active build must own
the shared target lease described in the experiment brief. The primary artifact
has software IO counters compiled out. Build `reject-contract` and optionally
`io-counts` companions from the same frozen source. These are new artifacts and
inherit no qualification from earlier Minima fixtures.

```sh
source tools/env.sh
python3 cdk-rsx/ver1/tools/build-app.py --manifest-path bench/minima-graph/Cargo.toml \
  --out-dir /absolute/new/good --offline --locked
python3 cdk-rsx/ver1/tools/build-app.py --manifest-path bench/minima-graph/Cargo.toml \
  --out-dir /absolute/new/reject --features reject-contract --offline --locked
node --test bench/minima-graph/*.test.mjs
node bench/minima-graph/run.mjs --self-test
node bench/minima-graph/run.mjs --artifact /absolute/good \
  --reject-artifact /absolute/reject --out /absolute/new/results \
  --policy INDEPENDENT_FROZEN_GRAPH_POLICY_HEX \
  --pocket-ic /home/devbox/.local/bin/pocket-ic
```

This experiment pins PocketIC SHA-256
`360cc26cccf9d90d38070ed8d7104f4b4a2ca4e586b197af6f1cdd47e9c9fd67`.
Its owned server uses automatic ports and no viewer. The older `2e1dae35...`
measurement binary remains a distinct historical control. Session receipts retain
binary, catalog, client and subnet configuration identities. Every selected
operation warms once, then captures 32 fresh awaited physical updates by default.
Arguments `--samples`, `--vertices`, `--kinds` and `--shapes` select an explicitly
smaller scope; such a run does not qualify omitted lanes. `--all-neighbors`
checks every vertex during initial population; ordinary runs check representative
full adjacency lists plus every measured result.

Rows retain inputs, replies, complete replicated instructions and traces, heap
charges, body Counter0 intervals and cycle debits separately. Scalar and batch
lanes state the number of logical requests per call; batches use repeated common
GraphRead operations and shared synchronous workspace. They do not claim an
optimized layout-specific bulk API. Scan checksums include source, label, target
and weight in canonical neighbor order. Mixed rows retain both the mutation and
following read update, preserving their distinct physical executions.

Bounded paired profiles use the primary artifact and exact logical work. Complete
instruction/API/page ledgers must reconcile; bounded stack coverage may be partial
and is labelled as such. Observer deltas are diagnostic and are never subtracted.
The optional IO companion reports payload-provider traffic separately, excluding
allocation zeroing/growth. Native provider read ranges are not IC fee estimates.

The gate exercises populated same-artifact KEEP, a pending BFS cursor through
KEEP, unreachable isolated targets, revision invalidation, mutation and
replacement traps, exact contract rejection, and committed drop/reuse through
KEEP. All failed runs retain their partial traces and a failure record. Setup,
source sorting and validation happen outside steady windows and retain their own
scope. Live whole owner blocks, stable high-water capacity, retained heap memory
and host RSS are separate quantities.

A focused large screen uses the same artifact and all four layouts, for example
`--vertices 8192 --shapes sparse,skewed --samples 32`. Dataset construction rejects
more than 65,536 edges before admission; dense-ish stays in the smaller screen.
BFS constructor costs are captured separately from 32 bounded resume updates.
Progress rows retain terminal statuses and do not imply complete-search cost.
The frozen build endpoint keeps its 2 MiB encoded-byte limit and 65,536-edge
business limit. Its 64 MiB allocation and 1,048,576-node allowances cover native
Wire's conservative decoded-record admission. These are ceilings, with no 64 MiB
preallocation. A native test decodes all 65,536 records at maximum scalar widths;
encoded size and decoded admission are separate bounds.
Small requests allow 512 KiB of conservative decoded admission for their existing
128-change/lookup and 64-vertex limits. Replies retain a 32 KiB encoded limit,
with 1 MiB of decoded admission and 32,768 traversal nodes for up to 1,024
neighbor records. Native roundtrips check every endpoint's hard count, maximum
integer widths, optional zero/absent values and traversal statuses.

The status endpoint returns the selected graph layout's compiled `CONTRACT`. The runner
requires `--policy` from the independent frozen-source length-framed digest audit
and checks the actual guest bytes before population and after each successful
upgrade. Generated files alone are not accepted as proof of the installed policy.
The guest checks are saved explicitly in `guest-policy-checks.ndjson`.

The graph loader verifies every canonical output and matches the embedded source
archive to the original source receipts, including exact bytes and unique paths.
It recomputes the collection policy from that archived closure, so a frozen
artifact can be measured after the live checkout changes. Active host scripts
have a separate receipt and must stay unchanged throughout a run. The global SDK
live-input verifier remains unchanged.

Host endpoint arguments use Wire options, `null` or `{some: value}`. The generated
descriptor fixture tests every option-bearing endpoint and preserves both absent
values and `Some(0)`. Set `MINIMA_GRAPH_WIRE_INTERFACE` to a prepared artifact's
`.wire.json` when running those tests against a fresh build.

For a bounded large-graph performance screen, add `--screen-only --skip-profiles`
and select the exact layouts and shapes, for example
`--vertices 8192 --kinds 1,3 --shapes sparse,skewed --samples 32`.
This explicit protocol keeps population, exact measured requests/replies, BFS
constructor, 32 bounded BFS progress calls and mixed mutation/read steps. It omits
full-search completion, KEEP upgrades, rollback, growth, rejection and drop/reuse
lifecycle checks. Those require separately completed full lifecycle runs; an
empty lifecycle list in a screen result grants no lifecycle qualification.
Both sides of a screen comparison must use the same protocol and unchanged host
sources. A superseded partial full run is retained with its stop receipt and
never relabelled as a completed screen.
