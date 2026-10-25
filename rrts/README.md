# RRts on Hylix

RRts implements the RRT orchestration workload with Hylix domain records and
stable collections. Store directory, attachment and record descriptors remain
retained kernel anchors, so checked KEEP still preserves the heap and requires
full business/transport drain.

[crates/](crates/) contains the libraries and JSON generator under
`cdk-rsx-rrts-*` package names; Cargo aliases retain domain import names.
[bench/fourcans/](bench/fourcans/) owns the workflow application and
[tests/fourcans-wire-verify/](tests/fourcans-wire-verify/) its typed block verifier.
The host harness is shared with RRT. Other RRT example roots have not been
ported as stable applications.

Use the [RRT guide](../docs/rrt.md) for the RRts builder and shared lifecycle gate,
[testing](../docs/rrt.md#test-and-qualify) for checks, and [engines](https://github.com/Neutrinomic/cdk-rsx/blob/33f54b62b46a6693ff6e193a752e052eaa124884/docs/engines.md) for the
Hylix boundary. General pending-work upgrades, archives and the asynchronous
Rechain Reader are not implemented.

[Benchmark records](../research/benchmarks/README.md) indexes current recorded
comparisons. The [experiments](../research/experiments/) retain the port's
historical qualification, costs and optimization decisions.
