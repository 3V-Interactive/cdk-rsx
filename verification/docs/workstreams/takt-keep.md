# Takt and Reactor queued-reply KEEP

The [bounded check](../../proofs/takt-keep/cases.rs) asks whether two calling
nodes from distinct workflow namespaces can cross one paused KEEP boundary.
The nodes deliberately share their local execution, node and visit numbers.
Each owns a different address, producer and route. Both replies have arrived
in the same Reactor inbox. Neither has been deposited into its completion.

## What runs

The [runner](../../tools/takt_keep.py) selects complete
[Takt engine](../../../cdk-rsx/crates/cdk-rsx-takt/src/engine.rs) methods
`pending_upgrade`, `key` and `work`. It also selects the complete
[Reactor](../../../cdk-rsx/crates/cdk-rsx-reactor/src/transport.rs) methods
`check_queued_reply_upgrade`, `check_queued_replies` and
`has_outbound_or_event_work`, plus the SDK priority ranks. It inserts the
[Takt runtime](../../../cdk-rsx/crates/cdk-rsx-takt/src/runtime.rs) drain,
accounting and pause guards into a two-driver caller. The caller supplies
the dispatch pause observation directly and invokes the engines in fixed
namespace order. It moves the two emitted reply owners into a fixed array for
Reactor. If the preceding guards accept a different number, the check panics
and verification fails.

The [fixture](../../proofs/takt-keep/context.rs) supplies one running execution
and one node per engine, matching version and signature, one control lane per
peer, and a single readable reader version. The two address IDs index
two-slot maps. Removal consumes an entry. Repeated removal returns nothing.
Small distinct labels stand for principal and route equality. This check
relies on those observations and on successful reads. It does not exercise
the production map implementation, codecs, controller or registration logic.

## Claim and controls

The positive assertion requires acceptance **exactly when no fault is selected**.
Each call has 16 independent fault bits for wrong namespace, uncertainty,
attempt or retry state, lost wake, active physical work, address mismatch,
missing watch or completion, fenced or deposited completion, wrong producer,
absent frame, incorrect reply ID or route, and expired outcome. Eight more bits
vary live callbacks and permits, physical counts, dispatch pause, outbound work,
Reactor activity, and logical or pending counts. Peer traversal can reverse.
All combinations of these inputs are in scope. No premise filters the inputs.

Six covers require acceptance in both orders and rejection for duplicate
reply IDs, a missing frame, uncertainty and an active callback in isolation.
The negative case supplies two frames with one wrong route. The real gate
must return the unmatched-inbox error. Only the claim that the two frames
suffice may fail.

Run `python3 -B verification/tools/takt_keep.py all` from a clean checkout
with the reviewed Kani installation. The [manifest](../../tools/takt_keep.toml)
pins the four SDK inputs and the fixture. The runner checks source obligations,
diagnostics and the complete report for each harness. It retains ordinary
safety and unwinding checks with a 90-second limit per harness, an unwind
bound of four and a separate bound of 65 for the byte comparison of the
16-element retry array. Source admission alone runs no solver.

This finite native64 result concerns constructed snapshots at admission.
It does not establish how those states arise, retry bytes, scheduling,
watch reconstruction, post-upgrade delivery, persistent layout or IC rollback.
