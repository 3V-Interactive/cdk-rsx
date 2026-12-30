# Compose Takt executions and check their shared state

Use `cdk-rsx prove --compose N` to explore **N admitted executions of one
registered graph**. One execution can be waiting on a callback while a
second writes the same owner. A branch can itself fork, wait, schedule a
child or start another operation. The root can continue after a join.
The [generator](../../../cdk-rsx/crates/cdk-rsx-cli/src/prove/composed.rs)
combines the regenerated state table with the caller's compiled Remote
safety declarations. A missing or ambiguous declaration, an unknown node
or transport, Rust-only task defaults or a nonliteral retry budget makes
the composition unresolved.

## Start with two executions

For a workflow with successful task sequence `Open → Audit → Done`, save
`proof/Ordering.tla` in the application before building.

```tla
---- MODULE Ordering ----
EXTENDS WorkflowComposed
AuditedAfterOpen ==
    \A e \in Executions : Committed(e,"Audit") => Committed(e,"Open")
NeverBoth == ~(\A e \in Executions : Phase(e) = "Succeeded" /\ Committed(e,"Audit"))
NeverSplit == ~(Committed(1,"Open") /\ ~Committed(1,"Audit") /\ Committed(2,"Audit"))
====
```

Save the adjacent `proof/Ordering.cfg`.

```text
SPECIFICATION Spec
INVARIANTS AuditedAfterOpen
```

