# NodeStore edit through the existing Map edit operation

Isolated candidate against `cf3cede10a7d253714afdfe66b6c6769ceaaffb4`.
The source patch changes only `ver1/crates/cdk-rsx-collections/src/nodes.rs`.
No public API, persisted layout, validation rule or compatibility path changes.
Canonical source and build artifacts are owned by the measurement coordinator.

`NodeStore::edit` currently reads with `Map::get`, invokes the callback on a
detached node, then writes through `Map::put`. The candidate delegates to
`Map::edit`, which retains the located leaf through callback and writeback.
This removes the second key descent. It does not guarantee a performance win:
`Map::edit` materializes and rewrites its leaf, while `put` can use a packed path.
Actual complete NodeStore benchmarks must decide the tradeoff.

The namespace check remains before map access or callback. A missing map entry
returns `None` without invoking the callback; NodeStore converts it to its existing
`Error::NotFound`. Callback rejection returns before persistent writeback. The
successful generic return value passes through unchanged. Map's `rewrite_leaf`
runs inside `mutation`, so encoding, reference or writeback failure still traps;
new reference occurrences are retained before old occurrences are released.
The stored key is the same `u64` node serial. IDs, cursor revision, namespace
ownership and upgrade behavior retain their existing implementations.

Independent source review passed for `source.patch` SHA256
`a18e4ebfea7c1af5aaab05bb8cf6d7aba12f62edb285b079a4a5b68d38068b3f`.
Pinned formatting and patch applicability are checked; no author builds ran.
`source-manifest.json` binds exact before/after file hashes to the baseline.

Reuse these existing native suites from the pinned `ver1` environment:

```sh
cargo test -p cdk-rsx-collections --test nodes --test nodes_cursor --test map_mutation
```

They cover NodeStore namespace rejection, callback rejection, outer rollback,
reopen, logical cycles and upgrade preservation; Map edit rejection without
writes or revision changes, omitted callback for missing keys, non-unit results,
variable payload growth/shrink and exact reference replacement; and NodeStore
cursor invalidation in both placements. Source review establishes that the existing
Map writeback trap boundary remains in the delegated call. No new framework or
additional tests are necessary for this small wrapper change.

Run the complete NodeStore operation catalog at 100, 10,000 and 100,000 entries,
retained and stable, recording both whole-body and inner instructions and all
memory metrics. Keep unedited methods as code-generation controls. Performance
and acceptance remain pending the measurement owner's isolated screen.
