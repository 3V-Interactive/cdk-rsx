# Keep the roster and draw identity through a random call

[DrawDesk](../../../../verification/targets/ic/examples/DrawDesk.tla)
locks two pairs of entrants, sends two `raw_rand` requests and accepts
new enrollments. The second answer can be handled first. Using the
latest draw for both callbacks or selecting from the current roster
can award a prize to the wrong entrant. A separate prize canister
checks the sending desk and records the draw ID before granting a prize.
Two draws can choose the same bit and still require separate receipts.

An organizer's bounded call can report `SYS_UNKNOWN` before or after
the service chooses bytes. A late reply cannot supply a second callback.
Another invocation creates another draw of bytes and cannot recover
the first one. This application blocks that operation. A trapped callback
can also leave the original lock in place. The model establishes no
way to recover the lost result.

## What the sources establish

I reviewed the checkout at `9b79e9c5c3ad11121607aadaada39a79f8930659`,
SDK tree `9881a0c4751c6f30309c671e620188b1f267d971`.
The [management interface](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/management-canister.md#L466-L470)
specifies a canister-only method with no input arguments. The
[abstract behavior](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/abstract-behavior.md#L3133-L3164)
specifies the blob length and return of the attached amount. It leaves
unpredictability outside the formal semantics. Other relevant rules
are [request and response ordering](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/https-interface.md#L753-L765)
and [callback registration and bounded waits](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/canister-interface.md#L561-L589).

Replica references start at `/srv/shared/ic/rs` on the instrumented tree
based on `49a94778d9aff90139cadc4f9c14b98b2aae42a4`.

- Under `embedders/src/wasmtime_embedder/system_api/`, `routing.rs`
  lines 54–74 and `sandbox_safe_system_state.rs` lines 552–574 resolve
  an ordinary `aaaaa-aa.raw_rand` call to the sender's subnet.
- Under `execution_environment/src/`, `ic00_permissions.rs` lines
  111–121 set the ordinary subnet restriction. `execution_environment.rs`
  lines 1363–1379 decode the argument list, fill a 32-byte buffer and
  return the attachment. Lines 3904–3925 construct the response.
  `scheduler.rs` lines 1379–1393 and 1529–1563 describe the generator
  and handling of postponed work. We assume no fixed delivery round.
- `replicated_state/src/canister_state/system_state.rs` lines 1434–1473
  and 2735–2772 show the synthetic unknown response and matching
  of callback ID, respondent, originator and deadline. This matching
  happens inside the system. `execution_environment/src/execution/response.rs`
  lines 1362–1395 set the Wasm callback caller to the original call's
  principal. See `replicated_state/src/canister_state/system_state/call_context_manager.rs`
  lines 382–392. An update from an organizer still sees the organizer
  as caller in its callback. Bind the callback to the saved draw.

## Checked scope

[ICRandom](../../../../verification/targets/ic/ICRandom.tla) accepts
symbolic result labels. The desk projects one bit to two possible winners
and explores all combinations, including equal labels. Only the first
call uses a bounded wait. The example starts after a committed send,
assumes a valid service route, adequate resources and ordinary subnet
operation. It covers no other system rejects, migrations, upgrades,
distribution, bias, secrecy, cryptographic implementation or fairness.
The response refund field concerns the transferred amount only.
It does not establish a balance credit after an unknown outcome.

TLC 1.7.4 reached 490 distinct states and all eight required schedules.
Eight deliberate changes violated the specified invariants, including
double issuance, a different issuer, a second callback after timeout,
reopening a blocked draw and keeping a trapped callback's decision.
These are finite model checks without an installed randomness comparison.
