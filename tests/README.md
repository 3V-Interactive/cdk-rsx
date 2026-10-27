# Factory test sources

These standalone fixtures and host tools qualify the nested
[cdk-rsx product](https://github.com/Neutrinomic/cdk-rsx/blob/65ea04622ab5eff96363deb167dad74b20bcdf95/README.md). Crate-local and inline SDK tests remain
inside the product beside their owners.

| Source | Owns |
| --- | --- |
| [Cargo.toml](Cargo.toml), [canisters](canisters/) | Native fixture workspace and actual-canister lifecycle sources |
| [authoring](authoring/README.md) | Independent authoring clients and compile-time contract fixtures |
| [pocketic](pocketic/README.md) | Pinned host clients, sessions, tracing and fixture runners |
| [tools](tools/) | Test-only builder, source-policy, authoring and client checks |

Run commands from the factory root using `source tools/env.sh`. The
[testing guide](../docs/testing.md) owns commands and qualification scope.
Use fresh output directories under `tests/tmp`; preserve failed captures and
keep native, actual IC and performance results distinct.
