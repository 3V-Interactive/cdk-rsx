# Factory test sources

These standalone fixtures and host tools qualify the nested
[cdk-rsx product](https://github.com/Neutrinomic/cdk-rsx/blob/b0fb29b2b99a7ea7b86408a11d6d219c7a5d45da/README.md). Crate-local and inline SDK tests remain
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
