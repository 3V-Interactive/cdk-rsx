# Exact memory head sizes

This host-only probe compiles the checked-out Takt memory module directly and
prints native slot sizes. It does not copy or approximate its private layouts.
Unused declarations from that complete module are intentionally allowed.

```sh
export CARGO_TARGET_DIR="$PWD/rrt/tmp/target-payload-layout"
source ver1/tools/env.sh
cargo run --locked --release --manifest-path rrt/research/experiments/embedded-payload-layout/Cargo.toml -j4
```

Use an exclusive target per checkout. The pinned native host has the 64-bit
pointer width used by the wasm64 target; final Wasm artifact qualification remains
separate from this native size probe.
