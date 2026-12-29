use std::{ops::ControlFlow, time::Duration};

use cdk_rsx_executor::MethodHandle;
use cdk_rsx_executor::lifecycle::ReclaimableKey as _;
use slotmap::Key;

use crate::state::{self, ALL_CALLS, TASKS, TIMERS, Task, TaskId, Timer};

/// How long the global timer waits after a dispatch it could not pay for.
/// The due timers stay queued in order. A deposit cannot run Wasm, so this
/// also bounds the delay before funded work resumes in an unfrozen canister.
const STARVED_RETRY_NANOS: u64 = 60_000_000_000;

/// Why the global timer stopped before draining its due timers.
enum Deferral {
    /// The condition clears as outstanding calls return.
    NextRound,
    /// The canister cannot pay for the self-call.
    Starved,
}

fn reschedule_timer(id: TaskId, base: u64, interval: Duration, retry: bool) {
    // The original dispatch already advanced the periodic schedule.
    if retry {
        return;
    }
    match base.checked_add(interval.as_nanos() as u64) {
        Some(time) => {
            TIMERS.with_borrow_mut(|timers| {
                timers.push(Timer::new(id, time));
            });
        }
        None => cdk_rsx_sys::debug_print(
            format!(
                "[cdk-rsx-timers] Failed to reschedule task (needed {interval}, currently {base}, \
                    and this would exceed u64::MAX)",
                interval = interval.as_nanos()
            )
            .as_bytes(),
        ),
    }
}

// This function is called by the IC at or after the timestamp provided to `ic0.global_timer_set`.
#[unsafe(export_name = "canister_global_timer")]
extern "C" fn global_timer() {
    if cdk_rsx_executor::dispatch::is_paused() {
        return;
    }
    cdk_rsx_executor::in_tracking_executor_context_without_poll(|| {
        let mut canister_self = [0; 32];
        let canister_self = {
            let sz = cdk_rsx_sys::canister_self_size();
            cdk_rsx_sys::canister_self_copy(&mut canister_self[..sz], 0);
            &canister_self[..sz]
        };
        // All the calls are made concurrently, according only to the timestamp we *started* with.
        // This allows us to use the minimum number of execution rounds, as well as avoid any race conditions.
        // The only thing that can happen interleavedly is canceling a task, which is seamless by design.
        let now = cdk_rsx_sys::time();
        let mut insn_count = 0;
        let mut first = true;
        let mut starved = false;
        // Pop in timestamp/insertion order against the one captured `now`.
        // Release the heap before dispatch: error cleanup may drop captures
        // whose destructors schedule or cancel another registration.
        loop {
            if first {
                first = false;
            } else if insn_count == 0 {
                insn_count = cdk_rsx_sys::performance_counter(0);
            } else if insn_count * 3 + cdk_rsx_sys::performance_counter(0) > 40_000_000_000 {
                cdk_rsx_sys::debug_print(
                    b"[cdk-rsx-timers] canister_global_timer: approaching instruction limit, \
                    deferring remaining timers to next round",
                );
                break;
            }
            let timer = TIMERS.with_borrow_mut(|timers| {
                if timers.peek().is_some_and(|timer| timer.time <= now) {
                    timers.pop()
                } else {
                    None
                }
            });
            let Some(timer) = timer else { break };
            match do_timer(timer, canister_self, now) {
                ControlFlow::Continue(()) => continue,
                ControlFlow::Break((timer, deferral)) => {
                    TIMERS.with_borrow_mut(|timers| timers.push(timer));
                    starved = matches!(deferral, Deferral::Starved);
                    break;
                }
            }
        }

        if starved {
            // Rearming at the overdue head would run this hook every round
            // until the balance changes.
            state::defer_ic0_timer(now.saturating_add(STARVED_RETRY_NANOS));
        } else {
            state::rearm_ic0_timer();
        }
    });
}

