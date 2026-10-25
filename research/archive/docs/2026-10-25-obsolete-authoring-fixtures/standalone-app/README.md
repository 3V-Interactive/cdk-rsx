# Standalone build validation application

This independent Cargo workspace at `ver1/tests/fixtures/standalone-app` qualifies
the public application build path.
The package is `build-validation-app`; its library target is deliberately named
`validation_canister`. SDK dependencies use relative paths. Wire comes from the
typed endpoints and the public `root` module's generated descriptors.
Its release settings deliberately differ from the SDK profile, so qualification
can verify that the generic builder applies the supported optimization level 3,
thin LTO and single codegen unit. Ordinary applications do not need those
manifest profile overrides.

From the repository root:

```sh
python3 ver1/tools/build-app.py \
  --manifest-path ver1/tests/fixtures/standalone-app/Cargo.toml \
  --out-dir ver1/target/standalone-app --name standalone-v1
python3 ver1/tools/build-app.py \
  --manifest-path ver1/tests/fixtures/standalone-app/Cargo.toml \
  --out-dir ver1/target/standalone-app --name standalone-v2 \
  --no-default-features --features revision-two,extra-api
```

The default build installs root V1 with an opaque stable-memory counter child.
The `revision-two` feature selects root V2 and child V2. Upgrading V1 to V2
preserves the counter value and initializes the child's new `bonus` field to
`200`; a fresh V2 installation starts at value `0` with the same bonus. Root V2
composes the child-owned conversion. Install with no Wire arguments and upgrade
with `wasm_memory_persistence = keep`.

| Endpoint | Kind | Arguments | Result | Feature |
| --- | --- | --- | --- | --- |
| `set_value` | update | `nat64` | `()` | always |
| `value` | query | `()` | `nat64`, initially `0` | always |
| `build_revision` | query | `()` | `nat32`, `1` or `2` | always |
| `bonus` | query | `()` | `nat64`, `200` | `revision-two` |
| `default_feature` | query | `()` | `bool`, `true` | `default-api` (default) |
| `extra_feature` | query | `()` | `bool`, `true` | `extra-api` |

`set_value` requires a canister controller. Qualification checks that anonymous
callers are rejected by the guard and malformed controller arguments leave the
stored value unchanged.

Qualification should build V1 with defaults, set a nonzero value, and upgrade to
V2 with `--no-default-features --features revision-two,extra-api`. The V2 Wire
must include `bonus` and `extra_feature` and omit `default_feature`. Read back the
saved value and new bonus, then mutate and read the value again.
