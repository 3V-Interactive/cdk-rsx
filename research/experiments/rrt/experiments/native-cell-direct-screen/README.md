# Native Cell payload-cache access screen

This rooted kernel experiment measures native host mechanisms, not IC
instructions, whole-call cycles or RRT throughput. `direct-block.patch` is a
rejected SDK read-only access variant, preserved for reproducibility. It keeps
typed kind/schema/storage checks and uses existing admitted direct-block access.
No resource layout, owning update or mutation protocol changes.

Each process creates one rooted Cell in an ordinary Store, reopens the Store,
runs a no-op write scope, and observes its starting revision without reading the
payload. Timed operations use fresh ordinary Store read/write scopes. Editing
reads the complete value, increments its counter and publishes it normally.
Readonly repetitions use the same immutable scope. Setup, final full-value and
alias assertions, reopen and cleanup are outside timing.

The seven widths are reference-free 8/64/304/1632/65536-byte values and
304/1632-byte heads with two owning aliases to one child. Every run checks exact
counter, unchanged padding, ordinary revision increments, both aliases, child
value, reopen and budget-one reclamation back to initial active resources.

The `Observed<CAPTURE>` backing forwards VecMemory's native capabilities. In
timing runs CAPTURE is false at compile time, eliminating counter operations.
Separate counter runs record explicit backend reads/writes and borrowed extents.
They do not count all Rust value copies or emitted memcpy instructions.

Build control with the pinned environment and a checkout-exclusive target:

```sh
source ver1/tools/env.sh
export CARGO_TARGET_DIR="$PWD/rrt/tmp/target-native-cell-direct"
cargo build --locked --release -j4 --manifest-path rrt/research/experiments/native-cell-direct-screen/Cargo.toml
cp "$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/native-cell-direct-screen" rrt/tmp/native-cell-cache-control
git apply rrt/research/experiments/native-cell-direct-screen/direct-block.patch
cargo build --locked --release -j4 --manifest-path rrt/research/experiments/native-cell-direct-screen/Cargo.toml
cp "$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/native-cell-direct-screen" rrt/tmp/native-cell-cache-direct
python3 rrt/research/experiments/native-cell-direct-screen/run.py --control rrt/tmp/native-cell-cache-control --candidate rrt/tmp/native-cell-cache-direct --out-dir rrt/tmp/native-cell-direct-results
git apply -R rrt/research/experiments/native-cell-direct-screen/direct-block.patch
```

Both builds use identical harness source and locks. The runner alternates binary
order and isolates every variant/case/trial in a fresh process to avoid allocating
one case's Store after another's freed backing. The receipt preserves source,
patch, compiler, targets, binary and output hashes; no target is shared with a
different checkout.

See [the report](../../native-cell-cache-2026-10-19.md). The follow-up at `23257306`
preserves typed-root admission and closure shape. Its measured matrix and rebuilt
frozen artifact have distinct hashes; both are recorded separately. To repeat
that source, build the original control at `37a7a51b` and the candidate at
`23257306` using separate exclusive checkouts/targets or sequential checkouts with
content freshness. The runner is unchanged and accepts either pair of binaries.
Do not apply `direct-block.patch` to the typed-root candidate.
