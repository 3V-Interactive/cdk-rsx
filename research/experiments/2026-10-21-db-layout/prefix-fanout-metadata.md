# Packed prefixes, fanout geometry and hot/cold metadata

Base: `be3435f827a498b9490efcb72a0f2b77c66aaeca`.
Branch: `experiment/db-layout-prefix-fanout-metadata-20261021`.
Worktree: `rrt/tmp/db-layout-20261021/worktrees/prefix-fanout-metadata`.

This adds only the fanout computation/comment and geometry test from `f606845b`
to the frozen packed-prefix plus hot/cold allocator candidate. Narrow records
fill a 2 KiB allocation budget; other bounded records target 4 KiB. Fanout stays
odd and very large codecs retain the three-key minimum. For `Map<u64,u64>`,
capacity becomes 61 keys and maximum node bytes become 1,976, within the same
2 KiB allocation class.

No old Map codec, prior documentation, feature switch, alternate kernel,
compatibility path or helper layer was copied. The parent owns performance
selection and canonical whitepaper reconciliation. This is an unselected
measurement candidate; no owner-page integration is included.

Independent IC review verified the two complete Map files against `b6cc99fb`
(frozen packed prefix + fanout) and all four stable runtime/test files against
`6944e48d` (hot/cold metadata). The only production/test delta from `be3435f8`
is the intended geometry change and its test. No new interaction blocker was
identified; generation, pinning, publication and discard paths are unchanged.

Validation ran once using the commands in [prefix-metadata.md](prefix-metadata.md#focused-validation),
with `CARGO_TARGET_DIR=/srv/shared/code/icrustmem/rrt/tmp/perf-round12/ownership-native`
and the exclusive `rrt/tmp/db-layout-20261021/native-a.lock`. Both full workspace
and standalone probe dependency graphs resolve with locked offline metadata.
All 140 native tests and four compile-fail doctests pass: 59 stable native,
15 Collections unit, 42 Collections stable integration, 12 Store unit and
12 Store stable integration tests. Stable build: 0.92 s; consumer build: 6.91 s.

Raw metadata JSON, patch and logs are in the main checkout's ignored
`rrt/tmp/db-layout-20261021/prefix-fanout-metadata/`. No Wasm build, populated
probe or Heavy16 run was performed here. The native target lease is released.
