This standalone probe runs the same seven primitive-vector contract tests against
the active experiment vendor and registry Candid 0.10.38. From the worktree root:

```sh
bash research/experiments/2026-10-17-candid-wasm-size/native-probes/primitive-vectors-check/run.sh
bash research/experiments/2026-10-17-candid-wasm-size/native-probes/primitive-vectors-check/registry-baseline/run.sh
```

Both runners source `ver1/tools/env.sh`, use locked offline dependencies and
compile into this probe's ignored `target/` directory. Set
`CANDID_PRIMITIVE_PROBE_TARGET` to choose another isolated target. Logs go to
`artifacts/`. The probe does not build the canister fixture or change its features.

The checks cover all eleven fixed-width primitive wire types, empty vectors,
truncated inputs, nested newtypes, NaN payload bits, decoding quota exhaustion and
visitors that stop early or return an error. A custom seed that ignores its
deserializer must still reject invalid boolean bytes and leave the cursor at the
next argument. Another custom decoder requests a wider scalar method, preserving
Serde's numeric conversion behavior. The final test explicitly requests
`deserialize_any` for every primitive type, so it exercises the shared fallback
reader even when ordinary typed vectors take the fast scalar methods. Every such
fallback decoder also checks that `is_human_readable()` is false.

`evidence/` records the initial seven-test registry run and the earlier isolated
before/after shared-reader checks, including source hashes and matching reported
quotas. The earlier pre-reader run was an intermediate candidate; it is not the
registry baseline. The candidate runner always tests the current vendor source,
which may have changed since those historical checks.

These are native correctness checks. They do not establish exhaustive Candid
conformance, Wasm size or IC instruction costs. In particular, the shared fallback
reader's speed for dynamic `IDLValue` and custom `deserialize_any` visitors needs
separate measurement from the fixture's ordinary typed DTOs.
