# Compression

Reusable compression crates with borrowed input and caller-owned output buffers.
They import no IC API and do not depend on persistence or benchmark canisters.

| Crate | Purpose |
| --- | --- |
| [LZ4](lz4/README.md) | Checked standard LZ4 block encoding and decoding, including an in-bounds SIMD128 long-match encoder on wasm64. Suitable for bounded peer packets and application payloads. |

Use the root [test harness](../../../docs/testing.md) to select a package:

```sh
python3 tools/test.py run --crate cdk-rsx-compression-oracle --jobs 4
```

The [compression benchmark](../../../benches/compression/README.md) owns fixture,
codec and complete-call measurements; [TODO](TODO.md) tracks qualification.
[Reactor's transport](../../../docs/orchestration.md) selects compression only
when it reduces a packet's payload. Gzip is a benchmark comparison dependency,
not a product crate. [Recorded LZ4 qualification](../../../research/benchmarks/bench-2026-10-30-lz4-simd.md)
retains its exact artifacts and matched RRT results.
