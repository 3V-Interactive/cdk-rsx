# Native Nyxus useful graph work

The [shared graph guide](https://github.com/Neutrinomic/cdk-rsx/blob/33f54b62b46a6693ff6e193a752e052eaa124884/docs/graphs.md) owns application usage and API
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
not ID-returning intersection, traversal, top-K or path APIs. Native `neighbors`
returns actual sorted edge/vertex IDs. Native tests compare every retained edge
and reverse list against an independent std model. Wire options use `null` and `{some:value}`;
the actual paginated endpoint exercises None and Some(0), preserving zero. Its
explicit validation page maximum is 128 edges, inside the bounded Wire reply
node/allocation budgets.

Build primary and `reject-contract` companions through the pinned canonical
builder, offline and locked, while holding the agreed shared target lease.

```sh
source tools/env.sh
python3 cdk-rsx/ver1/tools/build-app.py --manifest-path bench/nyxus-graph/Cargo.toml \
  --out-dir /absolute/new/primary --offline --locked
python3 cdk-rsx/ver1/tools/build-app.py --manifest-path bench/nyxus-graph/Cargo.toml \
  --out-dir /absolute/new/reject --features reject-contract --offline --locked
node --test bench/nyxus-graph/oracles.test.mjs
python3 bench/nyxus-graph/audit-policy.py --archive /absolute/primary/nyxus-graph-canister.source-archive.json.gz
node bench/nyxus-graph/run.mjs --artifact /absolute/primary \
  --reject-artifact /absolute/reject --policy INDEPENDENT_DIGEST_HEX \
  --out /absolute/new/results --samples 8 --vertices 10000
```

The runner owns a new auto-port PocketIC server and no viewer, pinned to SHA256
`360cc26cccf9d90d38070ed8d7104f4b4a2ca4e586b197af6f1cdd47e9c9fd67`.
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
