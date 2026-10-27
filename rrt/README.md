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
belongs to [conventions](https://github.com/Neutrinomic/cdk-rsx/blob/6b78ed3680314abff2bc7556d9c84885b22376a8/docs/convention.md). Full drain is the default upgrade
policy. The [upgrade boundaries](../docs/rrt.md#workflow-evolution-and-upgrade-boundaries)
distinguish unchanged local-work KEEP, Reactor's opt-in future-reader recovery,
and Takt's cold typed definition conversion. The
[two-image fixture](tests/cold-migration-probe/README.md) demonstrates explicit
predecessor admission and owner conversion before target binding.

[Rechain](crates/cdk-rsx-rechain/README.md) provides optional source-bound block
Reader and archive storage/transfer primitives, exact retries and acknowledged
prefix reclamation. Hosts provide polling, maintenance and archive provisioning;
automatic fleet funding/upgrades and age/byte retention policy remain outside
these primitives. [Reactor](crates/cdk-rsx-reactor/README.md) documents its separate
reader-generation recovery contract.

Current recorded results are indexed in
[benchmark records](../research/benchmarks/README.md). Earlier measurements and
qualification packets remain under [experiments](../research/experiments/).
