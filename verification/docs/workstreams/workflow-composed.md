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
| `StorageLimit`, `Trap` | A size check can block progress even after writes. A local oversized result marks the task uncertain and prevents manual retry. A trap leaves the modeled graph unchanged except for observation and exploration bookkeeping. |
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

Supply `--progress FairStop`. Check the unrestricted property too. TLC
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
