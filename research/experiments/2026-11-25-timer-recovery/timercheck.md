# CDK timer recovery after running low on cycles

The missing regression test is a single canister that sends a timer self-call,
gets an out-of-cycles rejection while still above its freezing reserve, then
freezes from idle charges. After a cycles deposit, the original timers must run
on the same Wasm without a heartbeat or a wake call. The existing PocketIC
suite exercised the rejection and the freeze separately. The combined case
below now runs for a lone one-shot and for mixed timers, with the controls
and the cancellation case. [Results](README.md#rejection-freeze-and-top-up) [CDK recovery runner](../../../tests/pocketic/lifecycle/timer-recovery.mjs)

## What the sources establish

In the forum, `free` distinguishes a due global timer whose canister is already
frozen from a global timer whose handler enters Wasm and traps. In the reviewed
IC source, the replica prepays execution before clearing the one-shot global
timer. Failed prepayment leaves the deadline armed. A trap after the wake is
consumed can leave SDK registrations in memory with no wake scheduled. The
forum's library-specific observations are about `ic-cdk-timers` 1.0.0. [Forum thread, post 7](https://forum.dfinity.org/t/timers-and-frozen-canisters-cryostasis/74634) · [Reviewed IC source](https://github.com/dfinity/ic/blob/49a94778d9aff90139cadc4f9c14b98b2aae42a4/rs/execution_environment/src/execution/call_or_task.rs)

Motoko issue #6438 observed a third path. The global hook sent a dispatcher
self-call that the replica accepted for sending, then rejected before execution
with `IC0207` (`CanisterOutOfCycles`). Motoko discarded the future. The timer
queue stayed live while the global wake was already gone, before idle charges
froze the canister. A deposit made queries work again and the timer counter
stayed at zero. The issue also isolated a one-shot job rejected after the
dispatcher had run, which could lose the job itself. [Issue reproduction and diagnostics](https://github.com/caffeinelabs/motoko/issues/6438)

The merged Motoko fix arms a 60-second fallback before sending the dispatcher.
The dispatcher replaces that deadline when it runs. It retries one-shot jobs
on transient rejection and lets recurring jobs resume at their next tick. The
PR tests use a same-round burn to put the balance drop between send and
execution. Reviewers also flagged the cost of repeatedly waking a trapping or
delayed dispatcher. [Motoko PR](https://github.com/caffeinelabs/motoko/pull/6440) · [Merged timer code](https://github.com/caffeinelabs/motoko/blob/7b842ec4cb5a1680805beb09e79c11af87d3ceff/src/prelude/internals.mo#L518-L523) · [Merged test](https://github.com/caffeinelabs/motoko/blob/7b842ec4cb5a1680805beb09e79c11af87d3ceff/test/run-drun/timer-starve.drun) · [Review discussion](https://github.com/caffeinelabs/motoko/pull/6440#issuecomment-6141896407)

Our CDK sends directly to its private timer executor and handles rejections
in the response callback. It retries the rejected periodic occurrence while
keeping the single successor already scheduled. [CDK dispatch and retry](../../../cdk-rsx/crates/cdk-rsx-timers/src/global_timer.rs)

## Add the rejection, freeze, and top-up case

1. Use the timer probe and the pinned PocketIC 16.1.0 application subnet. Set a
   30-day freezing threshold and 1% compute allocation at creation. Record
   the module hash and balance. Calculate the reserve as 30 times
   `idle_cycles_burned_per_day`.
   Test a lone one-shot so a later periodic deadline cannot supply a wake.
   Repeat with a one-shot and both periodic modes, registered together in one
   fixture update. Use a long interval such as 24 hours to leave room for idle
   charging before the next tick.
2. Advance close to the first deadline while funded. Use a fixture burn to
   leave liquid headroom above the reserve, measured from the host after the
   update. If necessary, submit a second burn in the round the hook runs, as
   in Motoko's PR. Assert the observed order of hook, accepted send, burn if
   used, and reject before the private timer executor enters Wasm. The exact
   headroom depends on the Wasm and replica. The fixture's `keep` argument
   refers to liquid cycles inside the update after execution prepayment.
3. Capture the rejection before advancing into the freeze. Tie
   `CanisterOutOfCycles` to the private timer request using replica evidence
   or a test-only diagnostic. A generic reject-callback trace does not carry
   that proof. At this point the counter query must still succeed, the due
   callbacks must have zero committed runs, and the measured balance must
   still exceed the reserve.
4. Advance simulated time and tick until idle charges leave a positive balance
   below the same reserve. Require the replica to reject the counter query as
   frozen, with `CanisterOutOfCycles` if the structured code is exposed. Give
   the replica enough rounds to charge for the elapsed time and keep the next
   regular periodic deadline in the future. Before funding, check the full
   trace since the first deadline for zero private executor entries, including
   during any retry after the reject callback.
5. Deposit cycles into the same canister. Advance time and tick, using only
   read-only observations until it resumes. Check the original module hash.
   Use a fixed recovery window that ends before the first periodic successor
   is due, including for the lone one-shot. By then the one-shot must have
   run once and the mixed variant must have one run per periodic timer.
   Observe the next two regular deadlines. The one-shot must stay at one
   and each periodic count must increase by exactly one per deadline.

Run the same test on the baseline SDK and candidate with matched settings and
PocketIC. A recovering baseline establishes coverage. A failure is informative
only after the run proves the intended dispatch, rejection, and freeze order.

## Keep the controls that identify the failure boundary

| Case | Evidence to require |
| --- | --- |
| Frozen before the deadline | The query rejects as frozen before the deadline. Confirm the hook has no Wasm entry while frozen. The deposit alone lets the overdue registrations run. |
| Low balance before enqueue | The global hook enters Wasm with no executor entry or reject callback. Top-up recovers the original one-shot once. To claim an immediate `call_perform` failure, capture its nonzero return separately from the CDK's liquid-balance gate. |
| Accepted self-call rejected before execution | The existing same-round burn is the short isolation case. Assert rejection before funding and no executor entry before the reject. Check recovery of the due occurrence and one successor per periodic timer. |
| Consumed wake with retained queue | Use the fixture that explicitly disarms the wake before any dispatch. Observe that the overdue count stays at zero after a deposit. Register later work and verify the original due timer fires first. |
| Trap in the hook or a timer body | Keep the real hook-trap control for the old executor that polls unrelated futures before the hook commits. With the isolated hook, dispatch commits and the original timer runs. Keep the separate serial timer-body trap test and verify that later ticks run without replaying the failed occurrence. |

If the main case stalls, inspect the global deadline in a separate diagnostic
run after pending messages have settled. `global_timer_set` can return the
previous deadline, but using it to probe the alarm requires a replicated
update. A zero deadline while a self-call is still in flight is inconclusive.
[Issue diagnostics](https://github.com/caffeinelabs/motoko/issues/6438#additional-verification)

After the combined case, cover the cancellation concern from the PR in a
separate test. Cancel with the original handle after a transient rejection
and before the retry can enter the executor. Verify that a sibling still runs
and the canceled timer stays gone. [Motoko review on retry identity](https://github.com/caffeinelabs/motoko/pull/6440#issuecomment-6144665187)

## Reactor wake after a discarded timer

Status on 2026-11-25: reproduced and fixed for a trapped pump. The stop
trigger is established from source only. [Results](README.md#reactor-wake-after-a-discarded-timer)

Reactor drives its scheduler with two one-shot timers, an immediate wake and
a deadline. It saves each timer's handle and skips a new wake while the
immediate handle is set. The timer body clears the handle as its first step.
[Reactor controller](../../../cdk-rsx/crates/cdk-rsx-reactor/src/ic.rs)

The timers crate retries a rejected self-call only for reject codes 2 and 6.
Any other code discards a one-shot without running it again. If the body's
message was rolled back or never ran, the saved handle stayed set and named
a timer that no longer existed. Later wake requests returned early. A stale
deadline handle likewise stopped the same deadline from being registered
again. Work then waited until some other path ran a scheduler turn.

The replica source at `49a94778d9aff90139cadc4f9c14b98b2aae42a4` gives two
triggers. The local checkout had uncommitted changes in the cited files, so
the line references in the review are from that working tree.

| Trigger | What the source shows |
| --- | --- |
| The pump traps before its first await | The callee's heap changes roll back. The caller's reject callback runs with code 5. |
| A wake is in flight when the canister is stopped | The queued self-call is rejected with `CanisterStopping`, also code 5, without running. The callback still runs while stopping. |

The second trigger needs no fault. A stop followed by a start, with no
upgrade, would leave the handle stale. An upgrade rebuilds the controller.
Code 5 also covers an exceeded instruction or Wasm memory limit. The same
review confirms that `global_timer_set` is allowed in reject and cleanup
callbacks, and that a deadline set while stopping survives the restart.

What was done:

1. The Reactor callback probe gained a `pump_fault` switch that traps each
   pump reaching the send driver. On the SDK before the fix, one trapped
   pump left the saved frame unsent after the fault was cleared and a day
   had passed. A stop and start did not help, and a frame arriving from the
   peer was not processed. [Probe](../../../tests/canisters/rrt-callback-probe/README.md)
2. Each controller timer now carries a guard. When the timers crate drops
   the timer unrun, the guard clears the stale handle and schedules a pump
   60 seconds later. Reactor's own cancellations take the handle first, so
   they do not trigger it.
3. The new case passes with the fix. A pump that keeps trapping runs once
   per delay. After the fault clears, the next retry delivers the saved
   frame once and later sends work normally.
   [Runner](../../../tests/pocketic/lifecycle/reactor-wake-recovery.mjs)

Run it through `tools/test.py run --task integration:reactor-wake-recovery`.

Decided on 2026-11-25:

- The 60-second delay stays. It also holds back healthy work that arrives
  after a trapped pump, unless a deadline pump completes first.
- The measured Heavy16 cost of the guard is accepted.
- The stop trigger also drops an in-flight one-shot for any application that
  uses the timers crate directly. The timers crate cannot tell that
  rejection from a trap by its code. It stays as it is.

Still open: no test puts a wake in flight at the moment of a stop. The fix
covers that path by the same mechanism, but only the trapped pump was
exercised.

Run the PocketIC cases through `tools/test.py run --task integration:timer-recovery`.
Use test-only observation and fault injection for the starvation paths.
[Harness guide](../../../docs/testing.md) · [Prior recovery results](README.md)