fn do_timer(timer: Timer, canister_self: &[u8], now: u64) -> ControlFlow<(Timer, Deferral)> {
    let timer_scheduled_time = timer.time;
    let retry = timer.is_retry();
    if TASKS.with_borrow(|tasks| tasks.contains_key(timer.task)) {
        let task_id = timer.task;
        // 1. Check global ratelimit
        if ALL_CALLS.get() >= 250 {
            cdk_rsx_sys::debug_print(
                format!(
                    "[cdk-rsx-timers] canister_global_timer: \
                    too many concurrent timer calls ({}), deferring timer to next round",
                    ALL_CALLS.get()
                )
                .as_bytes(),
            );
            return ControlFlow::Break((timer, Deferral::NextRound));
        } else {
            let skip = TASKS.with_borrow(|tasks| {
                let task = &tasks[task_id];
                match &task {
                    // 2. Check per-timer ratelimit
                    Task::Repeated {
                        interval,
                        concurrent_calls,
                        ..
                    } => {
                        if *concurrent_calls >= 5 {
                            cdk_rsx_sys::debug_print(
                                format!(
                                    "[cdk-rsx-timers] canister_global_timer: \
                                    too many concurrent calls for single timer ({}), \
                                    skipping this attempt",
                                    concurrent_calls
                                )
                                .as_bytes(),
                            );
                            // Reschedule based on `now`, not `timer_scheduled_time`,
                            // intentionally skipping intermediate executions.
                            reschedule_timer(task_id, now, *interval, retry);
                            return true; // skip
                        }
                    }
                    // 3. Check serial timer is available
                    Task::RepeatedSerialBusy { interval } => {
                        reschedule_timer(task_id, timer_scheduled_time, *interval, retry);
                        return true; // skip
                    }
                    _ => (),
                }
                false // do not skip
            });
            if skip {
                return ControlFlow::Continue(());
            }
        }
        // This is the biggest hack in this code. If a callback was called explicitly, and trapped,
        // the rescheduling step wouldn't happen. The closest thing to a catch_unwind that's available
        // here is performing an inter-canister call to ourselves; traps will be caught at the call
        // boundary. This invokes a meaningful cycles cost, and should an alternative for catching traps
        // become available, this code should be rewritten.
        let env = Box::new(CallEnv {
            timer,
            method_handle: cdk_rsx_executor::extend_current_method_context(),
        });
        const METHOD_NAME: &str = "<cdk-rsx internal> timer_executor";
        let arguments = cdk_rsx_wire::encode_request(
            crate::TIMER_METHOD_ID,
            &task_id.data().as_ffi(),
            crate::TIMER_LIMITS,
        )
        .expect("SDK timer request must fit its compiled allowance");
        // 4. Check canister has enough cycles to pay for the call
        let liquid_cycles = cdk_rsx_sys::canister_liquid_cycle_balance128();
        let cost = cdk_rsx_sys::cost_call(METHOD_NAME.len() as u64, arguments.len() as u64);
        // --- no allocations between the liquid cycles check and call_perform
        if liquid_cycles < cost {
            // Report the first decline of an episode, not every retry.
            if !state::STARVED.replace(true) {
                cdk_rsx_sys::debug_print(
                    b"[cdk-rsx-timers] unable to schedule timer: not enough liquid cycles",
                );
            }
            return ControlFlow::Break((env.timer, Deferral::Starved));
        }
        let env = Box::<CallEnv>::into_raw(env) as usize;
        // 5. Make self-call with the timer ID as argument
        // SAFETY:
        // - `timer_scope_callback` is intended as an entrypoint and therefore can be called as both
        //      reply and reject fn for ic0.call_new.
        // - `timer_scope_cleanup` is intended as an entrypoint and therefore can be called as
        //      cleanup fn for ic0.call_on_cleanup.
        // - `state_ptr` is a pointer created via Box::<CallEnv>::into_raw, and can therefore
        //      be passed as the userdata for `callback` and `cleanup`.
        // - if-and-only-if ic0.call_perform returns 0, exactly one of `timer_scope_callback` or
        //      `timer_scope_cleanup` receive ownership of `state_ptr`
        // - both functions deallocate `state_ptr`, and this enclosing function deallocates
        //      `state_ptr` if ic0.call_perform returns !=0, and therefore `state_ptr`'s ownership
        //      can be passed to FFI without leaking memory.
        unsafe {
            cdk_rsx_sys::call_new(
                canister_self,
                METHOD_NAME,
                timer_scope_callback,
                env,
                timer_scope_callback,
                env,
            );
            cdk_rsx_sys::call_on_cleanup(timer_scope_cleanup, env);
        }
        cdk_rsx_sys::call_with_best_effort_response(300);
        cdk_rsx_sys::call_data_append(&arguments);
        let errcode = cdk_rsx_sys::call_perform();
        // ---allocations resumed
        if errcode != 0 {
            // SAFETY:
            // - We just created this from a Box<CallEnv>
            // - A nonzero error code from call_perform releases ownership back to us
            let env = unsafe { Box::from_raw(env as *mut CallEnv) };
            cdk_rsx_sys::debug_print(
                format!(
                    "[cdk-rsx-timers] canister_global_timer: \
                    call_perform failed with error code {errcode}"
                )
                .as_bytes(),
            );
            // If the attempted call failed, we will try to execute the timer again later.
            // This error most likely will recur if any more timers are scheduled this round.
            // The balance passed the gate above. Queue and callback limits
            // clear within rounds.
            return ControlFlow::Break((env.timer, Deferral::NextRound));
        } else {
            state::STARVED.set(false);
            // 6: Add this call to the semaphores
            state::increment_all_calls();
            // A regular periodic tick advances when it dispatches successfully.
            TASKS.with_borrow_mut(|tasks| {
                let task = &mut tasks[task_id];
                task.increment_concurrent();
                // 7: Reschedule repeated timers
                if let Task::Repeated { interval, .. } | Task::RepeatedSerial { interval, .. } =
                    task
                {
                    reschedule_timer(task_id, timer_scheduled_time, *interval, retry);
                }
            })
        }
    }
    ControlFlow::Continue(())
    // Execution diverts to timer_executor.rs, then resumes in timer_scope_callback.
}

