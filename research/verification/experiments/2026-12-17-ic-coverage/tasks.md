# A heartbeat can move a deadline and lose the next wakeup

One canister has one global timer. Keep each pending job and deadline in
durable state. Check that the job is still due before applying an effect,
and program the timer again from the remaining jobs before returning.
A trap can discard even this last step. Give the app another way to
resume work, such as a later authorized update.

## A schedule the immediate eligibility check misses

The [System API](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/#global-timer)
leaves scheduling to the implementation. A direct reading of the
[abstract transition](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/abstract-behavior.md#L1172-L1215)
checks the current deadline and clears it just before running the timer.
The reviewed replica can choose both tasks at the start of a round.

1. An update arms a timer. Its first invocation rearms a due deadline.
2. The next round queues the heartbeat before the timer. The heartbeat
   reads the old due deadline and replaces it with a distant one.
3. The queued timer still starts, clearing the replacement. A handler
   that simply returns because work is premature leaves the order live
   with the timer off. Reprogramming the saved deadline fixes this case.

The [probe](../../../../tests/pocketic/ic-wake/README.md) observed this
sequence and a queued timer invocation after cancellation. A timer that
traps after staging a rearm leaves the original job pending and the timer
off. A system task trying to reply produces the same observed rollback.

## Low memory

The hook runs once per continuous interval of pressure. A failed
prepayment can temporarily remove its ready status in the replica. A
callback or successful settings update can cause a recheck. The replica
rechecks after applying execution results even on failure or unchanged
usage. Guard each callback independently of the hook.

The replica also queues the low-memory task without checking for an
export. It marks the task executed on removal before validating the
method. `NeverMissing` exercises that transition with a missing handler
and a pending timer. See `rs/replicated_state/src/canister_state/system_state.rs`
lines 2622–2638, `system_state/task_queue.rs` lines 29–46 and
`rs/execution_environment/src/execution/common.rs` lines 317–340.

The [management reference](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/management-canister.md#L141-L146)
describes zero threshold as disabling the hook. With the limit and
threshold both set explicitly to zero, the installed probe still
observed the hook on a one-page heap. This agrees with the literal
[abstract rule](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/abstract-behavior.md#L1265-L1286)
and replica condition `limit < used + threshold`. The growth check has
its own convention for zero. An absent limit also differs from an
explicit zero in the reviewed hook implementation.

## Source and bounds

The review began at harness `9b79e9c5c3ad11121607aadaada39a79f8930659`,
SDK tree `9881a0c4751c6f30309c671e620188b1f267d971`. In the linked
spec revision see also `canister-interface.md` lines 106, 152–187 and
829–837, and `abstract-behavior.md` lines 1079–1081, 1130–1259,
1317, 1414–1497 and 6164–6170. The paths below are relative to
`/srv/shared/ic/rs`, local tree based on
`49a94778d9aff90139cadc4f9c14b98b2aae42a4` with instrumentation.

- Under `execution_environment/src/`, `scheduler.rs` lines 349–404,
  507–516, 675–687 and 2352–2449 select, order and discard round tasks.
  `scheduler/round_schedule.rs` lines 806–816 check exports and time.
  See also `replicated_state/src/canister_state/execution_state.rs`
  lines 290–308 and `types/types/src/lib.rs` lines 384–408.
- In the same execution directory, `execution/common.rs` lines 317–356
  validate status and method without rechecking time.
  `execution/call_or_task.rs` lines 118–159, 444–515 and 680–713
  handle prepayment, clear the timer and apply execution results.
  `embedders/src/wasmtime_embedder/system_api.rs` lines 2823–2843 and
  3360–3391 cover reply and timer APIs.
- Under `replicated_state/src/canister_state/system_state/`,
  `task_queue.rs` lines 28–87 and 268–292 prioritize the hook and
  compare heap sizes. `types/management_canister_types/src/lib.rs`
  lines 4783–4807 define its three states. Under
  `execution_environment/src/`, see `execution/common.rs` lines
  1125–1130, `execution_environment.rs` lines 2598–2612 and tests in
  `execution_environment/tests/canister_task.rs` lines 578–612 and 1201–1316.

[ICSystemTasks](../../../../verification/targets/ic/ICSystemTasks.tla)
separates eligibility, a captured task set and application commit.
[WakeDesk](../../../../verification/targets/ic/examples/WakeDesk.tla) covers
one order, two timer turns, either order with one heartbeat, an optional
missed opportunity and a possible repair. Memory checks cover one heap,
seven settings, one optional prepayment failure and a callback recheck.
TLC 1.7.4 explored 344 states, reached 14 witnesses and caught 12 faults.
Three fresh private PocketIC runs produced identical reports matching
14 observations. This omits exact resource budgets, arbitrary scheduling,
time slicing, module changes and proof of progress. It does not establish
that the SDK scheduler recovers every missed wakeup.
