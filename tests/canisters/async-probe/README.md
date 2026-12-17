# Async scope probe

A small SDK-only canister: `roundtrip(target, value)` records a saved counter,
ends its root frame, awaits the target's ordinary `echo` method, then records the
outcome in a fresh frame. `stats` exposes its durable counters. A missing target
or rejected response is returned as an error and counted; it does not reinterpret
or retry the call under a new identity.

`trap_after_increment` intentionally traps after a retained write, for actual IC
rollback checks. Native tests check the separate-frame state transitions and
service rebind; only actual Wasm/PocketIC can check exports, suspension and rollback.
This is an SDK lifecycle fixture, not a durable retry or delivery protocol.

## Callback writes and authority

The [installed lifecycle test](../../pocketic/sdk-lifecycle.mjs) runs
`guarded_roundtrip` on a fresh pair of disposable canisters. The caller
counts starts before awaiting the peer. The peer increments its own counter
and returns the new value. The callback counts completions and saves the
returned value in a separate `guarded_value` field only under the original
user's exact grant epoch.

* A 16-byte Wire reply commits all three turns. A 17-byte reply exceeds the
  method limit. The earlier start and peer increment persist through KEEP,
  while the callback's completion and protected value write roll back.
  The test checks raw update rejection before decoding a client response.
* The peer is a controller of this test caller. It can revoke the user's
  exclusive grant by taking it, complete a nested operation, and regrant
  the user before replying to the original call. The restored user has a
  different epoch. The stale callback records a rejected completion and
  leaves the nested result intact. A fresh request succeeds.

The exclusive grant applies only to this probe. The peer's controller
authority forces a reproducible ordering for the test. The app explicitly
checks the epoch on resume. General SDK entry guards do not do this for it.
The lifecycle test exercises same-image KEEP only, starting with the
current disposable counters layout.

The root owns an opaque Counters module and one declared transient APP. The SDK
owns the global transient allocator and rejects KEEP while callbacks/tasks remain.
After full draining, teardown releases APP and SDK registrations before the clean
handoff; the closed catalog is admitted before reopening retained memory.

The timer probe tests one-shot, concurrent and serial interval timers on a
PocketIC application subnet. Run it with the root test task
`integration:timer-recovery`. The case for a lost wake intentionally clears
the fixture's physical timer while leaving its SDK queue intact. The cycles
cases use the IC's freezing threshold and self-call accounting. They cover
a self-call rejected for cycles before the canister freezes, the retry
delay of a hook that cannot pay for its dispatch, and cancellation of a
rejected timer before its retry runs. A separate
case traps in a real callback and checks that the original serial timer
keeps running after cleanup.
The freeze case with an already-woken migratory future checks that the
global hook commits its dispatch before that future runs in the timer's
self-call.
[Timer recovery runner](../../pocketic/lifecycle/timer-recovery.mjs)
