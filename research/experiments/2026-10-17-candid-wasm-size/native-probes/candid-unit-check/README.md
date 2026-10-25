# Vendored Candid library unit tests

This runner makes a frozen copy of the active vendored Candid runtime and derive,
then tests the runtime's existing library unit tests with default features and
with default plus `value`. It avoids Cargo's restriction on testing a dependency
that is excluded from the endpoint experiment's workspace.

From the worktree root:

```sh
bash research/experiments/2026-10-17-candid-wasm-size/native-probes/candid-unit-check/run.sh
```

The script sources `ver1/tools/env.sh`, uses the pinned native compiler and its
own lockfile, and runs offline. If the pinned development dependencies are not
cached, add `--fetch` to fetch them into the repo-owned `CARGO_HOME` before testing.
The copied workspace retains the upstream package manifests and test sources;
only the enclosing workspace and development profile are supplied by this probe.

Each invocation writes a new directory below the experiment's ignored
`artifacts-candid-unit/`. It contains frozen sources, compiler/package/source
receipts and both test logs. The private target is removed afterward; add
`--keep-target` to retain it. Active source, the endpoint fixture, the SDK and the
registry sources are not modified. The shared native build target is not used.

The runtime currently contains 17 library tests. One upstream bincode test is
explicitly ignored because that serialization format does not support the
required `deserialize_any` operation. The normal result is therefore 16 passed
and 1 ignored for each feature selection. This runner does not force ignored
tests, doctests, integration suites, Wasm builds or IC execution.

The initial result and exact source/dependency provenance are recorded in
`evidence/final-library/`. This is targeted native library qualification, not
full Candid protocol conformance or an IC performance result.
