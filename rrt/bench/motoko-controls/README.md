# Frozen Motoko benchmark harnesses

These are exact source copies captured before the Rust port. Each directory's
`source-manifest.json` records the original path, byte count and SHA-256. The
copies preserve original relative paths and imports. They are evidence and the
starting point for a shared harness, **not standalone runnable packages yet**.

- `takt-fourcans/` contains the multi-canister feeder, completion/canonical-block
  checks, statistics, session client, source tests and artifact loader.
- `fkinchat/` contains the population/workload generator, feeder, strict tick
  adapter, completion/content/retention checks, statistics and source tests.

No historical raw reports, compiled Wasms, node modules or source build trees
were copied. Their identities and locations are in
[the benchmark research](../../../research/experiments/rrt/ic-and-benchmarks.md). Any later harness
adaptations must retain these manifests as the baseline and record their diff.
Keep workload generation and acceptance checks common to both implementations;
adapt artifact/IDL loading and explicitly named telemetry fields only.

Build and run copied Motoko controls under `rrt/tmp/`, with all generated files,
dependencies and PocketIC state there. Never run source build helpers in the
neighboring repositories: they generate source and compiled output in place.

`python3 -B build-current.py --output /path/to/newstack/rrt/tmp/new-control`
captures current library/application/dependency/compiler inputs, regenerates the
JSON workflows and invokes the original build programs in the copied tree. It
requires the installed experimental Motoko plugin toolchain, Mops, didc and Node.
The output must be a new directory inside this repo's `rrt/tmp`; existing captures
are never overwritten. The source fkinchat build manifest is used only to locate
dependency directories, then today's bytes are independently captured and hashed.

Executed qualification is recorded separately for
[archived artifacts](../../../research/experiments/rrt/control-smoke-2026-10-18/README.md) and
[fresh current source](../../../research/experiments/rrt/current-control-smoke-2026-10-18/README.md).
Those gates use the same PocketIC 16 binary as RSX, with minimal, recorded client
and artifact-path adaptations. The baseline copies here remain unchanged.
