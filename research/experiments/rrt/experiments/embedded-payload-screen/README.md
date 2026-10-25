# Embedded payload native screen

This standalone executable runs the real Takt interpreter with normal Actor
scopes. It is a host cost screen, not an IC or Motoko benchmark.

```sh
export CARGO_TARGET_DIR="$PWD/rrt/tmp/target-payload-screen"
export TMPDIR="$PWD/rrt/tmp"
source ver1/tools/env.sh
cargo build --locked --release --manifest-path rrt/research/experiments/embedded-payload-screen/Cargo.toml -j4
"$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/takt-embedded-payload-screen" 256 32 7 > result.csv
```

Use a distinct physical target directory in each checkout. A shared Cargo
package cache is fine; sharing local-package build artifacts across worktrees
can reuse stale proc macros under a compiler that fingerprints relative paths
and mtimes.

Arguments are executions, transitions and trials. Each trial starts a fresh
Store. Tiny Data has an 8-byte native slot; representative Data has a 304-byte
slot with 96 external byte values; fallback Data is a 1 KiB fixed slot. Both
control and local tasks must preserve admission input, produce the exact result,
expire all saved results and reclaim back to the initial resource count.

`work_ns` includes admission and normal per-command bounded maintenance, ending
after the final idle command. Snapshot validation and expiry/reclamation have
separate timing. `reclaim_work` counts only explicit maintenance after expiry,
not each Actor update's normal eight-unit reclamation prepass. Store statistics
are current committed counters and backing capacity, not allocation-event totals.
Pool/private bytes overlap allocation counters; backing need not shrink after
reclamation. See the [experiment report](../../takt-embedded-payloads.md).
