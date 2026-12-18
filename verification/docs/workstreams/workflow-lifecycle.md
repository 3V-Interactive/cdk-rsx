# Check a Takt workflow from admission

`WorkflowLifecycle` follows one admitted execution from `StartAt`. It can
check ordering across local tasks, choices, waits and remote calls. A witness
shows a possible path through the generated graph. Confirm the predicates,
handler effects, timer guards and peer behavior on the installed application.

Use [WorkflowComposed](workflow-composed.md) for graphs that mix these
steps with forks or child workflows, or when several executions share one
owner. It also checks that a successful resolution of an oversized Local
result follows the saved continuation and models retry after a resolved error.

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
| `Logical`, `physical`, `pending` | Live logical call, current native or handler ticket and outstanding Reactor address. A deadline can end the logical call while the address or slot remains live. |
| `retained`, `PhysicalSlots` | Handler tickets still running outside the current logical call, keyed by (visit, attempt), and total physical slots including the current ticket. |
| `handlerRace`, `raceOpen` | The latest success with two eligible handler attempts as `<<node, visit, winningAttempt>>`, initially empty, and whether the losing future is still running. These observations survive a change of state. |
| `saved`, `issued`, `visit`, `attempt` | Symbolic saved and dispatched request tokens, graph visit and attempt within that visit. A retry reuses the saved token. |
| `resolvedThrough` | The highest attempt settled by a resolution in this visit, initially zero. A second result for a settled attempt cannot change the outcome. |
| `effects`, `TaskEffects` | Possible writes by saved requests across the execution and in the current visit. Handler-internal calls are excluded. ReadOnly assumes a peer that makes no writes. Idempotent allows a peer that lost its receipt. |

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

### A handler with several awaits

A generated [Remote handler](../../../cdk-rsx/crates/cdk-rsx-takt/docs/authoring.md#run-an-async-remote-handler)
owns its future. It may return on the first poll or repeatedly suspend
and resume under the same Takt ticket. Each new attempt constructs a
fresh future. The engine retains the task input. The handler constructs
its own requests, so `saved` and `issued` remain zero.

`HandlerReturnN` requires a successful resumed poll. `HandlerTimeoutN`
reaches an overdue future with its slot held. `HandlerDetachedN` consumes
that timeout while retaining its physical ticket. Another attempt can
start before the old future exits. A late noncontributing return releases
only its own ticket. `HandlerCleanupN` requires Unknown after a resumed
poll traps and cleanup succeeds. `HandlerStrandedN` stops after a second
trap with the ticket held. A Reconcile task also requires manual refusal
under uncertainty. The model stops at a double trap and leaves internal
peer behavior to the application. For custom early sinks see
[installed replay](delivery-replay.md).

### Which attempt supplied the result?

Suppose the first attempt times out, the handler keeps running and an
automatic retry starts a second future. Both hold physical slots. While
attempt 2 is suspended, a positive reply from attempt 1 can settle the
same visit. The [engine](../../../cdk-rsx/crates/cdk-rsx-takt/src/engine.rs)
accepts a fitting `Reply::Ok` or `Reply::Resolved(Known::Ok)` from an
unfenced attempt if no success is already saved. It ends the current
logical call and removes its deadline. The [driver](../../../cdk-rsx/crates/cdk-rsx-takt/src/driver.rs)
releases only the returning future's ticket. The other future can finish
after the workflow succeeds.

| Transition | Logical calls | Physical slots | Ticket still running |
| --- | ---: | ---: | --- |
| Attempt 1 times out and detaches | 0 | 1 | Attempt 1 |
| Attempt 2 starts and suspends | 1 | 2 | Both |
| `LateHandlerSuccess` accepts attempt 1 | 0 | 1 | Attempt 2 |
| Alternatively, `Receive` accepts attempt 2 first | 0 | 1 | Attempt 1 |
| `RetireHandler` releases the loser | 0 | 0 | Neither |

These counts assume no other calls. At `Received`, `attempt` still
equals 2 in either order. The winning reply determines the result.
An ordinary success leaves `resolvedThrough` unchanged. A resolved
success fences both started attempts through 2, even if attempt 1 won.
An older negative reply cannot settle the newer attempt. For Reconcile,
an explicit resolution can fence attempt 1 before the retry starts.
Both slots may still be held, but only attempt 2 can supply the result
and this pair does not set `handlerRace`.

For a ReadOnly handler with an automatic timeout retry, `HandlerOlderWinsN`
and `HandlerNewerWinsN` require both orders with the losing slot held at
`Received`. To witness the older result reaching settlement in an app
whose Poll node is 1, use this predicate in a lifecycle module.

```tla
NeverSettledFromFirst ==
    ~(phase = "Succeeded" /\ Committed("Poll") /\ Committed("Settle")
      /\ HandlerWon(1, 1) /\ HandlerLoserHeld(1))
```

Use `HandlerWon(1, 2)` for a retry win. Replace `HandlerLoserHeld(1)`
with `PhysicalSlots = 0` for a drained result. Compare actual replies
using an attempt tag in the payload. This projection covers one prior
timeout in the same visit and a live second attempt. It omits successful
old replies during backoff, while queued, after a second timeout or
after a newer negative reply. Slot capacity, payload sizes and inner
calls need separate checks. The `downstream:workflow-ops` negative control
keeps the right slot count but releases the wrong ticket, which must
violate `HandlerAccounting`.

To track authorization or votes across logical steps, use
[an app operation module](../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#track-application-state-across-takt-steps).
The [observation record](../../../cdk-rsx/crates/cdk-rsx-cli/src/prove/sequential-observation.tla)
lists the available fields. A stuttering step preserves the app record.
Model the commit or discard of tentative state explicitly. Keep a witness
for every required path with repeated `--witness`. Accepted results can
include immediate replies. For two distinct mutating tasks with at most
one attempt each, require `effects = 2` alongside their accepted results
to witness two possible peer writes. Check the identities and amounts
against actual receivers.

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
Evidence authenticity, other overlapping attempts, arbitrarily late effects,
batching, upgrade behavior and installed Rust refinement need separate checks.

Use [WorkflowParallel](workflow-parallel.md) for a supported initial fork.
Event waits, child scheduling, opaque Rust defaults or backoff, and
missing compiled safety declarations prevent a lifecycle check. The report
lists the unsupported JSON locations.
