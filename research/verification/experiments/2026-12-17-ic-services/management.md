# A stop request can time out before the canister stops

A withdrawal still has a callback outstanding. Two authorized callers ask
to stop the vault. The first request times out while the second is pending.
The vault stays `stopping`. If the callback finishes on the next deadline,
the reviewed replica completes the second stop successfully. A concurrent
start can instead reject every unresolved stop and resume the vault.
A status read or successful stop establishes a past observation. Another
controller can start the vault before the caller acts on that observation.

## What the replica checks

I compared the [management interface](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/management-canister.md#L15-L21),
[status visibility](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/management-canister.md#L130-L139)
and [lifecycle and deposit rules](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/management-canister.md#L425-L465)
with `/srv/shared/ic` at base `49a94778d9aff90139cadc4f9c14b98b2aae42a4`.
Line numbers refer to the local working copy. The sandbox, canister
manager, execution environment, scheduler and system state have local
changes. I inspected the diffs at the relevant functions. The review
began at harness `4507930a31708f4de112f539515fdf4767fbe6fe`, SDK tree
`1351abe556bfe30ca145ee5e75cd83a966dfddcd`.

- Under `rs/embedders/src/wasmtime_embedder/system_api/`,
  `sandbox_safe_system_state.rs` lines 552–593 resolve calls addressed
  to `aaaaa-aa`. For these four methods, `routing.rs` lines 43–51 and
  112–120 select the subnet of the decoded target. Ingress extracts the
  effective target in `rs/types/types/src/messages/ingress_messages.rs`
  lines 578–596. Direct subnet addressing and composite queries are separate.
- Under `rs/execution_environment/src/`, `ic00_permissions.rs` lines
  37–73 and 98–109 allow remote subnet senders for these methods.
  `canister_manager.rs` lines 107–218 filter ingress. At execution,
  `execution/common.rs` lines 398–416, 516–608 and 673 distinguish controllers,
  effective subnet admins, status viewers and the target itself. Controllers
  and effective admins can start or stop. Self and allowed viewers can
  also read status. See `canister_settings.rs` lines 510–534 and
  `rs/replicated_state/src/metadata_state.rs` lines 406–416. A canister
  can deposit cycles without either privilege. Ingress cannot deposit.
- `canister_manager.rs` lines 878–983 and 1620–1651 implement these operations.
  `execution_environment.rs` lines 2312–2333, 2998–3026, 3085–3122,
  3988–4044 and 5030–5098 return unused attachments, hold the stop
  attachment until resolution and consume the full successful deposit.
- `scheduler.rs` lines 1673–1682 and `execution_environment.rs` lines
  5143–5203 process stopping at round end. The default timeout in
  `rs/config/src/execution_environment.rs` line 68 is five minutes.
  `rs/replicated_state/src/canister_state/system_state.rs` lines 1653–1779
  check for both empty callback and call-context sets **before** testing
  each waiter's expiry. Remaining busy at the deadline expires that
  request. New ordinary work requires a running target
  (`execution/common.rs` lines 344–356). Responses can still drain.

## What the model checks

[ICManagement](../../../../verification/targets/ic/ICManagement.tla)
separates service decisions from subsequent response delivery.
[ManagementDesk](../../../../verification/targets/ic/examples/ManagementDesk.tla)
uses one target, one open callback and its context, six one-use calls,
three rounds and a one-tick timeout. Pinned TLC 1.7.4 reached 1,364 states
and all six witnesses. Six mutations violated the intended invariants,
including expiry before drain and refunding a successful deposit. A separate
wrong-target probe stopped at the expected input assertion.

The caller supplies authenticated identities, current policy, routes,
monotone time and open work. The model assumes valid payloads, funded
execution and stable routing. Its balance tracks only deposits. It omits
fees, controller changes, migration, deletion, code installation, version
increments, transport failures and any guarantee of progress. This source
review and finite check do not verify a replica or a particular PocketIC
binary.
