# Replay a delivery counterexample

Run from the repository root with the [local test prerequisites](../../../docs/testing.md)
and the [pinned TLC jar](async-delivery.md). The task builds both Chat revisions,
the callback probe and the timer probe. It installs them on separate local
PocketIC instances. Each instance has its own canister IDs and history.

```sh
python3 -B tools/test.py run --task downstream:replay
```

Before building, the runner compares `POCKET_IC_BIN` with the
[repository pin](../../../benches/ci/config.json) and checks that the
server can start with `--version`. PocketIC uses its own libraries by
default. Set `POCKET_IC_LIBRARY_PATH` only if the selected server requires
a separate library path. Each recorded execution still has to match the
pin. The [application adapter](application-replay.md) checks the related
case of a second attempt on the same blocked execution.

Open `delivery-replay/report.json` in the run directory. Each checkpoint gives a
host action, the observed state, changed fields and an identity to look up in
`identities`. A successful comparison means all 40 checkpoints agree. Read
`refuted` for the counterexample to permanent deduplication. Expected
counterexamples count as successful checks only at the designated invariant.

To compare the same installed observations again, set `run` to that directory
and select an unused output path. This command reruns TLC. It reuses the saved
PocketIC observations.

```sh
observed="$run/delivery-replay/executions"
python3 -B verification/tools/delivery_replay.py \
  --chat "$observed/chat.json" --callback "$observed/callback.json" \
  --timer "$observed/timer.json" \
  --jar cdk-rsx/tmp/rrt-tlc-cache/tla2tools-1.7.4.jar \
  --output "$run/rechecked"
```

## From model step to installed state

[Replay.tla](../../proofs/delivery-replay/Replay.tla) imports the shared
[IC rules](../../proofs/ic-protocol/ICRules.tla), [Reactor frame](../../proofs/async-delivery/ReactorFrame.tla)
and [Takt task](../../proofs/async-delivery/TaktRemote.tla). It computes each
observation from its preceding model state and an authored schedule. No host
counter or reply is used to calculate a TLC transition. The `Fixture` run must
reach `NeverComplete`'s counterexample. The [runner](../../tools/delivery_replay.py)
reads the resulting state sequence, binds symbolic packet identities to saved
bytes, and compares every checkpoint in order. Missing, extra or changed
observations fail the comparison.

| Scenario | Checkpoints | Observable boundary |
| --- | ---: | --- |
| [Chat](../../../tests/pocketic/rrt-chat/delivery-pilot.mjs) | 13 | ACK, peer dispatch, malformed business reply, retry denial, rejection of KEEP, intervening sender, reconciliation, drained KEEP and receipt eviction |
| [Reactor acknowledgement](../../../tests/pocketic/callback-safety.mjs) | 3 | Sentinel rollback and cleanup, rejected KEEP, byte-identical frame replay, decoded ACK and one peer delivery |
| [Native Takt mapper](../../../tests/canisters/rrt-callback-probe/src/flow.rs) | 5 | Held callback, rejected KEEP, uncertain result, logical and physical release, reconciliation and drained KEEP |
| [Custom Takt handlers](../../../tests/canisters/rrt-callback-probe/src/flow.rs) | 10 | Trap before a result, early sink with a live callback, rejected KEEP, normal return without a sink, reconciliation and drained KEEP |
| [Recovery after KEEP](../../../tests/pocketic/callback-safety.mjs) | 1 | A fresh native call succeeds on the restored sender |
| [One-shot timer](../../../tests/pocketic/lifecycle/timer-recovery.mjs) | 5 | Two declined wakes without an executor, top-up before the retry, one fire and no second fire |
| [Serial timer](../../../tests/canisters/async-probe/src/timers.rs) | 3 | An earlier start survives a callback trap, followed by two successful intervals |

