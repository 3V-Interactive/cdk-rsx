# Store and platform qualification

This fixture exercises `cdk-rsx-store` and `cdk-rsx-platform` directly. Its raw IC
exports and explicit lifecycle let the [PocketIC harness](../../tests/ic/src/main.rs)
test allocator startup, sparse addresses above 4 GiB, mixed-placement graphs,
upgrade time slicing and rollback. It is not an ordinary application template.

Applications use `#[cdk_rsx::root]` and typed SDK endpoints, as demonstrated by
[quickstart](../quickstart/README.md) and [shop](../shop/README.md).

Run `bash tools/wasm-retain/smoke.sh` from `ver1/`. The separate
`bash tools/wasm-retain/bench-simd.sh` experiment compares identical Store workloads
with compiler SIMD enabled and disabled.
