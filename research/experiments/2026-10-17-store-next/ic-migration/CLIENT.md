The experiment uses the existing Rust `pocket-ic = 16.0.0` client and its typed
Candid helpers. It adds no HTTP transport, request polling framework or Candid
encoder. A direct application test can use:

```rust
use pocket_ic::{query_candid, update_candid};
use store_next_ic_migration_probe::Info;

let (): () = update_candid(&pic, canister_id, "seed", (0u8, 0u64, 100u64))?;
let (info,): (Info,) =
    query_candid(&pic, canister_id, "info", ())?;
```

The helper's output is the **Candid argument tuple**: `(Info,)` for one returned
record, `()` for no returned values. This differs from the record's own Rust
shape. The SDK flattens a Rust tuple return into multiple Candid return
arguments: `fn f() -> (u64, bool)` is decoded as `(u64, bool)`, not
`((u64, bool),)`. Use `query_candid_as` / `update_candid_as` when caller identity matters.
The method string and local argument/result types still need to match the
canister's generated `.did`; a generic transport helper is not an automatic
proof of the entire service ABI. This fixture imports its common DTOs from the
canister crate, and `build-app.py` derives/checks the interface from the compiled
native endpoint descriptors with the same features as each Wasm revision.
Existing pic-js typed actors are also suitable; no new client framework is
needed for this SDK.

For these retained roots, upgrade through ordinary management `InstallCodeArgs`
with `CanisterInstallMode::Upgrade(Some(UpgradeFlags {
wasm_memory_persistence: Some(WasmMemoryPersistence::Keep), ..Default::default()
}))`. The runner uses PocketIC's existing `submit_call_with_effective_principal`,
`tick`, `ingress_status` and `await_call` only to observe a long installation and
a queued ordinary update. `upgrade_canister` selects `Upgrade(None)` in PocketIC 16. Its
`upgrade_eop_canister` helper selects KEEP, despite its Motoko-oriented name.
Explicit standard management arguments also express the required mode.

Public diagnostics are `cdk_rsx::storage_statistics()` outside root scopes,
`cdk_rsx::api::instruction_counter()` around a precisely stated operation, and
PocketIC `canister_status` / `cycle_balance`. Store allocation bytes, private
slots and pool/group reservations overlap; do not add them together. Physical
arena extent and management `wasm_memory_size` / `stable_memory_size` are
capacity metrics, not live user payload. Capacity remaining after cleanup is
available for reuse and does not prove leaked live records.

Here startup bind records the instruction counter **after** the generated actor
installation completes conversion, activation and cleanup. It includes the
post-upgrade prefix through that point; it excludes the small remaining hook
tail, pre-upgrade and compilation. A counter inside the root's converter would
measure declaration/replay work, not the eventual full traversal. The successful
upgrade's charged cycle interval is also recorded. In large cases that interval
includes the deliberately queued observer update; it is not relabeled as an
exact instruction count. Wall-clock durations are local PocketIC observations,
not mainnet latency promises.

The benchmark instance explicitly sets `IcpConfig {
canister_execution_rate_limiting: Some(IcpConfigFlag::Disabled),
..IcpConfig::default() }`. Its instruction profile stays Production and no
instruction or stable-page limit is enlarged. Preserve this distinction when
reproducing or interpreting its charged costs.

`run.sh MODE --fresh-control` instead uses a fresh default-configured instance
and one stable-placement 128 MiB installation attempt. It performs no snapshot
restore or deliberate failure first. The result file records a finite
rejection, if any, and verifies the entire preserved source; it does not retry.
On success it applies the same complete transformed/adopted-data oracle. Use
`--retained` to choose retained placement for that separate control. This flag
does not turn the controlled A/B measurements into default-config measurements.
