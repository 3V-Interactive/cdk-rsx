# Node-only Takt edits

Final selection: the helper was removed after its worktree advantage did not
transfer to the main artifact. See [integrated.md](integrated.md) for the final
comparison and selected source; the paired results below remain historical.

**Correctness PASS; preserve as a candidate for the final combination A/B.**
Source `bdbdbcf3d235a74276033158925ac5d916c15f9b` reduces complete Heavy16
instructions by **2,325,030,519 (0.2972536%)** against its exact
`fe4e703de1ece4bdf3dbe0fb622a530bef8650a0` control. The other measured
tradeoffs are below. Selection remains based on net complete instructions in
the final combination; this isolated comparison establishes no additive saving.
The control already includes the integrated boxed carriers and arena prefix.

## Measured pair

| Complete workload metric | Exact fe4e control | Node-only candidate |
| --- | ---: | ---: |
| Finished replicated instructions | 782,170,673,574 | 779,845,643,055 |
| Primary / maintenance / total rounds | 125 / 1 / 126 | 126 / 2 / 128 |
| Heap page instruction charges | 47,737,600,000 | 48,029,920,000 |
| Workflow latency p50 / p95 / maximum | 55.8 / 67.8 / 71.4 s | 56.4 / 69.0 / 71.4 s |
| Physical calls | 3,982 | 3,979 |
| Wasm memory after drain | 269,484,032 B | 269,484,032 B |
| Stable capacity after drain | 377,815,040 B | 381,157,376 B |

Both runs perform exactly 18,000 root and 1,200 child workflows, 594,000 steps,
202,800 task attempts, 180,000 endpoint messages, 27,600 dispatches and 360,000
Wire items. All ingress is admitted; there are no traps, errors or reoffered
frames. Each verifies 1,024 canonical blocks. All seven source workflow graphs
are byte-identical. Dynamic batch packing and maintenance differ; all measured
rounds and page charges remain in the comparison. The 3,342,336-byte stable
capacity increase is grown capacity, not a live-payload or leak measurement.

The unchanged canonical Heavy16 runner uses 16 canisters, 1,000 arrivals/s for
30 rounds, 600 ms rounds, a 500M instruction checkpoint budget, concurrency
4,096, batches 1,024, batch bytes 1,900,000 and 40 callbacks. Complete tracing
includes normal publication/maintenance after primary drain. Its finished-entry
scope excludes aborted DTS attempts and scheduler-only accounting in both arms.

## Change and safety

Only `engine.rs` and focused tests change. Private `edit_node_key` keeps the
module's immutable executions borrow and current Execution row live while
editing its existing child Nodes cell. `attach_reactor_address` and
`clear_address` therefore publish the changed Node without replacing an
unchanged Execution. Namespace, visit, version-or-exact-task-key, attempt and
existing-address checks remain unchanged.

`edit_traced_key` records runtime accounting before borrowing the parent. With
no stored history it uses the same child-only edit. With history it releases
the readers, then the original mutable path reacquires and revalidates the rows
before appending history and advancing `trace_sequence`. This adds an initial
read to the history-present path; its separate cost is unmeasured. Application
callbacks and retirement of displaced owners retain their existing boundaries
outside saved row guards. The production change adds no unsafe code, owning edge, schema,
persisted field, query write authority or generic dirty detection.

All **70 native Takt tests pass** across five cohorts. The two new tests retain
parent read guards across address changes and untraced edits, compare complete
encoded parent records, exercise stale identity and old-task/new-execution
version cases, and check exact bounded-history sequence order. Existing pure
payload-size reentry, destructor ordering and reclamation tests also pass.
Independent IC source/assertion and actual raw-trace reviews pass.

## Reproduction and pins

The [compact pair receipt](../../../rrt/tmp/stable-round3/node-only/pair.json)
pins both build manifests, audits, results, launch receipts and the native log.
Candidate [audit](../../../rrt/tmp/stable-round3/node-only/heavy16/heavy16-audit.json)
checks 49,819 raw rows, 593 archived sources and all 18 artifact outputs. All
615 manifest references and 667 pinned run inputs rehash correctly. The
[control audit](../../../rrt/tmp/stable-round3/combined/heavy16/heavy16-audit.json)
is the exact fe4e run. Raw evidence stays under the shared gitignored
`rrt/tmp/stable-round3/node-only/`, outside the sparse worktree.

| Artifact | Wasm SHA-256 |
| --- | --- |
| Control | `83a9b6160df001ae634572421027d1c5e618b2e973ba9d6784b37cf64045d632` |
| Candidate | `3283e9e758dd1cca0bbb10cf8a6f240d291df614f36c38d94844f9de63e55268` |

The new sparse worktree materializes every affected workspace member before
freeze. Locked offline metadata resolves for SDK, RRts, RRT and the standalone
state-contract fixture, without `--no-deps`. Exported target
`rrt/tmp/perf-round12/ownership-native` and lane TMPDIR precede
`source ver1/tools/env.sh`; content/checksum freshness is enabled. Native tests
use `cargo test --manifest-path rrts/Cargo.toml --locked --offline --package
cdk-rsx-rrts-takt`. The first native fixture mistakenly enabled history; its
setup was corrected before freeze and its original failure log is preserved.

`rrts/tools/build.py --app fourcans` builds fresh native Wire descriptors and
the checked wasm64 artifact into `node-only/build`, with the existing full Wire
reference equal. Canonical build time is 143.873 s; wrapper plus block verifier
is 148.245 s, separately from workload execution. `rrt/tools/run-heavy.py` uses
the candidate worktree as explicit source root and `node-only/heavy16` as output.
Both source guards pass, with no features and identical compiler/profile/flags.
Pinned PocketIC 16.1.0 is binary `1fc9e6f5…` at `127.0.0.1:42653`; installed
clients are `@dfinity/pic` 0.16.1 and `@icp-sdk/core` 6.1.0. No main or frozen
lane source was edited. The target lease is released; no further lane build is
needed for the final selection.
