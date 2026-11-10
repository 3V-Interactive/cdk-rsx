# Working on compression

Read [README](README.md), [TODO](TODO.md), the parent instructions and the
measurement guide before editing benchmarks. Keep reusable algorithms under
`<name>/` and IC fixtures/runners under repository-root `benches/compression/`. Algorithms import no IC API
and receive borrowed input plus caller-owned output storage.

Preserve upstream licenses, source identities and a local-change record. Native
reference crates are test or benchmark oracles, not production compatibility
layers. Use standard LZ4 block bytes and checked decoding for external data.
SIMD may access only initialized in-bounds bytes. Overlapping matches must
preserve LZ4's forward-expansion semantics; speculative vector overreads are not
safe merely because Wasm linear memory is mapped.

Measure actual Wasm instructions and page fees, not native wall-time alone.
Stage fixtures separately; record body counters and complete physical-message
costs separately. Benchmark bulk compression and decompression, compressible and
incompressible inputs, short matches and boundary lengths. A smaller packet,
larger temporary buffer or extra writable page changes the complete tradeoff.
Keep semantic work, output validation, latency and installed size matched in RRT.

Use at most five active agents including the root. Family lanes own separate
worktrees; root owns integration, dependency resolution and Cargo target/cache
leases. Keep an IC source reviewer involved. Preserve rejected experiment findings and keep raw receipts in ignored run output; do not change neighboring repositories or unrelated work in main.
