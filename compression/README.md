# Compression

Reusable compression algorithms and IC benchmarks live here, alongside the
[crypto workspace](../crypto/README.md). The algorithms use borrowed inputs and
caller-owned output buffers; they do not import the CDK, allocate persistent
state or depend on benchmark canisters.

| Algorithm | API and purpose |
| --- | --- |
| [LZ4](algo/lz4/) | Standard LZ4 blocks; in-place destination APIs for Reactor peer packets and other bounded application payloads |

The initial extraction preserves `lz4_flex` 0.14.0's implementation and checked
encode/decode settings. Local SIMD128 experiments and fresh measurement remain
in progress; relocation alone establishes no performance improvement.

Use the pinned environment from the repository root:

```sh
source tools/env.sh
cargo test --manifest-path compression/Cargo.toml --workspace --locked --offline
```

[TODO](TODO.md) records the implementation and measurement gates. Current
transport integration belongs to the [orchestration guide](../docs/rrt.md);
dated experiments belong under [research](../research/experiments/README.md).
