# Restore can rewind the sender alone

A stopped sender had a pending payment in a backup. After restart the
receiver paid once and the sender marked the operation complete. Both
parties were idle. Restoring the sender brought back the pending operation
and left the payment in place. Stopping both sides would still leave two
different points in the business history.

In two fresh [PocketIC rehearsals](../../../../tests/pocketic/ic-snapshot/README.md),
the receiver saw the same operation twice. With its receipt it applied
one effect. The control disabled that check and applied two. The sender
recovered its old heap and stable memory but retained its newer global
timer. The complete observations were identical across runs.

## Evidence

Paths refer to the [pinned checkouts](../../../../verification/tools/ic_services.toml).

- The [management interface](https://docs.internetcomputer.org/references/ic-interface-spec/management-canister/#ic-load_canister_snapshot)
  and `management-canister.md` lines 911–953 and 1058–1077 separate
  authority over the source and destination from read visibility. A load
  may target another canister on the same subnet. Stopping is a client
  precaution.
- `abstract-behavior.md` lines 3450–3507 and 3611–3730 preserve the live
  timer for an ordinary snapshot. An uploaded snapshot has different
  rules. Loading restores the saved code, memory, chunk store and certified
  data, increments the target's current version and leaves outstanding
  work outside the saved user image.
- In the replica, `rs/replicated_state/src/canister_state/canister_snapshots.rs`
  lines 299–344 record the image. In `rs/execution_environment/src/`,
  `canister_manager.rs` lines 2104–2196 check capacity and replacement.
  Lines 2256–2357 validate both sides. Lines 2492–2614 install the
  restored image into the target's cloned system state and apply uploaded
  timer metadata only for an upload. Lines 2624–2676 check listing and
  deletion. `execution/common.rs` lines 376–390 and 516–677 distinguish
  controller, viewer and exceptional subnet authority.

## Application rule

Keep the source canister and snapshot ID together. After loading, compare
against a separate authority for pending operations. Preserve a payment
key and its immutable expiration across recovery. If B can itself be
restored, A cannot assume that B still has its receipt. A restore protocol
must first reestablish the receipt history or prevent replay while any
pre-restore operation could still be accepted.

[ICSnapshot](../../../../verification/targets/ic/ICSnapshot.tla)
projects one ordinary application subnet, live controller checks, opaque
images, callbacks and distinct snapshot IDs per source. It excludes
uploads, optional uninstall during take, fees, privileged cloud admins,
and the internal representation of Wasm images. Resource checks enter as
one decision. [SnapshotDesk](../../../../verification/targets/ic/examples/SnapshotDesk.tla)
has 22 states, nine witnesses and eight designated faults. It fixes a
single operation and a single backup slot. The version step between
observations is illustrative. The installed comparison checks increase,
without relying on an exact increment across multiple calls.
