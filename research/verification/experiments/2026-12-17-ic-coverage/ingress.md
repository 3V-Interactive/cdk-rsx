# An inspection hook cannot grant publication rights

An editor submits a document for review. A node accepts the request using
an older copy of the permission list. The [desk](../../../../verification/proofs/app-kit/IngressDesk.tla)
checks the editor again on entry and after the review. The inspector
cannot reserve a slot or pass an authorization flag through memory.
A canister can call the update without going through inspection.

The request's `ingress_expiry` limits the start of processing.
`ic0.msg_deadline()` returns zero on ingress and its callbacks. In the
`NeverLate` schedule the update starts at the expiry boundary and the
callback publishes later. The application uses its own exclusive deadline
for publication. `NeverPastCutoff` reaches a refusal at that deadline.

## What the sender can know

An individual node can refuse or lose a submission before the subnet
records anything. A certified `processing` status can describe a paused
execution with no committed application change yet. A review callback
can publish and explicitly reject in the same committed turn. The
sender then sees `rejected`, just as it could after a trap that discarded
the publication. Under memory pressure, `done` can replace an answer
before the request expires. It still prevents re-execution of that ID.
Later the whole entry can disappear, leaving an absent path even for a
successful request.

The [ingress library](../../../../verification/proofs/app-kit/ICIngress.tla)
tracks one request ID. The example uses
[certified lookups](../../../../verification/proofs/app-kit/ICCertification.tla)
for a fresh direct certificate. Only a verified, typed refusal allows a
replacement request. A deployed app must establish this refusal contract
and handle uncertain outcomes with an application receipt or reconciliation.

## Sources

The review began at `9b79e9c5c3ad11121607aadaada39a79f8930659`,
SDK tree `9881a0c4751c6f30309c671e620188b1f267d971`.
The pinned interface describes
[inspection](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/canister-interface.md#L487-L508),
[deadlines](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/canister-interface.md#L443-L447)
and [status visibility](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/https-interface.md#L41-L111).
The abstract rules separate
[submission](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/abstract-behavior.md#L761-L887),
[starting or refusing a queued call](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/abstract-behavior.md#L923-L987)
and [response cleanup](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/abstract-behavior.md#L4268-L4333).

Paths below start in `/srv/shared/ic/rs` on the instrumented checkout at
base `49a94778d9aff90139cadc4f9c14b98b2aae42a4`. Line numbers refer to
that working copy.

- Under `execution_environment/src/`, `execution_environment.rs` lines
  3734–3888 and `execution/inspect_message.rs` lines 18–115 run the hook
  before consensus on a clone and discard its output state.
  `embedders/src/wasmtime_embedder/system_api.rs` lines 1376–1383 and
  2790–2818 enforce exactly one accept for a successful hook.
  `ingress_manager/src/ingress_selector.rs` lines 432–464 and 533–680
  validate the proposal independently without rerunning that hook.
- `messaging/src/scheduling/valid_set_rule.rs` lines 143–208 and 343–359
  suppress known IDs. Under `execution_environment/src/`, `scheduler.rs`
  lines 859–899 reject queued messages when the clock exceeds expiry.
  `execution/call_or_task.rs` lines 274–311 and `execution/common.rs`
  lines 145–202 and 221–239 cover paused, unanswered and completed calls.
- `replicated_state/src/canister_state/system_state/call_context_manager.rs`
  lines 394–403 return no deadline for ingress.
  `embedders/src/wasmtime_embedder/system_api/sandbox_safe_system_state.rs`
  lines 1050–1053 select the zero sentinel from
  `types/types/src/messages/inter_canister.rs` line 44.
- `replicated_state/src/metadata_state.rs` lines 1882–1936, 1978–1994
  and 1996–2057 enroll terminal entries, prune strictly after the
  scheduled time and shed response data independently. The reviewed
  implementation schedules pruning five minutes after the terminal
  transition (`limits/src/lib.rs` line 17). Applications cannot assume
  that duration for retaining the response payload.

## Checks and boundaries

TLC 1.7.4 reached 8,882 distinct states. Eleven witnesses and twelve
faults each violated the intended invariant. The example uses one fixed
request ID, one revocable role, one review and ticks 0–4, with one tick
representing the replica's maximum ingress TTL. It assumes a valid
envelope, installed funded service on the execution path, ordered time
and verified certificate inputs. It omits arbitrary endpoint faults,
cryptography, fees, migrations and progress guarantees. It follows
the abstract terminal cleanup rule and models expired queued work as
a system rejection. It does not explore silent disappearance of a
received request before processing.

Two fresh [installed runs](../../../../tests/pocketic/ic-ingress/README.md)
gave identical reports. All seven entry and publication observations
matched the TLC projections. The local binary exercised a fixed
controller and one subnet independently of the source checkout. WABT
1.0.36 produced Wasm SHA-256
`5dd5c711ee2f3d766d92c32c4da272aed763dab87a1af6ed231d98cc768c5160`.
PocketIC SHA-256 was
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
