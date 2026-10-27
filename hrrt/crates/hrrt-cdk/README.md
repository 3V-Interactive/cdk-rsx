# HRRT heap transport SDK

Experimental heap fork of `ver1/crates/cdk-rsx`.
It reuses shared calls, callbacks, guards, executor, timers and endpoint macros,
and removes Store, retained-memory startup, persistent roots and upgrade hooks.
`heap_canister!` constructs ordinary TLS application services on installation and
exports native endpoint descriptors for generated public Wire metadata.
Upgrades are unsupported and discard heap state; reinstall starts fresh.

Public application and internal interfaces use the shared bounded Wire contract.
Fixed external IC protocols retain their required encoding; see the
[Wire guide](https://github.com/Neutrinomic/cdk-rsx/blob/931f8c8087fa15cfeab56eb2f3979f7010e3f06d/docs/wire.md). Shared macro/executor/sys/timer/Wire
components are path dependencies, not copied persistent services. There is one
executor and timer instance. The `codec-locality` feature selects the ordinary
32 KiB System-backed pool for codec allocations, with normal ownership, free,
realloc and full-pool fallback; no allocation scope resets storage. Without it,
allocation uses System directly. Match the selected feature configuration when
comparing artifacts. Canonical published blocks allocate on the general heap.

See [the workspace guide](../../../docs/rrt.md), [provenance](UPSTREAM.md),
[LICENSE](LICENSE) and [recorded benchmarks](../../../research/benchmarks/README.md).