struct CallEnv {
    timer: Timer,
    method_handle: MethodHandle,
}

/// # Safety
///
/// This function must only be passed to the IC with a pointer from Box::<CallEnv>::into_raw as userdata.
unsafe extern "C" fn timer_scope_callback(env: usize) {
    // 8. Remove this call from the semaphores
    state::decrement_all_calls();
    // SAFETY: This function is only ever called by the IC, and we only ever pass a Box<CallEnv> as userdata.
    let CallEnv {
        timer,
        method_handle,
    } = *unsafe { Box::<CallEnv>::from_raw(env as *mut CallEnv) };
    cdk_rsx_executor::in_callback_executor_context_for(method_handle, || {
        let task_id = timer.task;
        TASKS.with_borrow_mut(|tasks| {
            tasks.get_mut(task_id).map(|t| {
                t.decrement_concurrent();
            })
        });
        let reject_code = cdk_rsx_sys::msg_reject_code();
        // 9. Handle the result of the timer execution; reschedule on transient error
        match reject_code {
            0 => {
                let size = cdk_rsx_sys::msg_arg_data_size();
                assert!(
                    size <= crate::TIMER_LIMITS.bytes,
                    "SDK timer response exceeds allowance"
                );
                let mut bytes = [0; crate::TIMER_LIMITS.bytes];
                cdk_rsx_sys::msg_arg_data_copy(&mut bytes[..size], 0);
                cdk_rsx_wire::decode_response::<()>(
                    crate::TIMER_METHOD_ID,
                    &bytes[..size],
                    crate::TIMER_LIMITS,
                )
                .expect("invalid SDK timer response");
            }
            // The IC refuses self-calls while stopping (code 5). A one-shot
            // that entered its handler has already left the task table.
            code if matches!(code, 2 | 6)
                || (code == 5
                    && cdk_rsx_sys::canister_status() == 2
                    && TASKS.with_borrow(|tasks| {
                        matches!(tasks.get(task_id), Some(Task::Once(_)))
                    })) =>
            {
                log_rejection("timer call rejected, retrying", code);
                // The task may already have run or been canceled.
                if TASKS.with_borrow(|tasks| tasks.contains_key(task_id)) {
                    TIMERS.with_borrow_mut(|timers| timers.push(timer.into_retry()));
                    state::rearm_ic0_timer();
                }
                return;
            }
            code => log_rejection("timer failed", code),
        }
        // 10. Delete one-shot tasks
        remove_terminal_once(task_id);
    });
}

