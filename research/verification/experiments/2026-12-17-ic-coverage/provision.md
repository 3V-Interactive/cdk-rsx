# A factory can lose a child ID after successful creation

A factory sends `create_canister`. The subnet allocates an ID and keeps
the funding. The factory's callback traps before its registry records
that ID. Retrying the same arguments can create a **second** canister.
The model's safe factory holds the request and only adopts a recovered
ID with evidence binding the original creation to that ID. A matching
controller list alone would be insufficient.

## Service rules

I compared the management interface and abstract behavior with
`/srv/shared/ic` at base `49a94778d9aff90139cadc4f9c14b98b2aae42a4`.
The harness started at `9b79e9c5c3ad11121607aadaada39a79f8930659`,
SDK tree `9881a0c4751c6f30309c671e620188b1f267d971`. Replica line numbers
refer to the local working copy, which includes cost instrumentation.
Paths in this section are relative to `rs/execution_environment/src/`
unless otherwise stated.

- [Creation](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/management-canister.md#L32-L52)
  creates a running empty target. Omitting controllers makes the sender
  its sole controller. An explicit list replaces that default, even if
  empty. The list has at most ten entries before duplicate elimination.
  See `canister_manager.rs` lines 491–512, 625–696, 1398–1443 and
  1497–1535 and `rs/config/src/execution_environment.rs` lines 165 and
  384. The replica deducts its creation fee, can reserve storage cycles
  and returns no attachment on success. A rejected creation returns
  the attachment. The [abstract transition](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/abstract-behavior.md#L1684-L1836)
  accounts explicitly for reservation. Supply the actual fee separately.
- `canister_manager.rs` lines 164–174 and `execution_environment.rs`
  lines 1084–1119 restrict ingress creation to effective subnet admins.
  `ic00_permissions.rs` lines 29–36, 98–120 and 151–188 distinguish
  local or NNS canister creation from remote settings and delete calls.
  The free schedule matters for admin eligibility. See
  `rs/replicated_state/src/metadata_state.rs` lines 406–416. Lines
  869–913 commit an allocated ID only on success.
- For [settings](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/management-canister.md#L162-L170)
  on the modeled application subnets, only current controllers qualify.
  A rented subnet admin who gave the DAO sole control cannot reclaim
  it with `update_settings`. Omitted fields keep
  their current values. See `execution/common.rs` lines 590–622 and
  `canister_manager.rs` lines 435–512 and 530–552. A later resource
  failure restores the prior settings. Execution charges can survive
  this restoration (`execution_environment.rs` lines 732–820).
- [Deletion](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/management-canister.md#L452-L458)
  requires a controller or effective admin and a stopped canister. The
  replica also refuses self-deletion and nonempty input or output queues.
  The target's unspent and reserved balances disappear. The delete
  request's own attachment travels back in its response. See
  `canister_manager.rs` lines 1182–1245 and `execution_environment.rs`
  lines 1337–1360. Remove associated snapshots and execution state when
  composing this rule with other models.

## Sender version and recovery

For ordinary calls to `aaaaa-aa`, the replica routes creation to the
sender's subnet. The decoded target selects the subnet for settings
and deletion. See `rs/embedders/src/wasmtime_embedder/system_api/routing.rs`
lines 64–74, 89–95 and 112–120. In that directory,
`sandbox_safe_system_state.rs` lines 390–401, 461–480 and 552–592 check
the optional sender version when pushing calls. It checks the **sender**
at dispatch. It cannot protect against later changes on the target.

A mismatched version fails the [abstract commit condition](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/abstract-behavior.md#L1386-L1389).
The reviewed replica can instead enqueue a local rejection
(`sandbox_safe_system_state.rs` lines 345–364 and 584–592). The
[provisioning library](../../../../verification/targets/ic/ICProvision.tla)
distinguishes both outcomes. Neither routes the invalid request.

## Checks and boundaries

[ProvisionDesk](../../../../verification/targets/ic/examples/ProvisionDesk.tla)
checked 236 states, twelve reachable scenarios and nine designated faults
with TLC 1.7.4. The paid example sends twelve units. Two go to the
creation fee and one to storage reservation. Deleting the child discards
ten. A separate rented application subnet with a free schedule admits
admin creation. Its admin cannot change a delegated child's settings
but can stop and delete the child. This excludes cloud engines, where
an admin has wider powers including settings changes (see
`execution/common.rs` lines 494–498, 524–528 and 571–573).

This finite factory has one application request, at most one retry in
the fault, one controller or allocation change and one delete attempt.
It assumes a truthful external evidence classification. It supplies no
IC lookup by business key and makes no claim that recovery is always
possible. The caller supplies fee, reservation, resource availability,
queue occupancy and current authenticated identities. Settings cover
controllers and compute allocation. The model omits the provisional
API, exact pricing, migration, changing admins, code installation and
automatic cleanup of orphaned canisters. No live operations or installed
replica comparisons were performed for this model.
