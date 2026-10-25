# Packed Map prefix and hot/cold allocator integration candidate

Base: `8aa6f759` (current main benchmark/docs over `9be1a6b3`).
Branch: `experiment/db-layout-prefix-metadata-20261021`.
Worktree: `rrt/tmp/db-layout-20261021/worktrees/prefix-metadata`.

The candidate combines exactly two frozen components:

* `e553ec7d`: packed initialized Map prefixes at unchanged fanout, including
  `map.rs` and `map_decode_tests.rs`.
* Full production/test delta from `9be1a6b3` to `6944e48d`: lazy boxed allocator
  metadata with one hot dirty mask, `WorkingSet::writable`, and allocator/frame
  tests. This includes the underlying metadata batching from `650d05ba`.

All six runtime/test files were compared byte-for-byte with their frozen source
commits and match. No feature switch, alternate runtime, compatibility path,
journal or new memory migration was added. The two components modify separate
runtime files; there was no hand-resolved code conflict. Existing allocator
generation authority, publication order, stale-handle/bounds/ownership checks,
cache discard, query safety and stable committed-state authority remain intact.

The combination is a candidate, not a selected result. The parent owns actual
Wasm, populated-probe, complete Heavy16 and lifecycle qualification. Canonical
whitepaper reconciliation is deferred to that selection; conflicting older
kernel documentation was not copied into this branch.

## Focused validation

Pinned native tests ran once under the exclusive `native-b.lock` with the
shared `/srv/shared/code/icrustmem/ver1/target` and checksum freshness:

```sh
export CARGO_TARGET_DIR=/srv/shared/code/icrustmem/ver1/target
source ver1/tools/env.sh
cargo metadata --manifest-path ver1/Cargo.toml --locked --offline --format-version 1
cargo metadata --manifest-path rrts/Cargo.toml --locked --offline --format-version 1
cargo metadata --manifest-path research/experiments/2026-10-21-db-layout/probe/Cargo.toml --locked --offline --format-version 1
cargo test --manifest-path ver1/Cargo.toml -p cdk-rsx-stable \
  --locked --offline --features working-set-profile
cargo test --manifest-path ver1/Cargo.toml -p cdk-rsx-store \
  -p cdk-rsx-collections --lib --test stable --test stable_sequence \
  --test stable_shared_cell --test stable_ownership --test stable_named \
  --test stable_transform --locked --offline
```

All three full locked offline metadata resolutions pass, including the
standalone populated-probe workspace. Tests pass: 59 stable native tests,
four stable compile-fail doctests, 14 Collections unit tests (including packed
prefix tests), 42 Collections stable integration tests, 12 Store unit tests and
12 Store stable integration tests. Total: 139 native tests plus four doctests.
The stable test build took 0.94 s; the consumer build took 6.94 s. No Wasm target
or workload runner was used by this lane.

Ignored patches, metadata JSON and logs live in the main checkout under
`rrt/tmp/db-layout-20261021/prefix-metadata/`. The source worktree is independent
of all frozen component worktrees.