fn remove_terminal_once(task_id: TaskId) {
    let terminal = TASKS.with_borrow_mut(|tasks| match tasks.get(task_id) {
        // The execution may have trapped before removing its one-shot task.
        Some(Task::Once(_)) => tasks.remove(task_id),
        Some(Task::Invalid) => unreachable!(
            "[cdk-rsx-timers] internal error: invalid task state in global timer await callback"
        ),
        _ => None,
    });
    // A captured cancellation/recovery guard may schedule or clear another
    // timer. No timer-table borrow may survive into user destruction.
    drop(terminal);
}

fn log_rejection(outcome: &str, code: u32) {
    let reject_data_size = cdk_rsx_sys::msg_reject_msg_size();
    let mut reject_data = Vec::with_capacity(reject_data_size);
    cdk_rsx_sys::msg_reject_msg_copy_uninit(
        &mut reject_data.spare_capacity_mut()[..reject_data_size],
        0,
    );
    // SAFETY: ic0.msg_arg_data_copy fully initializes the vector up to reject_data_size.
    unsafe {
        reject_data.set_len(reject_data_size);
    }
    cdk_rsx_sys::debug_print(
        format!(
            "[cdk-rsx-timers] {outcome} (code {code}): {}",
            String::from_utf8_lossy(&reject_data)
        )
        .as_bytes(),
    )
}

/// # Safety
///
/// This function must only be passed to the IC with a pointer from Box::<CallEnv>::into_raw as userdata.
unsafe extern "C" fn timer_scope_cleanup(env: usize) {
    // SAFETY: only an owned Box<CallEnv> is registered for this callback.
    let env = *unsafe { Box::from_raw(env as *mut CallEnv) };
    cleanup_env(env);
    cdk_rsx_sys::debug_print(b"[cdk-rsx-timers] internal error: trap in scope callback");
}

fn cleanup_env(env: CallEnv) {
    let CallEnv {
        timer,
        method_handle,
    } = env;
    cdk_rsx_executor::in_trap_recovery_context_for(method_handle, || {
        // The failed callback's decrements were rolled back before cleanup.
        state::decrement_all_calls();
        let terminal = TASKS.with_borrow_mut(|tasks| {
            if let Some(task) = tasks.get_mut(timer.task) {
                task.decrement_concurrent();
                if matches!(task, Task::Once(_)) {
                    return tasks.remove(timer.task);
                }
            }
            None
        });
        // Drop user captures without holding the timer table borrow.
        drop(terminal);
        cdk_rsx_executor::cancel_all_tasks_attached_to_current_method();
    });
}

