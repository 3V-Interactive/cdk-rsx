# A failed update can leave readable logs

A canister prints a line and traps. Its application write rolls back.
The debug line and trap text can both remain in its logs. If a
controller later makes those logs public, a new reader can retrieve
the old entries. Revocation can stop future reads from a replica that
has seen the change. It cannot delete copies already made.

Use fixed diagnostic tags and review the contents of trap messages,
including assertion failures. Review who can read status before putting
values into canister environment variables. A viewer who can read status
can retrieve those values even with no permission to fetch logs.

## What survives a trap

I compared the [log method](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/management-canister.md#L1079-L1115)
and [abstract execution rule](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/abstract-behavior.md#L1386-L1493)
with `/srv/shared/ic` at base `49a94778d9aff90139cadc4f9c14b98b2aae42a4`.
The harness started at `9b79e9c5c3ad11121607aadaada39a79f8930659`,
SDK tree `9881a0c4751c6f30309c671e620188b1f267d971`. Replica line
numbers refer to the local working copy, which includes cost instrumentation.

The abstract execution rule appends logs in the return branch and leaves
the trap branch underspecified relative to the method description and
replica. [ICVisibility](../../../../verification/targets/ic/ICVisibility.tla)
follows the replica for an executed message with sufficient resources.

- `rs/embedders/src/wasmtime_embedder/system_api.rs` lines 1695–1844
  and 1929–1944 record debug output and synthesize entries for explicit
  or Wasm traps. Non-replicated and composite queries do not persist
  these entries. A replicated query can persist logs even though it
  discards Wasm writes. A successful update that calls `msg_reject`
  commits its application writes.
- `rs/execution_environment/src/execution/call_or_task.rs` lines
  680–739 and `execution/common.rs` lines 895–930 and 1024–1080 apply
  system changes separately from Wasm state. In the embedder,
  `system_api/sandbox_safe_system_state.rs` lines 495–500 append the
  delta log. Other failures, such as a late reservation error, lie
  outside this execution case.
- `rs/replicated_state/src/canister_state/system_state/log_memory_store/`
  contains `mod.rs` lines 372–415 and `ring_buffer.rs` lines 238–320.
  Fetching without a filter returns the newest records that fit.
  A filtered read starts with the oldest matching record and fills
  forward. Both index and timestamp filters use half-open ranges.
  Paginate by index because two lines can share a timestamp. An
  evicted entry cannot be recovered by paging.

## Who sees which data

The following paths are relative to `rs/execution_environment/src/`.
The model assumes correctly routed, authenticated requests, a present
canister and an installed module.

| Interface | Modeled disclosure |
| --- | --- |
| [canister_info](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/management-canister.md#L364-L373) | Any caller on an allowed route can read controllers, module hash and requested bounded history. |
| [canister_status](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/management-canister.md#L255-L323) | Controllers, self, effective admins and status viewers can read settings including environment values. Public status grants everyone access. |
| `fetch_canister_logs` | Controllers and log viewers can fetch retained records. Public logs open this to everyone. Self and ordinary rented-subnet admins get no automatic permission. |
| [canister_metadata](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/management-canister.md#L404-L423) | Replicated canister callers can read public sections. A private section appears missing to an unauthorized caller. |
| [HTTPS metadata path](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/https-interface.md#L321-L331) | A private section requires an actual controller. An unauthorized request is forbidden. A missing section passes this path check. |

`canister_manager.rs` lines 126–127, 179–225 and 979–1104 cover ingress,
status fields and custom sections. Among these management reads, only
status accepts user ingress. Users can query status, info and logs.
Composite calls can query these on their own subnet. See
`query_handler/subnet_query.rs` lines 39–103. Replicated canister
log reads use the feature switch in `execution_environment.rs` lines
2038–2088, enabled by default in `rs/config/src/execution_environment.rs`
lines 14, 343–344 and 429. Both paths use `canister_logs.rs` lines
18–80 and 126–136.

`execution/common.rs` lines 394–417, 494–528, 571–611, 632–675 and
730–749 distinguish the permissions. Cloud engine admins receive wider
management access, including private sections and logs. The HTTPS path
checks controllers directly in `rs/http_endpoints/public/src/read_state.rs`
lines 449–464 and 598–635. The model distinguishes path permission from
verification of a returned certificate.

## Checks and boundaries

[VisibilityDesk](../../../../verification/targets/ic/examples/VisibilityDesk.tla)
checked 202 states, ten reachability witnesses and thirteen designated
faults with TLC 1.7.4. The example uses six roles, five access profiles,
six routes, four execution modes, three completion kinds and a
three-unit log. One fault prints private input. Another includes it
only in the trap text. Each violates the privacy invariant when a
guest reads the retained entries.

The application supplies the data classification, serving policy,
per-record storage and response costs after truncation, and available
budgets. The check covers a fixed trace of visibility changes and
eviction. It does not infer a production byte bound, cover reinstall
or log resizing, establish replica freshness, prove noninterference,
or cover other disclosures such as reject text. No installed-replica
comparison was run for this model.
