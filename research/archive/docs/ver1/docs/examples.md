# Example canisters

Each folder is its own Cargo canister crate:

| Example | Purpose |
| --- | --- |
| [quickstart](../../../../../ver1/canisters/quickstart) | root-owned score service and native map |
| [shop](../../../../../ver1/canisters/shop) | Branches owning dynamic Inventory children; Settings and public services |
| [async-probe](../../../../../ver1/canisters/async-probe) | scoped state before/after async SDK calls |
| [hylix-probe](../../../../../ver1/canisters/hylix-probe) | Hylix records, ownership and checked lifecycle conversion |

The intentional version-conversion and callback/timer recovery fixtures live in
[rrt/tests](../../../../../rrt/tests). The real orchestration workload is
[rrt/bench/fourcans](../../../../../rrt/bench/fourcans). Native tests cover domain logic;
prepared Wasm and PocketIC cover public endpoints, rollback and KEEP.

The old world/workflow/memory-demo/native-map-screen and encoded collection
examples were removed with their engine. Start from the current crates,
[conventions](../../convention.md) and [status](status.md).