#[cfg(test)]
mod cleanup_tests {
    use super::*;
    #[test]
    fn rejected_once_drops_recovery_capture_outside_timer_table_borrow() {
        use std::{
            cell::Cell,
            future::Future,
            pin::Pin,
            rc::Rc,
            task::{Context, Poll},
        };
        struct Recovery(Rc<Cell<bool>>);
        impl Future for Recovery {
            type Output = ();
            fn poll(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<()> {
                Poll::Ready(())
            }
        }
        impl Drop for Recovery {
            fn drop(&mut self) {
                TASKS.with_borrow_mut(|tasks| {
                    tasks.insert(Task::Once(Box::pin(async {})));
                });
                self.0.set(true);
            }
        }
        let ran = Rc::new(Cell::new(false));
        let id = TASKS
            .with_borrow_mut(|tasks| tasks.insert(Task::Once(Box::pin(Recovery(ran.clone())))));
        remove_terminal_once(id);
        assert!(ran.get());
        assert!(!TASKS.with_borrow(|tasks| tasks.contains_key(id)));
        let tasks = TASKS.with_borrow_mut(std::mem::take);
        drop(tasks);
    }
    #[test]
    fn cleanup_releases_context_and_counters_after_last_sibling() {
        let id = TASKS.with_borrow_mut(|tasks| {
            tasks.insert(Task::Repeated {
                func: Box::new(|| Box::pin(async {})),
                interval: Duration::from_secs(1),
                concurrent_calls: 2,
            })
        });
        let (first, second) = cdk_rsx_executor::in_tracking_executor_context(|| {
            (
                cdk_rsx_executor::extend_current_method_context(),
                cdk_rsx_executor::extend_current_method_context(),
            )
        });
        ALL_CALLS.set(2);
        assert!(!cdk_rsx_executor::is_idle());
        let env = |method_handle| CallEnv {
            timer: Timer::new(id, 0),
            method_handle,
        };
        cleanup_env(env(first));
        assert!(!cdk_rsx_executor::is_idle());
        assert_eq!(ALL_CALLS.get(), 1);
        cleanup_env(env(second));
        assert!(cdk_rsx_executor::is_idle());
        assert_eq!(ALL_CALLS.get(), 0);
        TASKS.with_borrow_mut(|tasks| {
            let Task::Repeated {
                concurrent_calls, ..
            } = tasks.remove(id).unwrap()
            else {
                unreachable!()
            };
            assert_eq!(concurrent_calls, 0);
        });
    }
}

#[cfg(test)]
mod retry_tests {
    use super::*;

    #[test]
    fn overdue_busy_serial_preserves_a_due_peer_across_rearms() {
        for budget in [1, 7, 32, 250] {
            state::shutdown().unwrap();
            let (busy, peer) = TASKS.with_borrow_mut(|tasks| {
                let busy = tasks.insert(Task::RepeatedSerialBusy {
                    interval: Duration::from_nanos(1),
                });
                let peer = tasks.insert(Task::Once(Box::pin(async {})));
                (busy, peer)
            });
            TIMERS.with_borrow_mut(|q| {
                q.push(Timer::new(busy, 10));
                q.push(Timer::new(peer, 291));
            });
            ALL_CALLS.set(1);
            // Exercise the real busy path. Supply a synthetic yield every
            // 'budget' heap pops, before crossing the IC self-call boundary.
            for scheduled in 10..291 {
                let tick = TIMERS.with_borrow_mut(|q| q.pop().unwrap());
                assert_eq!((tick.task, tick.time), (busy, scheduled));
                assert!(do_timer(tick, &[], 10_000).is_continue());
                if (scheduled - 9) % budget == 0 {
                    state::rearm_ic0_timer();
                }
                assert_eq!(ALL_CALLS.get(), 1);
            }
            // The equal-time successor was inserted after the independent
            // timer. No extra self-call or duplicate successor appeared.
            TIMERS.with_borrow(|q| {
                assert_eq!(q.len(), 2);
                let head = q.peek().unwrap();
                assert_eq!((head.task, head.time), (peer, 291));
            });
            crate::clear_timer(peer);
            TIMERS.with_borrow(|q| {
                assert_eq!(q.len(), 1);
                assert_eq!(q.peek().unwrap().time, 291);
            });
            crate::clear_timer(busy);
            assert!(TIMERS.with_borrow(|q| q.is_empty()));
            assert!(state::shutdown().is_err());
            state::decrement_all_calls();
        }
        state::shutdown().unwrap();
    }

    #[test]
    fn retry_keeps_the_original_periodic_successor() {
        let id = TaskId::null();
        let tick = Timer::new(id, 100);
        let later_registration = Timer::new(id, 100);
        let interval = Duration::from_nanos(10);
        reschedule_timer(id, tick.time, interval, tick.is_retry());

        let retry = tick.into_retry();
        assert!(retry > later_registration);
        reschedule_timer(id, retry.time, interval, retry.is_retry());
        reschedule_timer(id, 200, interval, retry.is_retry());

        TIMERS.with_borrow(|timers| {
            assert_eq!(timers.len(), 1);
            let successor = timers.peek().unwrap();
            assert_eq!(successor.time, 110);
            assert!(!successor.is_retry());
        });
        state::shutdown().unwrap();
    }
}
