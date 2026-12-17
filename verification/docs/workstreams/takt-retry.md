# Takt retry, binding and reconciliation

A failed remote call leaves two questions for an app. Can Takt publish another
attempt? Does the peer still remember the original operation? This
[bounded check](../../proofs/takt-retry/cases.rs) answers the first question
for one task. The peer owns the second.

For an uncertain `Reconcile` task, both manual and scheduled retries are blocked.
Resolving the saved task records a known result and fences late replies through
that attempt. A matching Reactor mailbox can still be found after a timeout.
Removing the mailbox alone leaves the task uncertain.

For `Idempotent`, Takt uses a strict deadline. Given `Some(until)`, the
scheduled time and actual dispatch time must each be earlier than `until`.
A retry can therefore be scheduled successfully and then refused at dispatch.
The harness checks one nanosecond before, exactly at and one nanosecond after
expiry. It also checks saturation at the largest `u64` timestamp.

**A missing deadline permits replay in the SDK.** An app needs independent
evidence that the peer deduplicates the same key and payload across every
permitted retry. If a peer evicts a receipt at time `T`, show that a delayed
duplicate cannot cause another business effect at or after `T`. A check on local dispatch
time alone does not bound delivery time. Missing retention or delivery evidence
leaves the peer claim unresolved. The request's own `expires_at` field is
preserved independently of the task's `safe_until` policy.

## Checked paths

| Harness | SDK behavior and observations |
| --- | --- |
| `manual_admission` | Vary safety, deadline, uncertainty, outstanding address, phase and key version. Require `resume` to queue only eligible work. Preserve the request and attempt while resetting the 16 retry counters. |
| `manual_refinement` | Start one saved call. Reach a blocked task through timeout or an unknown reply. Compare `resume` and ready publication with the decision table checked against the compiled-policy retry model. |
| `automatic_admission` | Vary the selected rule index, retry count, limit, current time, deadline, safety, uncertainty and outstanding address. Compare `consume` with a widened time calculation. Check the precise wake, counter update and pause reason. |
| `saved_retry` | Prepare, publish, time out, consume, wake and release one native call. Vary dispatch across expiry. Compare all fields and eight symbolic argument bytes even when another request is supplied. The logical key stays fixed and the physical attempt increments. |
| `reconcile` | Start a native call and deliver either a timeout or an unknown reply. Check both retry paths, reject a stale resolution and record an explicit success or failure. Reject a late success for the resolved attempt. |
| `address_binding` | Attach one Reactor address, reject overwriting it and time out with that address outstanding. Vary the entire target and definition signature. Require exact mailbox binding before the read and check address removal separately. |

The manual and automatic admission cases construct candidate rows. The other
cases execute successive transitions from an existing running execution
with a ready node and no task. The [runner](../../tools/takt_retry.py) imports
complete [engine](../../../cdk-rsx/crates/cdk-rsx-takt/src/engine.rs) methods
including `retry_candidate`, `resume`, `consume`, `start_call`, `wake_node`,
`exit_physical`, `apply_reply_to` and `resolve`. It also imports the remote task
initialization, replay and saved-request branches of `process` and the binding
checks of `receive_address` up to the mailbox read. The
[request and backoff](../../../cdk-rsx/crates/cdk-rsx-takt/src/types.rs)
methods, [target](../../../cdk-rsx/crates/cdk-rsx-takt/src/driver.rs) and
[selected retained types](../../../cdk-rsx/crates/cdk-rsx-takt/src/memory/v1.rs)
come from the same pinned source.

## Bounds and trusted inputs

The [fixture](../../proofs/takt-retry/context.rs) supplies one running execution,
one remote task, one outstanding wake, single-entry queues, one native physical
slot and available runtime capacity. It uses successful row reads and writes,
a last-event trace sink and value copies for retained handles. A principal is
a byte and a route is a 64-bit equality label. Input and error values fit in
one byte each. Requests have already passed size admission. The fixture
supplies a generated rule with a one-millisecond delay, multiplier one and
pause on exhaustion. The manual refinement also covers an absent rule.
The scheduled check ranges over all 16 valid
indices and all `u32` counts and limits. Leaving the modeled pause or retry
path returns an error that fails the harness. No verifier assumption filters
the inputs.

The result covers native64 Rust control flow. It excludes generated rule
selection, bulk execution retry, handler calls, variable-length buffers,
persistent layouts, allocation, real driver scheduling, mailbox contents,
Wasm, peer execution, arbitrary histories and IC semantics. The accounting
check observes Takt's local counters with a finite runtime. It does not prove
global permit conservation. See the [queued-reply KEEP check](takt-keep.md)
and [asynchronous delivery model](async-delivery.md) for separate claims.

