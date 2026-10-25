# RRT on Nyxus

Reactor, Rechain and Takt use native retained data through Store and Nyxus.
This is the primary persistent orchestration implementation and control for
the Hylix and ordinary-heap workloads.

- [crates/](crates/): separate delivery/scheduling, reducer/history, workflow and
  JSON-generator libraries, plus shared bounds and DCID helpers.
- [examples/](examples/): Chat and basic Rechain application ports.
- [bench/fourcans/](bench/fourcans/): matched workflow application source.
- [tests/](tests/): nested conversion, callback, pending-local and block-verifier
  fixtures. The shared host harness is [bench/fourcans-rsx/](bench/fourcans-rsx/).

Use the [RRT guide](../docs/rrt.md) for builds and workspace boundaries, and
[testing](../docs/rrt.md#test-and-qualify) for native and actual IC checks. Memory authoring
belongs to [conventions](https://github.com/Neutrinomic/cdk-rsx/blob/33f54b62b46a6693ff6e193a752e052eaa124884/docs/convention.md). Full drain is the default upgrade
policy; the explicit local-work exception is covered by [upgrades](https://github.com/Neutrinomic/cdk-rsx/blob/33f54b62b46a6693ff6e193a752e052eaa124884/docs/upgrades.md).
Archives and the asynchronous Rechain Reader are not implemented.

Current recorded results are indexed in
[benchmark records](../research/benchmarks/README.md). Earlier measurements and
qualification packets remain under [experiments](../research/experiments/).
