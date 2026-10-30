# LZ4 SIMD128 and compression workspace

The selected encoder uses an inline scalar prefix and bounded SIMD128 match
extension. It reduces packed Reactor compression instructions while preserving
exact standard LZ4 bytes. Four decoder alternatives were rejected; the upstream
decoder and copy implementations remain. The reusable library and staged bulk
benchmark live under [compression](../../../compression/README.md).

The [round report](../../benchmarks/bench-2026-10-30-lz4-simd.md) owns the
measurements and selection. The [evidence index](evidence/README.md) maps source
snapshots, successful and failed experiments, raw archives and independent
reviews. [Final qualification](final-qualification/README.md) records actual IC
lifecycle and callback checks. No SDK runtime or allocator changes were needed.

Fresh full Heavy16 controls qualify the clean selected source `945d81c5` with
SDK `d0e53afc`. The integrated Rust sources and Cargo manifests/locks are
[byte-identical](review/integrated-compression-source.json) to that tested tree;
current documentation and unrelated pre-existing local work are separate.
Recovery claims cover fresh installation and same-current-image KEEP, not an
older binary's memory ABI or a migration. Frozen captures retain their original
source identities and paths.
