# Motoko Heavy16 reference harness

`takt-fourcans/` preserves the original multi-canister feeder, completion and
canonical-block checks, statistics and source tests. Its `source-manifest.json`
records the original paths and source hashes. These files are a reference for
workload parity; the runnable RRT benchmark is the [host runner](../../README.md).

Historical control qualification remains in
[the research reports](../../../../research/experiments/rrt/ic-and-benchmarks.md).
Those reports identify their own source trees, artifacts and dependencies.
Fresh comparison work must prepare an independent control build and preserve
matching work, population, topology, timing and completion checks.