## Import one manual admission guarantee

Use `cdk-rsx prove` with `--takt-producer <checkout>` to check
`TaktManualNoBlindRetry` version 1. Supply a clean, trusted SDK checkout
with the [pinned verifier](kani-provenance.md) already provisioned. The CLI
ships the proof inputs. The checkout supplies the isolated verifier and a
fresh result directory for each run. Rechecking an earlier app report runs
the producer again.

The [caller check](../../../cdk-rsx/crates/cdk-rsx-cli/src/prove/producer.rs)
matches both Takt source trees to the reviewed crate digest, checks the four
extracted SDK files directly and compares every proof and runner dependency
with the CLI's embedded bytes before starting Python. It requires the complete
compiled participant set for the selected workflow, matching node numbers,
JSON pointers and contracts, saved-request transports and at most 16 retry
rules. Missing participants, remote handlers and opaque policies prevent
import. The full retry template must match the reviewed digest and the
locked generator. The specialized file must bind each remote to its compiled
mode. A CLI argument naming a safety mode cannot supply these facts.

The [manifest](../../tools/takt_retry.toml) lists the accepted slots for
each mode. Slots 0, 1, 2 and 3 mean no saved deadline, before it, at it and
after it. Add four for a live Reactor address. ReadOnly accepts 0 through
3, Idempotent accepts 0 and 1, and Reconcile accepts none.

1. Kani stages that table as Rust constants. The harness selects a symbolic
   workflow step, mode and eight argument bytes. It starts attempt one at
   time zero with an absent or positive deadline. A live address blocks at
   timeout even with budget left. Otherwise the harness consumes a timeout
   or unknown reply with no rule or a selected rule that cannot schedule.
   An unaddressed read needs an exhausted rule and pause. The harness checks
   the resulting task, calls `resume` with its exact key at or after the
   observation and checks both its return value and the ready queue against
   the table. Pending refusal must preserve the complete saved task.
2. TLC checks the same table in
   [TaktManualGuard](../../proofs/takt-retry/TaktManualGuard.tla). For each
   compiled remote it enumerates 24 manual inputs across pending address,
   deadline presence, budget and three time classes. It checks `CanIssue`,
   takes the generated `Retry` action and checks the resulting phase,
   `issuedAt`, `NoBlindRetry` and pending preservation. Each remote must
   contribute 48 distinct states. This local guard check includes inputs
   that a particular route or transport might never produce. The regular
   bound safety check must also pass.
3. The runner must freshly verify the Rust harness, produce the designated
   blind-replay counterexample and revalidate both original runs. The report
   records commit, source hashes, tool identity, target and scope. The
   run-specific paths, durations and checkpoint seals are in
   `producer/runs.json` alongside the repeatable result.
   A missing tool, timeout or mismatched source leaves the import unresolved.

Here `Issued` represents permission to queue manual work. The native claim
ends at that queue. It cannot establish physical dispatch or a peer effect.
The application still needs evidence that its actual routes, requests,
resources and installed bindings satisfy the fixture conditions. The
translation from the native fixture to compiled Wasm remains open.

## Reproduce and recheck

Run `python3 -B tests/verification/run.py test_takt_retry test_takt_retry_composition` for the admission
tests. From a clean checkout with the reviewed Kani installation, run
`python3 -B verification/tools/takt_retry.py all`. Select `compose` to run
just the producer pair without the downstream model and caller checks.
The two negative suites
must each fail exactly one named assertion. One permits blind replay of an
unknown `Reconcile` call. The other permits scheduling exactly at expiry.
Both require the preceding setup assertion to succeed.

The [manifest](../../tools/takt_retry.toml) pins the SDK inputs, fixture and
harness selectors. The runner retains safety and unwinding checks with an
unwind bound of six and a byte comparison bound of 65 for 16 retry counters.
The five-harness positive suite allows 360 seconds per harness for the
reconciliation path. The downstream manual pair and the scheduled negative
control retain 180 seconds per harness. A timeout fails qualification.
The runner checks the original diagnostics, assertions
and covers, seals the run, then repeats admission with
`revalidate(output, suite, digest)`. A consumer supplies the reviewed seal
digest and must match the checkout, SDK tree, staged source, tool closure,
environment, command and complete result. Source admission alone runs no solver.
