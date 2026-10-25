use std::{mem, time::Duration};

use slotmap::KeyData;

use crate::state::{SerialClosure, TASKS, Task, TaskId};

// A running timer may have been cancelled while its future was suspended or
// while invoking its factory. Never resurrect it, and drop captured values
// outside TASKS so destructors can safely schedule/cancel other timers.
fn restore_if_present(task_id: TaskId, task: Task) {
    let mut replacement = Some(task);
    TASKS.with_borrow_mut(|tasks| {
        if let Some(slot) = tasks.get_mut(task_id) {
            *slot = replacement.take().unwrap();
        }
    });
    drop(replacement);
}

#[cfg_attr(
    target_family = "wasm",
    unsafe(export_name = "canister_update <cdk-rsx internal> timer_executor")
)]
#[cfg_attr(
    not(target_family = "wasm"),
    unsafe(export_name = "canister_update_cdk_rsx_internal.timer_executor")
)]
extern "C" fn timer_executor() {
    cdk_rsx_executor::in_tracking_executor_context(|| {
        let mut caller = [0; 32];
        let caller = {
            let sz = cdk_rsx_sys::msg_caller_size();
            cdk_rsx_sys::msg_caller_copy(&mut caller[..sz], 0);
            &caller[..sz]
        };
        let mut canister_self = [0; 32];
        let canister_self = {
            let sz = cdk_rsx_sys::canister_self_size();
            cdk_rsx_sys::canister_self_copy(&mut canister_self[..sz], 0);
            &canister_self[..sz]
        };

        if caller != canister_self {
            cdk_rsx_sys::trap(
                b"This function is internal to cdk-rsx and should not be called externally.",
            );
        }

        // timer_executor is only called by the canister itself (from global_timer),
        // so we can safely assume that the argument is a valid TimerId (u64).
        // And we don't need decode_one_with_config/DecoderConfig to defend against a malicious payload.
        assert!(cdk_rsx_sys::msg_arg_data_size() == 8);
        let mut arg_bytes = [0; 8];
        cdk_rsx_sys::msg_arg_data_copy(&mut arg_bytes, 0);
        let task_id = u64::from_be_bytes(arg_bytes);
        let task_id = TaskId::from(KeyData::from_ffi(task_id));

        // We can't be holding `TASKS` when we call the function, because it may want to schedule more tasks.
        // Instead, we swap the task out in order to call it, and then either swap it back in, or remove it.
        let task = TASKS.with_borrow_mut(|tasks| {
            if let Some(task) = tasks.get_mut(task_id) {
                // Replace with Invalid to take ownership.
                // The Invalid variant should not last past the end of this function.
                Some(mem::replace(task, Task::Invalid))
            } else {
                None
            }
        });
        if let Some(task) = task {
            // Each branch should:
            // - remove the Invalid task state OR panic, before any awaits
            // - call msg_reply OR panic when done
            match task {
                Task::Once(fut) => {
                    cdk_rsx_executor::spawn_protected(async move {
                        fut.await;
                        cdk_rsx_sys::msg_reply();
                    });
                    // Invalid cleared in the same round
                    TASKS.with_borrow_mut(|tasks| tasks.remove(task_id));
                }
                Task::Repeated {
                    mut func,
                    interval,
                    concurrent_calls,
                } => {
                    let invocation = func();
                    // Invalid cleared in the same round
                    restore_if_present(
                        task_id,
                        Task::Repeated {
                            func,
                            interval,
                            concurrent_calls,
                        },
                    );
                    cdk_rsx_executor::spawn_protected(async move {
                        invocation.await;
                        cdk_rsx_sys::msg_reply();
                    });
                }
                Task::RepeatedSerial { func, interval } => {
                    // Invalid cleared in the same round
                    TASKS.with_borrow_mut(|tasks| {
                        tasks[task_id] = Task::RepeatedSerialBusy { interval };
                    });
                    cdk_rsx_executor::spawn_protected(async move {
                        // Option for `take` in Drop; always Some
                        struct ReplaceGuard(Option<Box<dyn SerialClosure>>, Duration, TaskId);
                        impl Drop for ReplaceGuard {
                            fn drop(&mut self) {
                                let func = self.0.take().unwrap();
                                let interval = self.1;
                                let task_id = self.2;
                                restore_if_present(
                                    task_id,
                                    Task::RepeatedSerial { func, interval },
                                );
                            }
                        }
                        let mut guard = ReplaceGuard(Some(func), interval, task_id);
                        guard.0.as_mut().unwrap().call().await;
                        cdk_rsx_sys::msg_reply();
                    });
                }
                Task::RepeatedSerialBusy { .. } => {
                    // Invalid cleared in the same round
                    TASKS.with_borrow_mut(|tasks| {
                        tasks[task_id] = task;
                    });
                    cdk_rsx_sys::msg_reply();
                }
                Task::Invalid => {
                    // Invalid impossible
                    unreachable!(
                        "[cdk-rsx-timers] internal error: invalid task state in executor method"
                    )
                }
            }
        } else {
            cdk_rsx_sys::msg_reply();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::Cell, rc::Rc};

    #[test]
    fn cancelled_invocation_is_not_restored_and_drops_outside_task_borrow() {
        struct Probe(Rc<Cell<u32>>);
        impl Drop for Probe {
            fn drop(&mut self) {
                TASKS.with_borrow_mut(|_| self.0.set(self.0.get() + 1));
            }
        }
        let drops = Rc::new(Cell::new(0));
        let id = TASKS.with_borrow_mut(|tasks| {
            tasks.insert(Task::RepeatedSerialBusy {
                interval: Duration::from_secs(1),
            })
        });
        TASKS.with_borrow_mut(|tasks| tasks.remove(id));
        let probe = Probe(drops.clone());
        restore_if_present(
            id,
            Task::Repeated {
                func: Box::new(move || {
                    let _ = &probe;
                    Box::pin(async {})
                }),
                interval: Duration::from_secs(1),
                concurrent_calls: 0,
            },
        );
        assert_eq!(drops.get(), 1);
        assert!(!TASKS.with_borrow(|tasks| tasks.contains_key(id)));

        let live = TASKS.with_borrow_mut(|tasks| tasks.insert(Task::Invalid));
        restore_if_present(
            live,
            Task::RepeatedSerialBusy {
                interval: Duration::from_secs(2),
            },
        );
        assert!(TASKS.with_borrow(|tasks| matches!(tasks[live], Task::RepeatedSerialBusy { interval } if interval == Duration::from_secs(2))));
        TASKS.with_borrow_mut(|tasks| tasks.remove(live));
    }
}
