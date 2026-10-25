# Native codec probes

`value-feature-check` is a standalone test workspace for Candid's dynamic
`IDLValue` API. It enables the default Candid features plus `value` and tests
the active vendored Candid and derive. Its sibling baseline manifest runs the
same six tests against registry Candid 0.10.38.

From the worktree root, run:

```sh
bash research/experiments/2026-10-17-candid-wasm-size/native-probes/value-feature-check/run.sh
bash research/experiments/2026-10-17-candid-wasm-size/native-probes/value-feature-check/registry-baseline/run.sh
```

Both scripts source `ver1/tools/env.sh` and reuse its ordinary native target
directory. They do not build the endpoint fixture or change its dependency
features. Output goes to the probe's ignored `artifacts/` directory.

The six tests cover dynamic named/numeric variants, label spelling across hash
collisions, recursive and primitive type aliases, nested maps and malformed
inputs, and primitive-vector visitor cursor behavior. The original successful
candidate and upstream results, source hashes and an upstream inference
limitation are recorded in
`value-feature-check/evidence/structural-default-value/receipt.md`.

These probes complement the canister's `codec_contract` test. They are targeted
native checks, not exhaustive protocol conformance or IC cost measurements.

`wire-header-cache-check` runs eleven paired contracts for exact quota charges,
stricter configuration after cache population, changed/truncated values,
independent argument cursors, optional recovery, dynamic environment isolation
and oversized-header fallback. Its [README](wire-header-cache-check/README.md)
also records native allocation attribution and the distinction between header
admission bounds and retained heap size.

`primitive-vectors-check` runs seven paired contracts for all eleven fixed
primitive widths, numeric bits, custom conversions, partial/rejected visitors,
invalid booleans even when a seed ignores its deserializer, and forced
`deserialize_any`. Its [README](primitive-vectors-check/README.md) retains the
registry/candidate quota observations and reproducible isolated runners.

`header-cache-check` qualifies the experimental typed tuple header cache against
the same eight byte/error/dynamic-schema tests run on registry Candid. Candidate
cache assertions additionally verify publication, retention and memory counters.
Its [README](header-cache-check/README.md) documents the compiled-schema contract,
query/update lifetime and retained-memory limits, with reproducible commands and
source receipts.

`candid-unit-check` copies the active Candid runtime and derive into a private
workspace, then runs the upstream library unit tests with default and `value`
features. Its [README](candid-unit-check/README.md) explains the isolated lock,
source receipts and the one upstream ignored test. It uses a private target and
cleans that target after completion.