For Chat the trace maps the original key, signature and saved bytes to
[`/States/DeliverRemote`](../../../tests/canisters/rrt-chat/src/workflows/send/send.takt.json),
its zero-based node ID, source position and [Rust operation](../../../tests/canisters/rrt-chat/src/workflows/send/operations.rs).
The notification control has a packet identity and no Takt task. The native
probe has a separate handwritten workflow. The timer observations
use canister and method identity. Using a Chat pointer for those cases would
misidentify the affected code.

## When a workflow finishes before its handler

The [callback probe](../../../tests/canisters/rrt-callback-probe/src/root/mod.rs)
allows one logical and one physical call at a time. Its `Step::Handler`
future calls `native_echo` directly. Takt retains no request bytes for these
handlers. The runner checks each input, execution ID, live node key, peer
call count and the sender's resource counters. After completion the probe
returns an empty key.
The host holds each peer reply until it has observed the first checkpoint.

| Input | While the reply is held | After releasing the peer |
| --- | --- | --- |
| 3 | The workflow is calling with one logical and one physical call. | The callback traps. Its sentinel write rolls back, cleanup runs once and the task blocks with an unknown outcome. Reconciliation supplies 103. |
| 4 | The sink has already published 104. Pending and logical counts are zero. One physical call still holds one permit and two callback units. KEEP rejects and preserves these counts. | The callback traps. Cleanup releases the physical charge and preserves 104. |
| 5 | The workflow is calling with one logical and one physical call. | A normal return without a sink blocks the task with an unknown outcome. The trap cleanup count stays at two. Reconciliation supplies 105. |

After drained KEEP the host rereads all three results. The last handler
checkpoint compares 105. A fresh native call takes the peer's count for
input 2 to two and the sender maps the reply to 102. The earlier call
checked slot reuse while input 1 was blocked.

`HandlerSafe` checks the schedule's physical lifetime and result rules.
The `ReleaseOnSink` mutant must violate `HandlerLifetime` at `earlySucceeded`
by returning the physical charge, permit and callback units early. The
`AssumeSuccess` mutant must violate `HandlerOutcome` at `missingBlocked`
by reporting success without a sink. The runner compares each preceding
checkpoint and rejects any additional differences at the fault. See
`model.checks` in the report for the exact changed fields.

## Chat failures

**Blind retry.** The safe control keeps the original task blocked. The mutant
clears uncertainty before the retry gate, even though the peer already applied
the request. TLC first exhibits `NoBlindRetry` failing after six actions.
The `Reduce` run permits ordered subsequences that still satisfy each
transition guard. Breadth-first search finds four actions. The ACK, peer
effect and malformed reply agree with the first three installed observations.
At the fourth action PocketIC returns `UnsafeRetry` while the mutant starts a
second attempt. The host cannot force the correct implementation to forget
uncertainty. The reduction is minimal within this schedule and abstraction.

**Receipt retention.** In a separate execution the same nonce is submitted
again after [Chat's bounded receiver history](../../../tests/canisters/rrt-chat/src/chat/mod.rs)
has evicted its receipt. TLC violates `PermanentDedup` at `redelivered`. The
installed observation has two effects, 302 receiver messages and 301 sender
copies. A different sender used one slot in the common target history. That
sender has its own local copy history, so the first sender's copy receipt is
still retained. This counterexample concerns a new execution after eviction.
It does not imply a second dispatch for the same Reactor frame.

## Evidence boundary

The [source inventory](../../proofs/delivery-replay/sources.toml) pins the
projection and its reviewed fixture bindings. The runner checks the PocketIC,
TLC and fixture runner hashes, and the identity and order of each observation.
Installed JSON stays under `executions/`. TLC logs and configurations stay
alongside the comparison report. Archive the original build receipts separately
for compiler, target and binary qualification.

The model groups the middle fill of 297 distinct messages into one checkpoint.
It abstracts over instruction use, elapsed nanoseconds and interleavings within
each checkpoint. The ACK snapshot is after both cleanup and delivery and
establishes no relative order between them. The host does not force a particular
system-unknown timeout, pre-dispatch failure or cleanup trap. This is finite
agreement at observable boundaries. The comparison supplies no proof of
arbitrary Rust code, compiler correctness or unbounded schedules.
