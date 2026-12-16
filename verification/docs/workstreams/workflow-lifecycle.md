# Check a Takt workflow from admission

`WorkflowLifecycle` follows one admitted execution from `StartAt`. It can
check ordering across local tasks, choices, waits and remote calls. A witness
shows a possible path through the generated graph. Confirm the predicates,
handler effects, timer guards and peer behavior on the installed application.

## Try a local property

Use the [timed venue starter](../../../cdk-rsx/crates/cdk-rsx-takt/docs/timed-wait.md)
with the `Hold` wait before `Review`. Before building, create
`proof/Venue.tla` in the app.

```tla
-------------------------- MODULE Venue --------------------------
EXTENDS WorkflowLifecycle
ReviewAfterWait == Committed("Review") => Waited("Hold")
NeverReviewed == ~(phase = "Succeeded" /\ Committed("Review"))
==================================================================
```

Save the adjacent `proof/Venue.cfg`.

```text
SPECIFICATION Spec
INVARIANT ReviewAfterWait
```

Build with both files in the [CLI source snapshot](../../../cdk-rsx/crates/cdk-rsx-cli/README.md#check-a-takt-workflow-with-tlc).
Set `jar` to the [pinned TLC jar](async-delivery.md#run-the-checks) and choose
a fresh output directory.

```sh
cdk-rsx prove --build-manifest artifacts/venue.manifest.json \
  --workflow src/workflows/permit/permit.takt.json --tlc-jar "$jar" \
  --invariants proof/Venue.tla --witness NeverReviewed \
  --out-dir artifacts/venue-proof --bounded --explain
```

Check that `Coverage.log` reaches a successful review. `Application.log`
must cover the same state graph as `Lifecycle.log`. For a negative control,
change the invariant to `~Committed("Review")` and rebuild. TLC should
refute the claim when the successful review is accepted. A false deadline
calculation in Rust can still satisfy the original ordering claim.

## Read the graph and its witnesses

The [CLI generator](../../../cdk-rsx/crates/cdk-rsx-cli/src/prove/lifecycle.rs)
uses the locked generator's ordered state table, JSON edges and compiled
remote safety declarations. The [transition template](../../../cdk-rsx/crates/cdk-rsx-cli/src/prove/lifecycle.tla)
uses the [shared IC rules](ic-protocol.md) for dispatch, peer commit and
native callback rollback. `node` and the two entries of `route` use zero-based
indices. `task` is the current record in `StateData`. The table preserves the
generator's percent escapes for special bytes.

| Observation | Meaning |
| --- | --- |
| `Committed(name)` | At least one Local or Remote visit accepted an Ok result. This includes immediate preparation replies and explicit resolutions. Application data and the writes of an Err result are opaque. |
| `Waited(name)` | A Wait was armed, became due and advanced. The delay and the time of any intervening update are symbolic. |
| `route` | Most recent Choice node and selected route. Each selection assumes earlier selectors returned None. |
| `safety`, `transport` | Compiled Remote participant mode and selected request transport. Declarative calls fix the transport. An Operation can prepare either transport in Rust. |
| `Logical`, `physical`, `pending` | Live logical call, native callback slot and outstanding Reactor address. A deadline can end the logical call while the address or slot remains live. |
| `saved`, `issued`, `visit`, `attempt` | Symbolic saved and dispatched request tokens, graph visit and attempt within that visit. A retry reuses the saved token. |
| `resolvedThrough` | The highest attempt settled by a resolution in this visit, initially zero. A second result for a settled attempt cannot change the outcome. |
| `effects`, `TaskEffects` | Possible peer writes across the execution and in the current visit. ReadOnly assumes a peer that makes no writes. Idempotent allows a peer that lost its receipt. |

Each Choice route and Wait has a reachability check. Success and failure
checks run when a corresponding terminal or task outcome exists. A typed
error can go unmatched. Only typed errors can follow Catch edges. A business
refusal can also finish at Succeed, so identify its handling node with
`Committed` and require that path in the application witness.

`ReachRemoteN` requires a dispatched Unknown at node N. Reconcile also
requires manual refusal after the address clears. `LifecycleRecoveryN`
then looks for a successful resolution after one peer effect and an
interleaved update. `LifecycleRepeatN` demonstrates that an Idempotent
declaration alone allows two effects on the same saved request. For a
possible Reactor read, `LifecyclePendingN` requires the first timeout to
block and a manual retry to return Pending with uncertainty clear.

### A rejection after timeout

[Chat's reply mapper](../../../tests/canisters/rrt-chat/src/workflows/send/operations.rs)
turns a decoded business rejection into `Reply::Resolved(Known::Err(...))`.
The engine accepts this on the current unsettled attempt even after its
logical timeout. It clears uncertainty and exposes a typed application error
to Retry and Catch. An ordinary `Reply::Err` leaves an uncertain in-flight
retry unresolved. After timeout the engine ignores that ordinary error.

`LifecycleLateRejectN` checks the resolved error path for a mutating Remote.
The first attempt times out, then the reply retires the address or slot and
sets `retry = "LateResolvedError"`. If the graph declares Catch, the witness
must traverse a Catch edge. Otherwise the task must fail. For an opaque
Operation this witness selects the possible Reactor transport. Declarative
calls use their specified transport.

In [Chat's graph](../../../tests/canisters/rrt-chat/src/workflows/send/send.takt.json),
inspect `LifecycleLateReject2.log`. The path runs from `Route` through
`DeliverRemote` to `Failed`. The destination records `lateCatch = 2` for the
source node. `Len(StateData)` denotes no such arrival. This path still
depends on the peer reply, its Rust decoder and the matching Catch predicate.

## Bounds and exclusions

For a graph with N states, the search processes at most N visits.
A loop can revisit a node within that budget. There are at most two attempts
per visit, one intervening update marker and one peer write per dispatched
attempt. `Limit` ends a bounded path without fabricating a terminal result
or consuming extra retry budget. No fairness or completion time is assumed.

The [engine](../../../cdk-rsx/crates/cdk-rsx-takt/src/engine.rs) can process
multiple nodes in one IC message. Model steps are logical observations.
Typed Rust predicates, payloads, inline grouping, admission failures, actual
request bytes and elapsed time remain outside this check. Unknown and timeout
select the first retry rule. An application error can match any first rule
or none. Expiry includes equality and is rechecked before dispatch.

The model serializes a timed-out native attempt's physical retirement before
further work. It allows peer execution after the logical timeout. A native
callback trap followed by successful cleanup supplies Unknown. A second trap
ends that path with the slot held. Reactor results abstract transport details.
Reconciliation uses a possible operator result after address retirement.
Evidence authenticity, concurrent attempts, arbitrarily late effects,
batching, upgrade behavior and installed Rust refinement need separate checks.

Parallel joins, event waits, child scheduling, asynchronous Remote handlers,
opaque Rust defaults or backoff, and missing compiled safety declarations
prevent a lifecycle check. The report lists the unsupported JSON locations.
