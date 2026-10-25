# HRRT ordinary-heap experiment

HRRT runs Reactor, Rechain and Takt with ordinary Rust values, containers and
shared payloads. It does not initialize Store, stable memory or retained roots.
State survives ordinary successful calls; **upgrades are unsupported and discard
heap state. Reinstall starts fresh.** Archives and the asynchronous Rechain Reader
are not implemented.

[crates/](crates/) contains the heap SDK and orchestration libraries.
[bench/fourcans/](bench/fourcans/) owns the matched workflow application;
[examples/chat/](examples/chat/) contains the separate heap Chat port.
Public application endpoints and internal traffic use the shared Wire contracts.

Use the [RRT guide](../docs/rrt.md) for the dedicated heap builder and its required
paths/verifier, and [testing](../docs/rrt.md#test-and-qualify) for checks. The builder preserves
ordinary Wasm startup; the retained `prepare` transform does not apply.
`codec-locality` is opt-in, and featureless builds use System directly.

[Benchmark records](../research/benchmarks/README.md) identifies current recorded
configurations and results. Historical runtime, codec and profiling decisions
remain in [experiments](../research/experiments/).
