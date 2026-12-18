# IC message boundaries and callback execution

A rejected call can have a committed peer effect. In one execution the
peer writes, initiates a downstream call and suspends. Its final callback
traps. That callback loses its writes. The earlier effect survives, even
if the sender has already handled a timeout. An app that retries on every
rejection can execute the business operation twice.

## Sources and scope

This review started from harness `cab834a0d9e52315a5ea296efb6f0abbed402aeb`,
SDK tree `90872b46bcab37d0d5551c76081bf71413d4d98a`. I compared
the [System API](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/)
and [abstract behavior](https://docs.internetcomputer.org/references/ic-interface-spec/abstract-behavior/)
with the local replica at `/srv/shared/ic`. The [manifest](../../../../verification/tools/ic_protocol.toml)
pins both raw documents at `dfinity/developer-docs@5f3d36255d60e6eab4ff1127643b394bd63e7beb`
and the eight replica files as read.

The replica base was `49a94778d9aff90139cadc4f9c14b98b2aae42a4`. Its working
tree contained local changes. I checked the relevant diffs against that
base. The three files `common.rs`, `queues.rs` and `call_context_manager.rs`
matched. The other five included profiling or cost instrumentation.
A clean checkout of the base alone will fail the full byte comparison.
I inspected source only. This review does not identify a running replica or
PocketIC build, execute the Rust, or establish a refinement proof.

## What the code does

Paths in this section are relative to the replica root.

- In `rs/embedders/src/wasmtime_embedder/system_api.rs`,
  `ic0_call_perform` and `push_output_request` distinguish immediate refusal
  from successful enqueue. Failure returns the payment and a nonzero
  status. `take_execution_result` drops unfinished call construction.
  A dispatched request still needs the containing message to commit.
- Under `rs/execution_environment/src/execution/`, `call_or_task.rs` applies
  changes through `common.rs::apply_canister_state_changes`. The latter
  stages changes and restores state on failure. A business error returned
  normally or an explicit reject can commit writes. A trap in the same
  message discards them. Execution costs are separate. Timer execution
  prepays before clearing the one-shot alarm in `call_or_task.rs`.
- In `rs/replicated_state/src/canister_state/system_state/call_context_manager.rs`,
  `CallContextManager::on_canister_result` (lines 525–578) keeps the
  unresponded context open while callbacks remain, including after a
  callback error. An error on the last outstanding callback can result
  in `Fail`. The earlier message and any cycles accepted in it remain
  committed. The example uses just one downstream callback.
- In `rs/replicated_state/src/canister_state/system_state.rs`,
  `time_out_callbacks` can enqueue a synthetic best-effort `SYS_UNKNOWN`
  with zero refund. The callback lookup discards late best-effort replies.
  In the same directory, `queues.rs::try_push_deadline_expired_input` and
  `push_input` guard against duplicate inputs. In the model a response
  eligible for expiry is still in transit. Expiry does not replace a
  response already selected for the sender.
- In `rs/execution_environment/src/execution/response.rs`,
  `handle_wasm_execution_of_response_callback` and
  `handle_wasm_execution_of_cleanup_callback` discard a failed callback's
  tentative changes and run optional cleanup on the prior image, without
  another application turn in between. An unrelated update before the
  callback remains visible to cleanup.

## Where the replica adds a failure path

The pinned specification reserves `MAX_CYCLES_PER_RESPONSE` for response
execution. It does not spell out a later adjustment for a change in cost.
In `rs/cycles_account_manager/src/cycles_account_manager.rs`,
`adjust_prepayment_for_response_execution` recomputes the charge with the
current price and Wasm mode. If the sender cannot fund the increase,
`execute_response` in `response.rs` (lines 1339–1360) can finish early after
refund processing, before invoking either Wasm closure. The application
can retain a reservation even after the IC consumes the response. A
deleted call context follows a separate validation path outside this example.

Treat executable callbacks as an explicit assumption in models that rely
on cleanup for progress. The two delivery models assume this. The cluster
also assumes successful cleanup. Neither proves recovery after a skipped
callback. The [call model](../../../../verification/docs/workstreams/ic-protocol.md)
checks this replica branch independently of the specification mappings.

## Evidence

I ran the direct runner with both source directories and the pinned TLC
1.7.4 JAR. Both source verification flags were true. All 59 cases passed.
The three full searches reached 144 distinct call states, 43,931 cluster
states and 36,767 contention states. TLC found 34 required witnesses and
22 designated mutation failures. Among them, the new controls detect
rewinding the peer, redelivering a late result and running cleanup after a
skipped callback. The 17 IC protocol and asynchronous delivery tooling
tests passed. These finite checks cover the stated schedules and abstract
resource choices. They do not establish deployment reachability, exact
cycle costs or automatic recovery of an application's stranded reservations.

## Cycle attachments

The System API stages accepted cycles. A trap resets the cycle balance
change and call context withdrawal in `take_system_state_modifications`
(lines 1817–1844). The system applies the response refund in
`response.rs::apply_initial_refunds` before executing the caller callback.
The matching regression tests start at lines 6010 and 6070 of
`rs/execution_environment/tests/hypervisor.rs` in the replica base.
They cover callee and callback traps. The local source review and the
installed probe are independent checks.

A queued outgoing request can expire before dispatch.
`queues.rs::generate_timeout_response` returns the payment with
`SYS_TRANSIENT`. A synthesized `SYS_UNKNOWN` has zero callback refund.
In this checkout `queues.rs::on_inbound_message_dropped` can enqueue a
distinct refund for a dropped inbound request or response. The application
cannot rely on the amount or timing of separate credits. The
[model](../../../../verification/docs/workstreams/ic-cycles.md) uses an
unconfirmed remainder and allows the peer to execute after the caller
handles the unknown result. This respects the limits of
[properties 9–11](https://docs.internetcomputer.org/references/message-execution-properties/#property-9).

The [Wasm probe](../../../../tests/pocketic/ic-cycles/README.md) used
WABT 1.0.36 and PocketIC 16.1.0. Its eight observations matched TLC
including full refund after a trap in the accepting turn, partial
refund after a later trap and preserved credit despite caller or cleanup
failure. Changing acceptance to five billion while expecting four caused
the installed check to fail. The two repeated probe runs produced identical
reports. These hashes identify the binaries separately from the source
snapshot reviewed above.

| Artifact | SHA-256 |
| --- | --- |
| PocketIC server | `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6` |
| Installed probe Wasm | `70a4968e690e9a1cd9efe71ccd5984aa797f8c03f5fdbe555afef2c786b0c90e` |

## Downstream design rehearsal

The [payment example](../../../../verification/docs/workstreams/peer-payment.md)
initially allowed a direct retry to overtake a request delivered to
the same ledger. [IC property 3](https://docs.internetcomputer.org/references/message-execution-properties/#property-3)
rules out this witness. The revised 1,143-state model permits the retry
to be sent while the original is outstanding. The first call can drop
or execute first. An ordering mutation must fail. An independent control
requires a late success and an observed duplicate. Changing the timestamp,
releasing on expiry or refunding on a caller trap breaks safety.

The [transfer](../../../../verification/docs/workstreams/icrc-ledger.md)
and [archive](../../../../verification/docs/workstreams/icrc-history.md)
exercises expose provider choices that an app must check. The ledger
window for older transfers differs from the suggested window plus drift.
The generic value helper encodes positive signed 64 differently from
the ICRC-3 signed-integer rule. The ledger uses a separate block hashing
path. Neither observation establishes how a deployed ledger behaves.
The examples stay outside the SDK inventory.

## Packaged rehearsal

I staged 67 local crate archives from harness
`bf5f9d7f324d53b4a8ef59ef09aed5ea767b4582`, SDK tree
`f4875a14d46415b29a2b29baa29a67996343d463`. The table records the
SHA-256 digests for this trial. The packaging check used
`cargo package --no-verify` and an offline, locked debug installation
of the CLI from those archives. It did not qualify every crate for
release or publish any packages.

| Input | SHA-256 |
| --- | --- |
| SDK source archive | `5be5e7bfd91ef28e129df4c87d81b75cf761d25fa51cd4f75261e09ff210ff5e` |
| SDK source manifest, 2,126 entries | `d2a92ea86c5a076d3cbb8830cd0f81da30bcb4e3b635e5975ac6c6412c847d50` |
| CLI crate 0.1.5 | `7ba3b6e6be14466c93a233b659fcf1b6980a97617a86ecee080e836f55be0774` |

All 85 proof inventory entries matched the exported bytes. The SDK
archives and export excluded the provider and checkout model files.
The [packaged ticket exercise](../../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#model-a-peer-you-depend-on)
visited 11 states and reached a retry after a committed entry. Deriving
the ID from the attempt broke `Once`. A second trial supplied a separate
identity module and an unused module. Only the imported helper appeared
in the list of modules loaded by TLC. The installed CLI also reproduced
the transfer, history and payment results. The exported IC runner verified
the two documents and eight replica files and passed all 59 cases.
The exported cycle runner reached 9,433 states, seven witnesses and
seven designated violations.

The first harness run exposed a missing source audit for the payment
example. The correction at `97d27e0f205e23149f42601dd32af89f55716efa`
changed only repository checks and the test runner. The SDK tree and
exported inputs stayed unchanged.
All 178 selected tasks passed on the corrected commit, including the
1,590 verification-tool tests, 56 native CLI tests, 15 release documentation
tests, ten TLA+ tasks and both downstream trials. The installed cycle
reports from the original and corrected commits were byte-identical.
