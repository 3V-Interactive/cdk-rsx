# Integration tests and host tools

These standalone fixtures and host tools test the
[SDK](../cdk-rsx/README.md) across crate and canister boundaries. Crate-local and
inline tests stay beside their SDK owners. Start with the [test harness](../docs/testing.md)
to select one crate, a suite or the parallel PR gate and inspect its JSON report.

| Source | Owns |
| --- | --- |
| [Cargo.toml](Cargo.toml), [canisters](canisters/) | Native fixture workspace and actual-canister lifecycle sources |
| [rrt-chat](rrt-chat/README.md) | Chat workload fixtures and correctness host tests |
| [authoring](authoring/README.md) | Independent authoring clients and compile-time contract fixtures |
| [pocketic](pocketic/README.md) | Pinned host clients, sessions, tracing and fixture runners |
| [tools](tools/) | Test-only builder, source-policy, authoring and client checks |
| [fuzz](fuzz/README.md) | Shared native state/ownership models and deterministic or coverage-guided input campaigns |
| [verification](verification/README.md) | Python verification-runner unit tests; formal proof sources remain in root `verification/` |

The [ABI mechanism probe](canisters/memory-abi-probe/README.md) owns actual-target
layout and business-code variants. Native reflection tests stay with the SDK's
memory-ABI crate.

The [Ashroot probe](canisters/ashroot-probe/README.md) checks optional indexed
tables, relationships, mixed Nyxus/Hylix/Minima storage and explicit populated
engine conversions. [qualify-ashroot.py](tools/qualify-ashroot.py) builds its
separate feature images and runs fresh local IC lifecycle/cost samples.

Run commands from the repository root using `source tools/env.sh`. The
[testing guide](../docs/testing.md) owns commands and qualification scope.
Use fresh output directories under `tests/tmp`; preserve failed captures and
keep native, actual IC and performance results distinct.

The root runner builds the current SDK host tool and generates a run-owned Wire
runtime before dependent host checks. Direct Node invocations use the
[PocketIC helper setup](pocketic/README.md) instead.
