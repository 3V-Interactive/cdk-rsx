# Factory test sources

These standalone fixtures and host tools qualify the nested
[cdk-rsx product](https://github.com/Neutrinomic/cdk-rsx/blob/74b4e6c93212dd927525aeb70a293509b557fb8d/README.md). Crate-local and inline SDK tests remain
inside the product beside their owners.

| Source | Owns |
| --- | --- |
| [Cargo.toml](Cargo.toml), [canisters](canisters/) | Native fixture workspace and actual-canister lifecycle sources |
| [authoring](authoring/README.md) | Independent authoring clients and compile-time contract fixtures |
| [pocketic](pocketic/README.md) | Pinned host clients, sessions, tracing and fixture runners |
| [tools](tools/) | Test-only builder, source-policy, authoring and client checks |

The [ABI mechanism probe](canisters/memory-abi-probe/README.md) owns actual-target
layout and business-code variants. Native reflection tests stay with the SDK's
memory-ABI crate.

Run commands from the factory root using `source tools/env.sh`. The
[testing guide](../docs/testing.md) owns commands and qualification scope.
Use fresh output directories under `tests/tmp`; preserve failed captures and
keep native, actual IC and performance results distinct.

Factory build scripts prepare the ignored generic Wire runtime automatically.
Before running Node-only suites, prepare it from an already-built SDK tool:

```sh
python3 cdk-rsx/ver1/tools/wire_runtime.py \
  --wasm-tool tests/tmp/sdk-apps/artifacts/async-probe.wasm-tool \
  --out-dir tests/pocketic/.generated
```
