# What crosses `install_code`

A V1 update waited for an HTTPS reply. We upgraded the running canister,
then supplied a mocked reply. The original caller received its answer
from V2. Reinstall also left the old callback live, despite replacing
both memories. When the old pre-upgrade hook refused a busy canister,
V1 handled the response instead. The [installed probe](../../../../tests/pocketic/ic-upgrade-model/README.md)
deliberately keeps the callback indices and signatures compatible.

An IC upgrade alone cannot establish that the new code understands the
pending work. Keep the [SDK admission and drain checks](../../../../cdk-rsx/crates/cdk-rsx-store/docs/upgrades.md).
The [management wrapper](../../../../cdk-rsx/crates/cdk-rsx-management/src/lib.rs)
requests explicit KEEP and runs the old pre-upgrade hook. The
[Wasm transformer](../../../../cdk-rsx/crates/cdk-rsx-wasm/src/lib.rs)
emits the private persistence marker. Its supported profile excludes a
Wasm start function. The probe includes one to test the wider IC rules.

## Persistence and visibility

The [upgrade rule](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/abstract-behavior.md#L2551-L2555)
and [current specification](https://docs.internetcomputer.org/references/ic-interface-spec/abstract-behavior/)
require a private `enhanced-orthogonal-persistence` section on a KEEP
successor. PocketIC also accepted a public marker. With no marker, KEEP
failed. Omitting the memory option after a private V1 failed too.

The local replica strips both visibility prefixes and stores visibility
separately. The upgrade guard only looks up the resulting name.
[ICInstall](../../../../verification/targets/ic/ICInstall.tla) lets
an app explore `Spec` and `Replica` for this distinction. Both profiles
check memory geometry against the reviewed replica. A two-page successor
minimum failed against the one-page retained heap. Use the private marker
for portability.

## Evidence

I reviewed harness `9b79e9c5c3ad11121607aadaada39a79f8930659`, SDK tree
`9881a0c4751c6f30309c671e620188b1f267d971` and `/srv/shared/ic` based on
`49a94778d9aff90139cadc4f9c14b98b2aae42a4`. The local tree includes
instrumentation. Paths below start at `rs/` in that working copy.
The [management interface](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/management-canister.md#L190-L222),
[hook order](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/canister-interface.md#L106-L135)
and [state transition](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/abstract-behavior.md#L2597-L2712)
define the expected effects.

- `execution_environment/src/execution/common.rs` lines 590–622 and
  `install_code.rs` lines 643–676 require a controller for installation.
  This applies to the ordinary and rented subnets in this design.
  On Cloud Engines the administrator check in `common.rs` lines 494–500,
  524–528 and 571–573 takes precedence. The optional sender version
  refers to the calling canister at dispatch, never the target. See
  `embedders/src/wasmtime_embedder/system_api/sandbox_safe_system_state.rs`
  lines 461–480 and 552–593. The model exposes this predicate separately.
- Under `execution_environment/src/execution/`, `upgrade.rs` lines 118–168,
  293–386 and 444–525 apply the old pre-hook unless skipped, replace the
  execution state, deactivate the timer, advance the version and run start
  and post-upgrade. `install.rs` lines 98–161 instead starts both memories
  fresh and clears certified data before start and init. `install_code.rs`
  lines 888–957 and 1061–1101 retain the prior application image on error.
  Logs and execution charges can still change.
- `execution_environment/src/hypervisor.rs` lines 466–557 preserves stable
  memory after pre-upgrade and optionally linear memory. Globals start
  fresh. `execution_environment/src/execution/upgrade.rs` lines 952–1031,
  `embedders/src/wasm_utils/validation.rs` lines 1426–1431 and 1512–1533,
  and `replicated_state/src/canister_state/execution_state.rs` lines
  529–540 and 598–606 explain the public marker observation.
- `embedders/src/wasmtime_embedder/system_api.rs` lines 1845–1870,
  3360–3387 and 3984–4007 separate hook effects from the single version
  increment. Post-upgrade observed the old version plus one and a cleared
  timer. Its certified write took precedence over the pre-hook's write.
  With neither write, the original certified byte survived the upgrade.
  `execution_environment/src/execution/response.rs` lines 1362–1403
  use the saved callback and the current execution state.

## Checked scope

[UpgradeDesk](../../../../verification/targets/ic/examples/UpgradeDesk.tla)
explored 152 states with TLC 1.7.4. All nine witnesses were reachable and
eight faults violated their designated invariants. Two PocketIC runs
produced identical reports, matching all 15 projections. WABT 1.0.36
produced V1 SHA-256 `3e2cdd9b153c7d778b7b2f678bb15ae1bade81f5e54f190db1b2ff1d911fbd29`
and the standard V2 `d926a88d875de397787c69c70b396817dd6cf5aa36a9b0ba5537ff4d690e686b`.
The independent PocketIC executable SHA-256 was
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.

The example admits one optional child call, one controller, one initial
install and a second deployment. It excludes unrelated version bumps,
callback incompatibility, live network traffic, deleted contexts,
uninstallation, fees, time slicing details and transport uncertainty.
The caller supplies decoded arguments, valid code and the resource check.
A management decision does not establish what a waiting client observed.
These checks do not prove an application migration or replica conformance.
