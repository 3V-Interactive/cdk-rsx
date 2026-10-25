# Native dynamic-value qualification

The frozen structural Candid candidate and registry Candid 0.10.38 each passed
the same six tests with Candid's default features plus `value` enabled. Both
used the workspace-pinned compiler and Serde 1.0.229. The candidate used the
active vendored Candid and derive through path dependencies. This scratch
workspace used its own target directory and did not rebuild the canister or
change the experiment's active source, features, manifest or lockfile.

Run from the worktree root:

```sh
bash research/experiments/2026-10-17-candid-wasm-size/artifacts-compatibility-work/value-feature-check/registry-baseline/run.sh
bash research/experiments/2026-10-17-candid-wasm-size/artifacts-compatibility-work/value-feature-check/run.sh
```

Each script runs `cargo test --offline --locked` against its adjacent manifest
with `CARGO_BUILD_JOBS=2`. Final output is in `registry-baseline/test-output.log`
and `test-output.log`; package features, source hashes and compiler provenance
are in `source-receipt.json`. The generated `target/` directory was removed
after the successful runs to reclaim disk space.

Coverage:

- Typed and dynamic named variants with unit, struct and newtype payloads;
  annotated decoding retains names, while untyped decoding retains wire ids.
- Numeric variants retain numeric dynamic labels, exact fixture bytes and
  decimal text dispatch to a valid custom Serde identifier visitor.
- Cloned expected schemas preserve each spelling across a real field-id hash
  collision, including conversion between numeric id zero and the empty name.
- Dynamic aliases resolve primitive types through multiple names and encode
  recursive records; undefined aliases remain errors.
- Nested maps with empty and populated inner maps preserve annotated schema
  and a following argument; truncation prefixes, invalid UTF-8, invalid variant
  index, malformed bool and trailing bytes reject.
- Primitive-vector visitors which stop or fail after one element leave the
  unread tail visible to `IDLDeserialize::done`.

An initial test assumed untyped `IDLArgs::to_bytes` could infer a nested vector's
full element schema from a value whose first inner vector was empty. Both the
candidate and registry failed that assumption identically: existing
`IDLValue::value_ty` inspects only the first element and inferred `vec empty`.
The successful test supplies the original schema to `to_bytes_with_types`.
The initial candidate and registry outputs are retained in
`initial-candidate-output.log` and `registry-baseline/initial-output.log`.
This is a pre-existing dynamic inference limitation, not a candidate regression.

These are targeted native semantic checks, not exhaustive Candid conformance,
an IC instruction measurement or a guarantee for every optional-feature
combination. The candidate's public `SharedLabel` wrapper is source-incompatible
with code that relied on its former `Rc<Label>` type alias; the tested wire and
Serde behavior is preserved.
