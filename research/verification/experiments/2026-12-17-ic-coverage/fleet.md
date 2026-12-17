# A fleet report cannot reserve a worker

A supervisor reads a worker's cycle counters and the subnet's replica
and registry versions. By the time the supervisor acts, a competing job
can occupy the slot or an operator can revoke the lease. Neither requires
a registry change. In [FleetDesk](../../../../verification/targets/ic/examples/FleetDesk.tla),
the worker checks capacity and authority together when it grants the
reservation. `NeverBusy` and `NeverRevoked` reach both refusals.
`RelyOnCounter` and `TrustRegistry` grant unsafe reservations.

## Identity and scope

The [management interface](https://docs.internetcomputer.org/references/ic-interface-spec/management-canister/)
and [abstract rules](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/abstract-behavior.md#L4692-L4849)
separate the caller's authority from the routing decision. Paths below
refer to `rs/` under the [pinned replica](../../../../verification/tools/ic_services.toml).

- `canister_metrics` accepts a controller or an effective subnet admin.
  A public status page grants no metrics access. The reviewed implementation
  projects nine nominal cycle counters by use case and fills missing
  counters with zero. See `execution_environment/src/canister_manager.rs`
  lines 1110–1169 and `execution/common.rs` lines 578–607 in the same crate.
- `list_canisters` requires a subnet admin and takes no argument. A
  canister sees its home subnet. User queries use the effective route.
  The result contains inclusive runs of hosted IDs with holes for deleted
  canisters. There is no page cursor. Both methods accept local composite
  query calls. User ingress is supported only for `canister_metrics`.
  Treat a single replica's query response as advisory. See
  `execution_environment/src/execution/common.rs` lines 753–791 and
  `query_handler/subnet_query.rs` lines 79–103 in that crate.
- The other three methods require a replicated canister call to the
  named subnet. `subnet_info` returns the processing replica and registry
  versions. Bind the destination to the outstanding request and compare
  block heights only within a subnet. See
  `embedders/src/wasmtime_embedder/system_api/routing.rs` lines 67–74,
  201–205 and 365–368, plus `execution_environment/src/execution_environment.rs`
  lines 1997–2036 and 3541–3644.

## Three times in one response

For [subnet_metrics](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/management-canister.md#L856-L909)
at height 20, the count describes the end of block 19 and memory still
describes block 10. The count can change again before delivery.
`messaging/src/message_routing.rs` lines 1532–1543 refresh the byte gauge
every tenth round. It starts at zero. The instruction total includes
scheduler overhead and rounds up to whole millions.

Refunds can decrease the aggregate cycle figure. At certification
version 29 the state tree uses the same stored figure as the management
method. The version 30 branch switches the tree to a different counter.
The checkout selects 29 and supports 30. `NeverRefund` explores the
latter condition without assuming deployment. See
`canonical_state/src/encoding/types.rs` lines 736–755 and
`canonical_state/certification_version/src/lib.rs` lines 68–82.

## Bounded node history

The [node history contract](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/management-canister.md#L834-L854)
allows up to 60 timestamps with an inclusive start. The reviewed
replica retains 60 snapshots **including the running day** and omits that
day in its response. A caller can see at most 59 completed samples.
An earlier start cannot recover evicted history. Reusing the last
timestamp can return the same sample again.

At rollover the replica removes nodes whose two counters are unchanged.
Reappearing nodes start fresh. The example drops day 1, omits the
unchanged node on day 59, and counts one proposal on day 60 after a reset.
Use only adjacent completed rows for deltas. Preserve an unknown baseline
if the previous sample was lost. See `replicated_state/src/metadata_state.rs`
lines 2135–2167, 2207–2249 and 2286–2315.

## Checks and boundaries

[ICObservations](../../../../verification/targets/ic/ICObservations.tla)
uses decoded input validity, authenticated callers, effective admin sets
and numeric IDs. It takes raw resource counters and one sample per
observed UTC day as inputs. Combine it with delivery rules for timeouts,
refunds or callback traps. TLC checked 79 states, reached ten scenarios
and detected 17 mutations. The example has two subnet labels, one worker
reservation, two block observations and one node history. It omits wire
encoding, admission costs, arbitrary network evolution, signature checks
and installed canister correspondence.