Include the files in the [build](../../../cdk-rsx/crates/cdk-rsx-cli/README.md#check-a-takt-workflow-with-tlc).
Use the [pinned TLC jar](async-delivery.md#run-the-checks) and a fresh output directory.

```sh
cdk-rsx prove --build-manifest artifacts/vault.manifest.json \
  --workflow src/workflows/local/local.takt.json --tlc-jar "$jar" \
  --compose 2 --invariants proof/Ordering.tla \
  --witness NeverBoth --witness NeverSplit \
  --out-dir artifacts/ordering-check --bounded --explain
```

The two witnesses require a run where both finish and a run where the
second audits while the first has only opened. A witness is a negated
goal. TLC must find the named counterexample. An invariant checks all
reachable states inside the declared bounds. A failure to find a witness
can reveal overly restrictive bounds or a property on an unreachable path.

To check balances and action logs too, supply `--operations` and use
`EXTENDS WorkflowOperations` with `SPECIFICATION OperationSpec`. All
executions share one `owner`. The app supplies `Initial(view)` and
`Advance(owner,before,after)`, returning nonempty sets of possible owner
states. Inspect `after.execution` to identify the actor. To look up its
previous lane, use `before.runs[after.execution].lanes[after.slot]`.
The preceding event can belong to a different execution. The
[owner-turn example](owner-turns.md) shows a selector, multiple dispatches,
a typed refusal after a committed action and rollback of a trapped message.

Use [independent app transitions](../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#compose-workflows-and-shared-owners)
with `--interleave`. Define `Interleave(owner, view)` to return a set of
new owner states, possibly empty. This enables independent work between
Takt steps, including steps from another protocol or a modeled child.
A trace checkpoint advances only on a workflow transition for the chosen
execution. Use `--progress` for liveness under explicit fairness conditions.

## Read the transition

The [model](../../../cdk-rsx/crates/cdk-rsx-cli/src/prove/composed.tla)
publishes the step's source in `Observation` even after the lane has
advanced. Execution ordinals start at one. Init uses zero. The root
occupies slot zero. Branch slots use the entry node id plus one.
`node` is the generator's zero-based id. `name`, `kind` and `safety`
identify the operation and its caller declaration. `key` is the symbolic
triple `<<execution,slot,visit>>`. Each new visit gets a fresh ordinal
across the execution, including branch activation. Retries reuse it.
`attempt` is the lane's current attempt ordinal, starting at one. These
ordinals model identities without reproducing installed keys or bytes.

| Event or field | Interpretation |
| --- | --- |
| `Accept` | Takt accepted a successful result. `detail` is the returning attempt, or zero for local or immediate preparation. `Committed(e,name)` records at least one successful completion, including an explicit `Resolve`. |
| `Resolve` | An operator supplied a fitting success for a blocked task. For `Local` and `ScheduleWorkflow`, Takt consumes the saved continuation without invoking the handler again. |
| `Refuse`, `ResolvedRefuse` | A typed error, or an authoritative error that fences all started attempts through this one. `detail` gives the selected retry index starting at one, or zero for no match. A previous write can survive. |
| `UnconfirmedRefuse`, `Unknown` | An ordinary negative reply after an uncertain effect keeps the effect uncertain. Unknown and timeout select the first retry rule. An uncertain Reconcile operation cannot replay. |
| `Capacity` | A control output, Wait payload, merged result, fork or prepared request exceeds capacity. No new attempt starts. Generated `Catch` handles application errors only, so the lane fails. |
| `Expired` | The replay deadline has passed. Before the first attempt the lane fails with `Timeout`. After an attempt, expiry prevents another dispatch. Uncertainty blocks. A known refusal can fail, take Catch or pause for resolution. |
| `StorageLimit`, `Trap` | A size check can block progress even after writes. An oversized Local result or immediate remote reply marks the task uncertain and prevents manual retry. A trap leaves the modeled graph unchanged except for observation and exploration bookkeeping. |
| `Fork`, `Join`, `JoinFailed` | The parent waits for every child. `joined` exposes the terminal slot, index, node, visit and status in declaration order. The first failing index wins. A successful set of branches can still produce an oversized merged result. |
| `Select`, `Advance`, `Wait`, `Wake` | Choice uses the selected route's one-based index. Reads and transforms advance symbolically. A delay separates registration from wake. |
| `Await`, `NoticeReady`, `Signal`, `SignalRejected` | A scheduled child's coordinator can publish a notice before or after event registration. A matching signal requires registration on the same visit. `ChildBindings` counts scheduled bindings through consumption. Publication alone says nothing about the child application's completion. |
| `Call`, `Timeout`, `ConsumeTimeout`, `Release`, `Retire` | A logical deadline leaves a native or handler ticket live. A late success can win before timeout consumption or while an unfenced attempt remains live. Reactor retains its address after timeout until a reply or retirement. |
| `Cleanup`, `DoubleTrap` | Cleanup reports an unknown result. A second trap can strand logical and physical capacity. |
| `Manual`, `Retry`, `Expired` | A safe manual request enters the retry path. A backoff at or beyond an applicable deadline can decline scheduling immediately. Expiry can also block replay at issue. |
| `logical`, `physical`, `pending`, `bindings` | Counts across all executions for active logical calls, native or handler tickets, Reactor addresses and child bindings respectively. `runs[e].held` retains detached physical tickets even when the execution has advanced. |

The success marker tracks Takt's acceptance of an Ok outcome. It cannot
establish a debit, a peer effect, a business success encoded inside Ok or
a unique action for every loop iteration. Use the app's transition model
to track those facts by business key, with explicit receiver and expiry
rules. For a schedule followed by `AwaitEvent`, the generated model
represents the binding, notice and signal. Provide the child's business
logic, signal payload checks and authority in the application proof.

## Check recovery and progress separately

The [native regression](../../../cdk-rsx/crates/cdk-rsx-takt/tests/engine.rs)
checks that Takt saves the current local attempt's continuation before
checking the size of its success or error. A fitting operator success
follows that continuation once. A task without `Next` completes its lane.
The `LocalContinuation` invariant compares each recovered successor
with the declared graph edge. The
[composed regression](../../../cdk-rsx/crates/cdk-rsx-cli/src/prove/compose_tests.rs)
checks that a hold can survive `StorageLimit` and that `Resolve` advances
`Open` to `Audit` without another write. A mutation that drops the saved
edge violates `LocalContinuation`. The focused lifecycle and fork checks
omit local operator recovery.

An immediate remote reply has a saved attempt and continuation even though
it issued no physical call. The [remote controls](../../../cdk-rsx/crates/cdk-rsx-cli/src/prove/composed.rs)
check that dropping this continuation violates `LocalContinuation` and that
blocking an unsendable request violates `CompositionOK`. The
[installed probe](../../../tests/canisters/rrt-pending-local-probe/README.md)
checks actual admission and recovery across messages. The composed model
does not count the canister's execution slots.

An authoritative `ResolvedRefuse` can enter normal retry or catch
handling. A retry of a local operation that already wrote can repeat
that write. The regression reaches this outcome with a deliberately
non-idempotent handler. Require evidence for each resolution and protect
the business operation against duplicate effects.

`ScheduleWorkflow` can enqueue a request before the repacked result
exceeds its bound. The model explores both an existing binding and
an oversized error without a binding. A successful resolution enters
`AwaitEvent` with the same binding status. It never schedules a child
by itself. Model any existing external effects and the handling of
duplicate enqueues in the application. The abstract lane tracks one
binding and cannot account for every orphaned or repeated request.

Check the entire accepted and refused payload bounds. Establish who can
supply a resolution and which evidence it must carry. Keep explicit
resolution distinct from a callback, even when both accept the same
business result. If your app exposes no such operation, record that
restriction as an application obligation. A notice or terminal workflow
status alone is insufficient evidence of the final business write.

For progress, `FairLane(e,i)` abbreviates weak fairness of
`LaneAdvance(e,i)`. This requires progress when a transition that changes
that execution stays enabled. It excludes actions that only change the
last observation. Use it as a premise, for example on finite local lanes
without forks or retry cutoffs.

```tla
Stopped == \A e \in Executions : Phase(e) \in {"Succeeded","Blocked","Failed"}
FairStop == (\A e \in Executions : FairLane(e,0)) => <>Stopped
```

Supply `--progress FairStop` and assign a witness to each claim. For example,
use `--witness AuditedAfterOpen,FairStop=NeverBoth` when the path exercises
both properties. Check the unrestricted property too. TLC
can refute it with a stuttering behavior. The lane projection avoids
evaluating the full owner transition just to decide scheduler fairness.
It assumes nothing about independent app actions, ticket retirement or
other lanes. A stop may be a failure. Require separate success witnesses.

## State the bounds with every result

* Each execution starts admitted at `StartAt`. It can enter at most as
  many states as there are rows in the graph, counting the initial state,
  every branch activation and every re-entry. A task may start two
  attempts per visit. If a third attempt or another visit is required,
  the lane stops at `Limit`. Other lanes can run. Check `AtLimit(e)`
  explicitly when a proof depends on reaching a terminal state.
* By default all branch interleavings within these bounds are eligible.
  `--compose-window W` restricts each fork to its first W unsettled
  children in declaration order. A blocked earlier branch can suspend
  later ones. Recheck races with a wider window or omit it.
* Independently, `--compose-fault-limit F` permits at most F exceptional
  outcomes per execution. These are the transitions through `Fault`,
  including typed and resolved refusals, uncertainty, timeouts, cleanup,
  traps, expiry, size or capacity failures and rejected signals. A
  `StorageLimit` followed by `ResolvedRefuse` consumes two. The default
  and `--compose-window 1` alone both allow this recovery path.
  `--compose-window 1 --compose-fault-limit 1` can be useful for reaching
  successful completion in a wide fanout. It excludes this two-fault
  path. The report records both limits under `inputs.composition.bounds`.
  A null value leaves that dimension unrestricted.
* The scheduler interleaves individual abstract steps and permits
  stuttering. Real engine queues may run several steps inline within one
  IC message. Except for the separate timeout and its consumption, the
  model generally combines a callback with consuming its result.
  Model actual turn grouping and commit boundaries explicitly in the
  application. There is no implicit fairness or eventual-delivery promise.
* Rust guards, first matching rules, catch selection, storage fit, time
  and transport choices for an opaque Operation are symbolic. Each
  async handler is one abstract future. Its internal awaits, peer effects,
  exact saved request bytes, canister admission limits, cross-version
  upgrades and compiled Wasm correspondence need independent evidence.
  Compare the focused [lifecycle](workflow-lifecycle.md),
  [parallel](workflow-parallel.md) and [manual retry](takt-retry.md)
  checks for their separate scopes. The composed check is bounded safety
  evidence for this model.

## Reduce a large safety check

When a fault cap removes the recovery path you need, try a separate TLC
run with an application-specific `VIEW`. Keep the original CLI report
and copy its generated model directory to fresh scratch. Extend your
application module there, retain the same specification and invariants,
and add `VIEW SafetyView` to the copied TLC configuration. Record the
module hashes and the reason each omitted field is irrelevant.

For example, the [auction rehearsal](../../../research/verification/experiments/2026-12-17-local-recovery/README.md)
used this projection for **its own** safety checks. The module extended
the app's `VerifiedBook`, which defined `EveryCreditBest` and
`ExactRecovery` over `WorkflowOperations`.

```tla
Current(r,k) ==
    LET l == r.lanes[k[1]]
    IN /\ k[2] = l.pc /\ k[3] = l.visit
       /\ l.state \notin (Done \cup {"Idle"})
Lane(l,i) ==
    IF i # 0 /\ l.state \in Done THEN <<l.state,l.parent,l.index>> ELSE l
Control(r) ==
    [r EXCEPT !.held = {k \in r.held : Current(r,k)},
              !.lanes = [i \in Slots |-> Lane(r.lanes[i],i)]]
SafetyView ==
    <<[e \in Executions |-> Control(runs[e])], CompositionOK, SignalBound,
      JoinOrder, LocalContinuation, owner, EveryCreditBest, ExactRecovery,
      event = "Resolve" /\ Observation.name = "Select">>
```

TLC explores one representative per view. Show why states with the
same view agree on the checks and have equivalent future behavior for
those checks. In this example a detached ticket can only retire. Its
visit cannot recur, no admission guard reads the physical count, and
retirement leaves the owner unchanged. A finished branch affects the
join through its position and result status. The app preserves the
entire owner, including peer deliveries, and the resolution label used
by its invariant. Its independent steps read only the owner.

Revisit that argument whenever the model, operations or claims change.
For example, a guard on physical capacity needs the omitted tickets.
Keep the full graph for physical accounting, trace matching, witnesses
and progress. Test the reduced check with deliberate faults such as a
lost continuation and acceptance of a wrong winner. Report the separate
TLC result alongside any original timeout.

## Require a receipt before settling a blocked Remote

A workflow can reach `Succeeded` while the payment hold is still open.
The [Send regression](../../../cdk-rsx/crates/cdk-rsx-cli/src/prove/compose_tests.rs)
checks that case on the generated
[handler graph](../../../cdk-rsx/crates/cdk-rsx-takt-generator/tests/fixtures/handler.takt.json).
It supplies a `Reconcile` declaration for the fixture. A build-bound
`prove` run reads the declaration from the compiled participant.

1. In [SettlementOps](../../../cdk-rsx/crates/cdk-rsx-cli/tests/fixtures/recovery/SettlementOps.tla),
   save the peer, payload, expiry and operation key on `Call`. Model
   independent peer delivery and fencing with `Interleave`. The peer can
   still apply a request after an earlier lookup returned `Unseen`.
2. On `Resolve` or `ResolvedRefuse`, inspect
   `before.runs[after.execution].lanes[after.slot].state`. Require a
   blocked lane and the original visit key. A direct callback can also
   emit `ResolvedRefuse`.
3. Use [Recovery!Resolve](../../proofs/app-kit/Recovery.tla) to validate
   the authenticated source and full saved request. Require `Applied`
   for success or `Fenced` for a final refusal. This peer contract
   requires every later delivery to respect the fence. An empty lookup
   alone leaves the hold open.
4. Keep every generated transition. On insufficient or conflicting
   evidence, retain the hold even if the workflow advances. In the app,
   verify evidence before submitting a resolution and guard any later
   business write that consumes it.

Adapt [the invariant](../../../cdk-rsx/crates/cdk-rsx-cli/tests/fixtures/recovery/Settlement.tla)
and [its configuration](../../../cdk-rsx/crates/cdk-rsx-cli/tests/fixtures/recovery/Settlement.cfg)
alongside the operation model. Include all three files in the build.
For a single `Send` handler followed by `Done`, add these options to
the proof command.

```sh
--compose 1 --interleave --operations proof/SettlementOps.tla \
--invariants proof/Settlement.tla \
--witness NeverCharged --witness NeverFenced \
--witness NeverLate --witness NeverUntrusted
```

The witnesses require a charge, a fenced delivery, a late effect after
an empty lookup and a successful workflow with an untrusted reply and
an intact hold. The independent invariant compares the actual peer row
and effect count with the evidence and settlement. Trusting a different
peer, accepting a changed amount, treating absence as final or ignoring
the proposed outcome must each break it.

The example covers one symbolic request and its first blocked
reconciliation. It leaves callback settlement, subsequent recovery,
exact request bytes, peer honesty and the installed authorization path
to the application. No progress guarantee follows from retaining a hold.
