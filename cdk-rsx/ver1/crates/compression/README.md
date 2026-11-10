# Compression

Reusable compression algorithms are grouped CDK workspace members, alongside the
[crypto workspace](../crypto/README.md). The algorithms use borrowed inputs and
caller-owned output buffers; they do not import the CDK, allocate persistent
state or depend on benchmark canisters.

| Algorithm | API and purpose |
| --- | --- |
| [LZ4](lz4) | Standard LZ4 blocks; in-place destination APIs for Reactor peer packets and other bounded application payloads |

The selected encoder extends long matches with bounded SIMD128 comparisons on
Wasm64 after an inline scalar prefix; other targets retain the scalar path.
Checked public encoding and decoding remain enabled. The private SIMD helper
uses reviewed intrinsics over initialized in-bounds slices; the encoder core
retains `forbid(unsafe_code)`. Decoder and copy implementations remain upstream.
The selected encoder passed native interoperability, installed-Wasm block and
direct-helper checks, source bounds review and matched complete RRT qualification.
The [dated round report](../../../../research/benchmarks/bench-2026-10-30-lz4-simd.md)
records the artifacts, measurements, recovery gates and rejected alternatives.

Use the pinned environment from the repository root:

```sh
source tools/env.sh
cargo test --manifest-path cdk-rsx/ver1/Cargo.toml -p cdk-rsx-compression-lz4 --locked --offline
```

[TODO](TODO.md) records the implementation and measurement gates. Current
transport integration belongs to the [orchestration guide](../../../../docs/orchestration.md);
dated experiments belong under [research](../../../../research/experiments/README.md).

[Generic LZ4/gzip measurements](../../../../research/benchmarks/bench-2026-10-30-lz4-gzip.md)
cover text, JSON, binary data and complete Wasm files, with sizes, codec counters
and complete validated-call costs. Gzip is a benchmark comparison dependency.
