# TLA+ for a two-canister application

Can an order ship before the payment canister charges the customer?
[Order.tla](../../proofs/async-delivery/Order.tla) adds a shipment decision
to a shared asynchronous protocol. Change one rule to ship on the transport
acknowledgement and TLC finds this execution.

| Step | Order canister | Payment canister |
| --- | --- | --- |
| Send | Waits for the business result | No request yet |
| Receive | Waits for the acknowledgement | Stores a frame in its inbox |
| Acknowledge | Retires the transport frame | Charge still queued |
| Ship on acknowledgement | Releases the shipment | Zero charges |

The corrected rule waits for a successful business reply or explicit
reconciliation of that operation. Two invariants require both a charge and
confirmation. A separate reachability check requires a shipment to occur.
An app that never ships would pass both safety checks alone.

## Run the checks

Use Java on `PATH` and the [TLA+ tools 1.7.4 release](https://github.com/tlaplus/tlaplus/releases/tag/v1.7.4).
Both runners check the same JAR digest. The root tasks use a local copy and
perform no tool installation. To provision a missing JAR from the repo root,
run the following once.

```sh
(
  set -eu
  jar=cdk-rsx/tmp/rrt-tlc-cache/tla2tools-1.7.4.jar
  mkdir -p "$(dirname "$jar")"
  pin=936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88
  if [ ! -e "$jar" ]; then
    temp=$(mktemp "$jar.XXXXXX")
    trap 'rm -f "$temp"' EXIT
    curl -fsSL https://github.com/tlaplus/tlaplus/releases/download/v1.7.4/tla2tools.jar -o "$temp"
    echo "$pin  $temp" | sha256sum --check
    mv "$temp" "$jar"
  else
    echo "$pin  $jar" | sha256sum --check
  fi
)
```

In a [prepared checkout](../../../docs/testing.md), select the optional suite
or just the application example. Use a fresh output directory for each run.

```sh
python3 -B tools/test.py run --suite tla --jobs 2 --output tmp/tla-check
python3 -B tools/test.py run --task tla:async-delivery --output tmp/tla-app
```

The [Reactor suite](../../../cdk-rsx/crates/cdk-rsx-reactor/spec/README.md)
retains the original five models from Reactor
`be86e32e6638a2eee7439dfd4a889b654ac651ee`. It checks six finite cases and
ten deliberate failures for delivery, slots, subscriptions, scheduling and
round trips. These run independently of the smaller composition below.

The [application runner](../../tools/async_delivery.py) checks three positive
cases, eleven reachability witnesses and seven deliberate failures. Inspect
`tla-async-delivery/summary.json` in the run directory and the matching
configuration and trace, for example `ShipOnAck.cfg` and `ShipOnAck.txt`.
A `Never…` case deliberately asserts a state is unreachable and requires TLC
to contradict that assertion. The default `proof-audit:async-delivery` task
only checks [reviewed source hashes](../../tools/async_delivery.toml) and the
property inventory. It runs without Java.

The [shared launcher](../../tools/tlc_result.py) checks the JAR digest
and copies the verified bytes into an empty directory for TLC. This keeps
neighboring libraries named by the JAR manifest out of the search. Only
`PATH` passes through to Java.

## Use the model in an app

Set `harness` to this repository's absolute path. Start with the two Order
files in a fresh directory in your application. Only those two files belong
to the app. Keep the shared modules on TLC's library path.

```sh
lib="$harness/verification/proofs/async-delivery"
jar="$harness/cdk-rsx/tmp/rrt-tlc-cache/tla2tools-1.7.4.jar"
mkdir order-model && cd order-model
cp "$lib/Order.tla" "$lib/Order.cfg" .
run=$(mktemp -d)
cp "$jar" "$run/tlc.jar"
env -i PATH="$PATH" java -XX:+UseParallelGC -Xmx512m -DTLA-Library="$lib" -Djava.io.tmpdir="$run" \
  -cp "$run/tlc.jar" tlc2.TLC -workers 1 -fp 0 -seed 1 -metadir "$run/states" \
  -config Order.cfg Order.tla
```

Follow the `EXTENDS AsyncDelivery` example. Declare app state and initialize
it in the combined initial predicate. For every protocol action specify
which app state changes or stays unchanged. Guard decisions with information
the caller actually has. In this example `effects` is private peer state.
The invariant can inspect it, but the order canister must decide using
`task.phase`. Change `ShipOnAck` to `TRUE` in the app's copy of
[Order.cfg](../../proofs/async-delivery/Order.cfg) to reproduce the failure.
Add a reachable success case and a deliberately broken rule for each new claim.

## What the model checks

[AsyncDelivery](../../proofs/async-delivery/AsyncDelivery.tla) composes three
small modules. The starting state has one admitted operation, one immutable
frame awaiting dispatch, one sender callback slot and an empty peer inbox.

| Module | Modeled behavior | Important limits |
| --- | --- | --- |
| [ICCall](../../proofs/async-delivery/ICCall.tla) | Immediate refusal, committed dispatch, receipt, best-effort unknown outcome, late arrival, acknowledgement callback trap and cleanup | One late-arrival bit coalesces delayed copies of the same frame. A cleanup trap can strand the sender's charge. |
| [ReactorFrame](../../proofs/async-delivery/ReactorFrame.tla) | Reserve and release a slot, store a frame, suppress duplicate receipt, acknowledge and dispatch independently | The frame stands for fixed bytes and identity. No batching, prefix eviction, byte comparison or weighted capacity proof. |
| [TaktRemote](../../proofs/async-delivery/TaktRemote.tla) | One `Reconcile` task, logical deadline, outstanding address, decoded success, unknown result, manual retry gate and explicit resolution | Peer execution succeeds once dispatched. A decoded success and operator evidence are truthful. The reverse route is one abstract delivery step. |

The [IC System API](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/)
and [abstract behavior](https://docs.internetcomputer.org/references/ic-interface-spec/abstract-behavior/)
guide the call model. A committed peer effect can precede a trapped sender
callback. This model assumes the replica can start the callback. See the
[call model](ic-protocol.md#when-the-peer-traps-after-a-commit) for a
response consumed without running Wasm and a peer trapping after an earlier
commit. Cleanup starts from the caller's pre-callback state. A successful
cleanup can release capacity while leaving the original frame pending.
Replaying that frame is distinct from asking Takt for a new business attempt.
Compare the [callback fixture](../../../tests/pocketic/callback-safety.mjs)
with [Chat's handling of unknown results](../../../tests/canisters/rrt-chat/src/workflows/send/operations.rs).

After `SYS_UNKNOWN`, an older copy can still reach the peer even after the
sender has sent a retry. The `NeverRetryRace` witness checks that both
outcomes are possible from the same state. The peer can receive the old
copy first, or the IC can drop it and deliver the retry. Once the peer
receives the retry, `RequestOrder` rules out any later arrival of the older
copy. The `Overtake` control leaves that arrival enabled and must fail.

This follows [IC property 3](https://docs.internetcomputer.org/references/message-execution-properties/#property-3)
for delivered requests from the same sender to the same receiver. Use one
`ICCall` lane per pair. The example uses bounded waits. Choosing a different
deadline does not create a new queue. Replies, later business work and
other pairs can still interleave. See the [queue review](../../../research/verification/experiments/2026-12-17-ic-services/turns.md)
and the [payment example](peer-payment.md) with separate attempts.

[Safety](../../proofs/async-delivery/AsyncDelivery.cfg) runs without fairness.
Deadlock detection stays enabled. The model explicitly permits rest after
the business reply when no inbox or late message remains and transport has
drained or cleanup stranded it. The controls break duplicate suppression,
forget uncertainty, release capacity on deadline, retain trapped writes or
ship on an acknowledgement. Each must fail at its designated invariant.

[Progress](../../proofs/async-delivery/Progress.cfg) excludes cleanup traps.
It assumes strong fairness for successful sends, receives and acknowledgements
and weak fairness for peer execution and business reply delivery. TLC checks
that transport drains and the business outcome becomes done or blocked.
Removing acknowledgement fairness must produce a temporal counterexample.
No fairness assumption requires an operator to resolve a blocked operation.

These are finite [TLC model checks](https://lamport.azurewebsites.net/tla/tools.html).
They establish no correspondence to compiled Rust or Wasm. They omit parallel
workflows, actual resource limits, timers, upgrades and arbitrary peer code.
The [three-canister model](ic-protocol.md) covers competing operations,
timers and upgrades. The [downstream checks](../downstream-app-proofs.md)
include generated workflows and [installed replay](delivery-replay.md).
