# RRts on Hylix

RRts implements the RRT orchestration workload with Hylix domain records and
stable collections. Store directory, attachment and record descriptors remain
retained kernel anchors, so checked KEEP still preserves the heap. Full
business/transport drain remains the default upgrade policy.

[crates/](crates/) contains the libraries and JSON generator under
`cdk-rsx-rrts-*` package names; Cargo aliases retain domain import names.
[bench/fourcans/](bench/fourcans/) owns the workflow application and
[tests/fourcans-wire-verify/](tests/fourcans-wire-verify/) its typed block verifier.
The host harness is shared with RRT. Other RRT example roots have not been
ported as stable applications.

Use the [RRT guide](../docs/rrt.md) for the RRts builder and shared lifecycle gate,
[testing](../docs/rrt.md#test-and-qualify) for checks, and [engines](https://github.com/Neutrinomic/cdk-rsx/blob/6b78ed3680314abff2bc7556d9c84885b22376a8/docs/engines.md) for the
Hylix boundary. [Rechain](crates/cdk-rsx-rrts-rechain/README.md) includes the
source-bound block Reader and explicit archive storage/transfer primitives.
Hosts supply polling, maintenance and archive provisioning; automatic fleet
funding/upgrades and age/byte retention policy remain outside these primitives.

[Reactor](crates/cdk-rsx-rrts-reactor/README.md) exposes the narrow future-reader
restore/teardown profile. Its Hylix KEEP qualification is separate from RRT's
fixture. Takt shares generated typed graph references and inspection, but has
no definition-evolution installer or unchanged-local-work KEEP opt-in. See the
[upgrade boundaries](../docs/rrt.md#workflow-evolution-and-upgrade-boundaries)
before choosing an application lifecycle.

[Benchmark records](../research/benchmarks/README.md) indexes current recorded
comparisons. The [experiments](../research/experiments/) retain the port's
historical qualification, costs and optimization decisions.
