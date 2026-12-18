# IC message boundaries and three-canister delivery

A sender can commit a request, have its peer apply the effect and then trap
while processing the transport acknowledgement. A later batch can legitimately
contain that same request alongside new work. The sender must preserve each
saved frame, and the peer must remember which sequence numbers it accepted.

[CallTurns](../../proofs/ic-protocol/CallTurns.tla) checks the message
boundaries. [DeliveryCluster](../../proofs/ic-protocol/DeliveryCluster.tla)
uses the same [ICRules](../../proofs/ic-protocol/ICRules.tla) operators to
check the delivery and upgrade lifecycle. These are bounded safety checks.
The [two-canister example](async-delivery.md) separately checks progress under
explicit scheduling assumptions.

## Run and inspect the checks

Use Java and the [pinned TLC 1.7.4 JAR](async-delivery.md#run-the-checks).
Choose a fresh output directory. Both commands run offline.

```sh
python3 -B tests/verification/run.py test_ic_protocol
python3 -B tools/test.py run --task tla:ic-protocol --output tmp/ic-protocol-run
```

The [runner](../../tools/ic_protocol.py) checks five complete safety
searches, 43 required paths and 38 deliberate faults. It also checks
conditional progress and requires a counterexample for unconditional
drain after a skipped callback. Each required path
contradicts a specific `Never…` predicate. Each fault must violate its
designated invariant. A deadlock, unexpected violation, empty search, timeout
or missing trace fails the check. The separate `proof-audit:ic-protocol`
task checks source identities and rule wiring without starting Java.

Inside `tla-ic-protocol/`, find each model configuration, raw TLC log and
`summary.json`. To inspect one full schedule, run this from that directory.

```sh
python3 - <<'PY'
import json
from pathlib import Path
report = json.loads(Path("summary.json").read_text())
case = next(row for row in report["results"] if row["case"] == "NeverFullCycle")
for step in case["trace"]:
    state = step["observations"]
    print(step["step"], step["canister"], step["action"], step["operationKey"],
          step["outcome"], state["logical"], state["units"], state["effects"])
PY
```

## Add an application property to the cluster

For example, check that a competing request cannot cause any operation's
business effect to repeat. Put this in `proof/ClusterOrders.tla` in the
consumer before building. The model supplies the identities, transitions,
commit boundaries and resource accounting.

```tla
----------------------- MODULE ClusterOrders -----------------------
EXTENDS DeliveryCluster
AtMostOneDelivery == \A i \in Keys : effects[i] <= 1
====================================================================
```

Use the shared safety constants in `proof/ClusterOrders.cfg`.

```text
SPECIFICATION Spec
CONSTANTS Capacity = 4 Bug = "None"
INVARIANTS AtMostOneDelivery
```

Follow the [CLI build and proof instructions](../../../cdk-rsx/crates/cdk-rsx-cli/README.md#check-a-takt-workflow-with-tlc)
with `--invariants proof/ClusterOrders.tla --witness NeverFullCycle`. The
witness requires completion after transport regrouping and a populated
restore. Check the last state in `Coverage.log` and the full safety search
in `Application.log`. Selecting a workflow also checks the generated retry
rules independently. Show how the app's keys and peer effects correspond to
these three modeled operations before applying the cluster result to it.

## Which rules are checked

The [manifest](../../tools/ic_protocol.toml) pins the raw Markdown SHA-256
digests for the official [System API](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/canister-interface.md)
and [abstract behavior](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/abstract-behavior.md)
from one revision. It also pins eight files from the inspected replica
checkout, including local profiling edits. The 23 specification mappings
and two replica mappings each identify the source lines,
transition, invariant, required witness and observed fields. The runner
checks that the named transition occurs on that witness. To recheck the
external bytes, set `spec` to the directory containing the two raw Markdown
files from this revision. Set `ic` to the inspected replica root. Both
options are independent. Omit either one to skip checking those bytes.

```sh
python3 -B verification/tools/ic_protocol.py \
  --jar cdk-rsx/tmp/rrt-tlc-cache/tla2tools-1.7.4.jar \
  --spec-source "$spec" --replica-source "$ic" --output verification/tmp/ic-spec-check
```

The report records `specBytesVerified` and `replicaBytesVerified` separately.
A missing option leaves its flag false. Supplied files must match the pinned
digests before TLC starts. These rules model a subset of the specification and
provide no replica conformance or Wasm refinement proof.
For attachment refunds across the same boundaries, see the [cycle
model and installed probe](ic-cycles.md).

| Boundary | Executable distinction | Observable check |
| --- | --- | --- |
| Local work | A ready future and a closed Store scope remain inside `Entry`. An ordinary business error returns. A later trap or failed resource check discards the proposed image. | `LocalAtomicity` checks the write, slot and callback count. `NoEscapedLoan` checks scope release. |
| Dispatch | A nonzero `call_perform` status creates no callback. A queued request can later receive `SystemReject` before the peer runs. The peer can also reject after writing or trap. | `OneResponse` and the refusal and rejection witnesses distinguish callback counts and effects. |
| Callback | `OtherUpdate` may interleave. A trapping callback discards its sentinel. Successful cleanup sees the latest committed image. Cleanup failure strands the slot. | `CallbackIsolation` distinguishes the original write, intervening update, callback and cleanup. |
| Best effort | `Expire` permits no effect, a prior effect, or a later effect even after returning `SYS_UNKNOWN`. | `OneResponse` rejects a second callback. Expiry has no assumed lower time bound. |
| Timers | A due timer needs hook funding. Scheduling clears the alarm. The SDK may decline a self-call, rearm and wait through a deposit. A later serial callback can trap. | `TimerRecovery` checks the alarm, outstanding slot and counts of starts and completions. |
| Upgrade | `Pause` selects a reachable cut. `Upgrade` refuses unsafe work, rolls back a failed install or restores the watches and version. | `SafeUpgrade` and `Ownership` check the result before `Resume`. |

For a downstream model, use `IC == INSTANCE ICRules` and stage the caller's
entire mutable image for `IC!Commit`. Use `IC!Dispatched` with the same
return and budget conditions. Pass the image immediately before callback
execution to `IC!Callback`, including all intervening committed updates.
Keep the peer's state outside that image. A model must still supply its
application transitions, business invariants and required reachable cases.

## When the peer traps after a commit

`PeerSuspend` commits one effect, issues another request and leaves the
original call open. `PeerCallbackTrap` discards only the later callback's
write. This example has one outstanding callback, no earlier reply and no
peer cleanup. For multiple calls, [track the siblings](ic-services.md#two-outstanding-callbacks).
The sender can receive a rejection with the effect intact.
In `NeverExpiredContext` it handles `SYS_UNKNOWN` first. The peer then traps
and the sender gets no second response. Keep enough business identity and
evidence to reconcile either outcome.

`SkipCallback` models a separate replica path. When the cost of executing a
response rises and the caller cannot cover the difference, the replica can
consume the response without running Wasm. Neither callback nor cleanup
releases the application's reservation. The IC callback obligation has
ended. Compare `skipped` (zero invocations) with `stranded` (one invocation
and a failed cleanup). The specification uses a fixed response prepayment
and does not describe this adjustment. See the [source review](../../../research/verification/experiments/2026-12-17-ic-turns/README.md).

To include this case use
`IC!HandleResponse(old, tentative, Cleanup, canExecute, returned, cleaned)`.
Supply the application image after system bookkeeping as `old`. The operator
returns it unchanged when `canExecute` is false. Model consumption of the
response separately and check how the application recovers a held slot.

## What the composed model covers

One sender admits keys 1 and 2 for peer A and key 3 for peer B, in that
order. Later admissions may occur during a call. Each peer has one ordered
lane and at most one exchange in flight. One exchange costs two permit units.
Capacity two forces contention and capacity four permits concurrent calls.
The [Reactor transport](../../../cdk-rsx/crates/cdk-rsx-reactor/src/transport.rs)
supplies the correspondence for batching and queued replies.

In `NeverFullCycle`, the peer applies key 1, the callback traps, and cleanup
releases capacity. After a retry tick, a larger batch carries keys 1 and 2.
`ExactBytes` compares each sent frame against its original byte tuple.
`OrderedOnce` checks accepted entries and application effects separately.
All three replies queue before a successful KEEP. Watch ownership is rebuilt,
the scheduler resumes and all three operations complete. Other witnesses
cover lost acknowledgements, business replies preceding acknowledgement,
different completion orders across peers and timeout with a live call.
The finite deadline on key 1 releases logical capacity while retaining the
address and any physical permit. A positive late reply resolves uncertainty.

The model follows the [queued-reply KEEP boundary](../../../cdk-rsx/crates/cdk-rsx-takt/docs/evolution.md#keep-a-queued-reactor-reply).
Admission requires drained outbound work, zero physical exchanges and one
matching response per outstanding first attempt. The model fixes the
definition, address, route, deadline and reader compatibility. It also checks
refusal with live work, missing replies or uncertainty. This complements
[the KEEP snapshots](takt-keep.md) by reaching every candidate through
ordinary execution.

## Which callback owns the result and the slot

[NativeCallbacks](../../proofs/ic-protocol/NativeCallbacks.tla) follows one
operation through a native call. A peer execution commits the effect once
and retains the receipt across the modeled attempts. The caller either has an idempotent
retry with room for two outstanding tickets, or one physical slot and an
explicit reconciliation policy. The latter uses a truthful positive
receipt as a premise. The example abstracts timeout handling to the
blocked or retryable state, and treats each ticket as two callback units.

* `MapReply` and `Capture` run inside one callback. A mapper can write
  to another owner or resolve the operation reentrantly before the
  outer result is considered. `FinishCallback` commits the image or
  rolls it back and tries cleanup against the previous image. A separate
  `Consume` publishes the winning result. `NeverLosingEffect` exposes
  a committed mapper write even though the old ticket lost. Use pure
  mappers and check the owner again when applying the winning result.
* `SkippedDrain` has a required temporal counterexample. The peer commits,
  the IC consumes a response without executing Wasm, and the sender
  resolves the timed-out task. The slot stays occupied, the physical KEEP
  check refuses and the second operation stays queued. Weak fairness of
  the competing driver cannot run a callback the system no longer owes.
  `NeverDelayedWake` reaches the contrasting case where the old callback
  eventually executes. `AvailableProgress` checks that the competitor
  launches under that fairness premise once capacity becomes available.

The [native tests](../../../cdk-rsx/crates/cdk-rsx-takt/tests/engine.rs)
drive two actual tickets through `receive` with and without a mapper that
starts another workflow. A separate case withholds callback execution,
checks the [runtime gate](../../../cdk-rsx/crates/cdk-rsx-takt/src/runtime.rs)
after resolution, then supplies a delayed callback as a positive control.
This tests the local state visible when no callback has run. It cannot
determine why a callback is absent or reproduce replica prepayment changes.
The model checks a physical prerequisite for KEEP, excluding other root
owners, migrations and the installed shutdown sequence.

## What survives a partial acknowledgement

[PriorityAcks](../../proofs/ic-protocol/PriorityAcks.tla) starts with two
frames each on Control and Interactive for one peer. A batch fits four
frames. Each lane can gain a third entry during the exchange. Only a
fresh frame uses receiver budget. The model varies this budget from zero
to four and tries accepted, lost and trapped acknowledgements. A trap
has successful cleanup. Frame pairs represent lane and sequence. One
effect per fresh frame abstracts successful in-order processing.

The [native Reactor regression](../../../cdk-rsx/crates/cdk-rsx-reactor/src/tests.rs)
and `NeverMixedDrain` exercise the same sequence of prefixes.

| Exchange | Sent through Control / Interactive | Receiver cursor | Sender retires through |
| --- | --- | --- | --- |
| Acknowledgement lost during queue growth | 2 / 2 | 2 / 2 | 0 / 0 |
| Shorter Interactive retry, no budget for Control 3 | 3 / 1 | 2 / 2 | 2 / 1 |
| Remaining frames | 3 / 3 | 3 / 3 | 3 / 3 |

The middle response caps its Interactive acknowledgement at the last
offered sequence. The receiver retains its higher cursor, so Interactive 2
has one effect even after redelivery. The native test checks the actual
frame values, event results, notification order and permit counts.
The finite model excludes byte limits, scheduling delay, malformed
acknowledgements, Maintenance and handlers that block or retry.

Both modules are available to `ic` target designs. To add an app property,
extend one module and use its adjacent safety configuration with the new
invariant added. Keep an appropriate witness such as `NeverLosingEffect`
or `NeverMixedDrain`. The two modules are separate finite examples.
Connecting either one to a particular workflow requires a mapping from the
app's tickets, owner writes and receipt rules to the chosen example.

## What the scheduler budget covers

[Scheduler tests](../../../cdk-rsx/crates/cdk-rsx-reactor/tests/scheduler_load.rs)
charge one synthetic unit per readiness poll and step. After registration
they vary the number of idle entries up to 2,048, combine due work with
duplicate notifications and release a permit. The driver budget can be
exhausted by reconciliation before dispatch starts. The tests require
one new poll per affected driver, no unrelated polls and delivery of the
next wake even after a yield or stale ticket compaction.

The [timer heap tests](../../../cdk-rsx/crates/cdk-rsx-timers/src/state.rs)
cover up to 4,096 cancelled entries behind a live head. Cancelling the head
or rearming after a deferred update can discard that entire prefix.
[The busy serial test](../../../cdk-rsx/crates/cdk-rsx-timers/src/global_timer.rs)
uses the implementation's rescheduling path and synthetic yield points
to check when an independently due timer reaches the front. It stops
before the IC self-call. These tests count specific operations. Instruction
cost, funded dispatch and unconditional progress require separate evidence.

## Trace correspondence and limits

Each step carries the model file digest and declaration line, acting canister,
affected keys, changed fields and full post-state. `CallTurns.image` holds
the local value, physical slot and open-loan flag. Cluster `units` counts
permit units. `watches` and `inbox` identify producer, route and address.
`retry` records callback failure and the prior acknowledgement watermark.

Cluster steps link to [Chat's workflow](../../../tests/canisters/rrt-chat/src/workflows/send/send.takt.json)
at `/States/DeliverRemote` and its [Rust binding](../../../tests/canisters/rrt-chat/src/workflows/send/operations.rs).
This is an example correspondence. The synthetic integer keys and fixed
two-byte frames do not establish the behavior of Chat's Rust implementation.
A standalone package may omit these examples. The runner reports whether
both files were present and verified.

A `pocketIC` reference names a comparable observation in the
[callback](../../../tests/pocketic/callback-safety.mjs) or
[timer](../../../tests/pocketic/lifecycle/timer-recovery.mjs) fixture.
Null means there is no deterministic fixture mapping for that step.
The callback fixture checks an isolated Reactor notification. The two timer
scenarios exercise backoff and serial recovery separately. TLC does not run
PocketIC or establish equivalence of complete schedules.

Receipt watermarks persist for the whole search. Reverse transport is
abstracted to ordered delivery of successful Control replies per peer.
The cluster assumes executable callbacks and successful cleanup. A lost
acknowledgement means a callback without usable confirmation, for example
a best-effort timeout. It does not permit arbitrary loss of a guaranteed
response. The call model also checks skipped callbacks and cleanup traps. Budget and
funding are symbolic. The checks exclude receipt eviction, Wire decoding,
malformed or adversarial replies, actual Store loans, precise time or cycle
costs, other KEEP layouts and unbounded progress guarantees.
