# Factory test sources

These standalone fixtures and host tools qualify the nested
[cdk-rsx product](../cdk-rsx/README.md). Crate-local and inline SDK tests remain
inside the product beside their owners.

| Source | Owns |
| --- | --- |
| [Cargo.toml](Cargo.toml), [canisters](canisters/) | Native fixture workspace and actual-canister lifecycle sources |
| [rrt-chat](rrt-chat/README.md) | Chat workload fixtures and correctness host tests |
| [authoring](authoring/README.md) | Independent authoring clients and compile-time contract fixtures |
| [pocketic](pocketic/README.md) | Pinned host clients, sessions, tracing and fixture runners |
| [tools](tools/) | Test-only builder, source-policy, authoring and client checks |

The [ABI mechanism probe](canisters/memory-abi-probe/README.md) owns actual-target
layout and business-code variants. Native reflection tests stay with the SDK's
memory-ABI crate.

The [Ashroot probe](canisters/ashroot-probe/README.md) checks optional indexed
tables, relationships, mixed Nyxus/Hylix/Minima storage and explicit populated
engine conversions. [qualify-ashroot.py](tools/qualify-ashroot.py) builds its
separate feature images and runs fresh local IC lifecycle/cost samples.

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

The [shared native fuzz harness](fuzz/README.md) exercises SDK implementations
against independent state and ownership models. Use the root runner’s `fuzz`
suite for isolated smoke tests.

[Verification tooling unit tests](verification/README.md) live here; formal proof
specifications, harnesses and runners remain in `verification/` at the repository root.
