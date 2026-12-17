use cdk_rsx_executor::lifecycle::{Reclaimable, ReclaimableKey as _};
use std::{cell::Cell, cmp::Ordering, collections::BinaryHeap, pin::Pin, time::Duration};

use slotmap::{SlotMap, new_key_type};

// To ensure that tasks are removable seamlessly, there are two separate concepts here:
// tasks, for the actual function being called, and timers, the scheduled execution of tasks.
// As this is an implementation detail, lib.rs exposes TaskId under the name TimerId.

thread_local! {
    pub(crate) static TIMER_COUNTER: Cell<u128> = const { Cell::new(0) };
    pub(crate) static TASKS: Reclaimable<SlotMap<TaskId, Task>> = const { Reclaimable::new() };
    pub(crate) static TIMERS: Reclaimable<BinaryHeap<Timer>> = const { Reclaimable::new() };
    static MOST_RECENT: Cell<Option<u64>> = const { Cell::new(None) };
    pub(crate) static ALL_CALLS: Cell<usize> = const { Cell::new(0) };
    /// The global timer last declined a dispatch for lack of cycles.
    pub(crate) static STARVED: Cell<bool> = const { Cell::new(false) };
}

pub(crate) enum Task {
    Once(Pin<Box<dyn Future<Output = ()>>>),
    Repeated {
        func: Box<dyn FnMut() -> Pin<Box<dyn Future<Output = ()>>>>,
        interval: Duration,
        concurrent_calls: usize,
    },
    RepeatedSerial {
        func: Box<dyn SerialClosure>,
        interval: Duration,
    },
    RepeatedSerialBusy {
        interval: Duration,
    },
    Invalid,
}

pub(crate) trait SerialClosure {
    fn call<'a>(&'a mut self) -> Pin<Box<dyn Future<Output = ()> + 'a>>;
}

impl<F: AsyncFnMut()> SerialClosure for F {
    fn call<'a>(&'a mut self) -> Pin<Box<dyn Future<Output = ()> + 'a>> {
        Box::pin(self())
    }
}

new_key_type! {
    #[expect(missing_docs)] // documented in lib.rs
    pub struct TaskId;
}

#[derive(Debug)]
pub(crate) struct Timer {
    pub(crate) task: TaskId,
    pub(crate) time: u64,
    counter: u128,
}

impl Timer {
    pub(crate) fn new(task: TaskId, time: u64) -> Self {
        let counter = TIMER_COUNTER.with(|counter| {
            let current = counter.get();
            counter.set(current + 2);
            current
        });
        Self {
            task,
            time,
            counter,
        }
    }

    pub(crate) fn is_retry(&self) -> bool {
        self.counter & 1 != 0
    }

    pub(crate) fn into_retry(mut self) -> Self {
        // The low bit marks a retry without changing its insertion order
        // relative to other timers. Only one copy of an occurrence is queued.
        self.counter |= 1;
        self
    }
}

// Timers are sorted first by time, then by insertion order to ensure deterministic ordering.
// The ordering is reversed (earlier timer > later) for use in BinaryHeap which is a max-heap.

impl Ord for Timer {
    fn cmp(&self, other: &Self) -> Ordering {
        self.time
            .cmp(&other.time)
            .then_with(|| self.counter.cmp(&other.counter))
            .reverse()
    }
}

impl PartialOrd for Timer {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Timer {
    fn eq(&self, other: &Self) -> bool {
        self.time == other.time && self.counter == other.counter
    }
}

impl Eq for Timer {}

/// Reconcile the physical timer with the earliest registration still present.
pub(crate) fn update_ic0_timer() {
    reconcile_ic0_timer(false);
}

/// Reassert the deadline even if the physical wake was consumed without a
/// committed update to the cache.
pub(crate) fn rearm_ic0_timer() {
    reconcile_ic0_timer(true);
}

pub(crate) fn disarm_ic0_timer() {
    set_ic0_timer(0);
    MOST_RECENT.set(None);
}

/// Wake at `time` while the due timers stay queued. The next registration,
/// retry or changed head reasserts the earliest live deadline.
pub(crate) fn defer_ic0_timer(time: u64) {
    set_ic0_timer(time);
    MOST_RECENT.set(Some(time));
}

fn reconcile_ic0_timer(force: bool) {
    if cdk_rsx_executor::dispatch::is_paused() {
        return;
    }
    TIMERS.with(|slot| {
        // do_timer can release method contexts whose destructors cancel another
        // registration. Its heap borrow ends before the mandatory clean update.
        let Ok(Some(mut timers)) = slot.try_borrow_mut_if_initialized() else {
            return;
        };
        TASKS.with_borrow(|tasks| {
            while timers
                .peek()
                .is_some_and(|timer| !tasks.contains_key(timer.task))
            {
                timers.pop();
            }
        });
        let soonest_timer = timers.peek().map(|timer| timer.time);
        if force || soonest_timer != MOST_RECENT.get() {
            set_ic0_timer(soonest_timer.unwrap_or(0));
            MOST_RECENT.set(soonest_timer);
        }
    });
}

fn set_ic0_timer(time: u64) {
    #[cfg(not(test))]
    cdk_rsx_sys::global_timer_set(time);
    #[cfg(test)]
    TEST_IC0_TIMER.with(|timer| {
        let (_, calls) = timer.get();
        timer.set((time, calls + 1));
    });
}

#[cfg(test)]
thread_local! { static TEST_IC0_TIMER: Cell<(u64, u64)> = const { Cell::new((0, 0)) }; }

impl Task {
    pub(crate) fn increment_concurrent(&mut self) {
        if let Task::Repeated {
            concurrent_calls, ..
        } = self
        {
            *concurrent_calls += 1;
        }
    }
    pub(crate) fn decrement_concurrent(&mut self) {
        if let Task::Repeated {
            concurrent_calls, ..
        } = self
            && *concurrent_calls > 0
        {
            *concurrent_calls -= 1;
        }
    }
}

pub(crate) fn increment_all_calls() {
    ALL_CALLS.set(ALL_CALLS.get() + 1);
}

pub(crate) fn decrement_all_calls() {
    let current = ALL_CALLS.get();
    if current > 0 {
        ALL_CALLS.set(current - 1);
    }
}

/// Drop pending registrations only after every physical timer call has returned.
pub(crate) fn shutdown() -> Result<(), &'static str> {
    if ALL_CALLS.get() != 0 {
        return Err("timer shutdown requires drained physical calls");
    }
    let tasks = TASKS.take();
    let timers = TIMERS.take();
    MOST_RECENT.set(None);
    STARVED.set(false);
    TIMER_COUNTER.set(0);
    #[cfg(target_family = "wasm")]
    cdk_rsx_sys::global_timer_set(0);
    drop(tasks);
    drop(timers);
    if !TASKS.inspect(|value| value.is_none()) || !TIMERS.inspect(|value| value.is_none()) {
        return Err("a destructor recreated timer registrations during shutdown");
    }
    Ok(())
}

#[cfg(test)]
mod cancellation_tests {
    use super::*;
    use std::rc::Rc;

    fn reset() {
        shutdown().unwrap();
        TEST_IC0_TIMER.set((0, 0));
    }
    fn schedule(time: u64, task: Task) -> TaskId {
        let task = TASKS.with_borrow_mut(|tasks| tasks.insert(task));
        TIMERS.with_borrow_mut(|timers| {
            timers.push(Timer::new(task, time));
        });
        update_ic0_timer();
        task
    }
    fn once(time: u64) -> TaskId {
        schedule(time, Task::Once(Box::pin(async {})))
    }

    #[test]
    fn dispatch_pause_preserves_timer_order_and_rearms_on_resume() {
        reset();
        let first = once(10);
        assert!(cdk_rsx_executor::dispatch::set_paused(true));
        crate::dispatch_changed();
        assert_eq!(TEST_IC0_TIMER.get(), (0, 2));
        crate::clear_timer(first);
        let next = once(20);
        let later = once(30);
        rearm_ic0_timer();
        assert_eq!(TEST_IC0_TIMER.get(), (0, 2));

        assert!(cdk_rsx_executor::dispatch::set_paused(false));
        crate::dispatch_changed();
        assert_eq!(TEST_IC0_TIMER.get(), (20, 3));
        assert_eq!(
            TIMERS.with_borrow(|timers| timers.peek().unwrap().task),
            next
        );
        crate::clear_timer(next);
        assert_eq!(TEST_IC0_TIMER.get(), (30, 4));
        assert!(TASKS.with_borrow(|tasks| tasks.contains_key(later)));
        reset();
    }

    #[test]
    fn cancellation_moves_to_next_live_head_and_disables_the_last() {
        reset();
        let first = once(10);
        let middle = once(20);
        let last = once(30);
        assert_eq!(TEST_IC0_TIMER.get(), (10, 1));
        crate::clear_timer(middle);
        assert_eq!(TEST_IC0_TIMER.get(), (10, 1));
        crate::clear_timer(first);
        assert_eq!(TEST_IC0_TIMER.get(), (30, 2));
        crate::clear_timer(first);
        assert_eq!(TEST_IC0_TIMER.get(), (30, 2));
        crate::clear_timer(last);
        assert_eq!(TEST_IC0_TIMER.get(), (0, 3));
        assert!(TIMERS.with_borrow(BinaryHeap::is_empty));
        reset();
    }

    #[test]
    fn rearming_past_a_cancelled_prefix_preserves_the_next_live_generation() {
        for count in [0, 1, 249, 250, 251, 4096] {
            for deferred in [false, true] {
                reset();
                let head = once(9);
                let cancelled: Vec<_> = (0..count).map(|_| once(10)).collect();
                for id in &cancelled {
                    crate::clear_timer(*id);
                }
                // Reuse a task slot while its old heap entry is still pending.
                let next = once(11);
                let later = once(11);
                assert_eq!(TEST_IC0_TIMER.get(), (9, 1));
                assert_eq!(TIMERS.with_borrow(BinaryHeap::len), count + 3);
                if deferred {
                    // Clearing inside a heap borrow defers the entire cleanup
                    // to rearm. Neither path is bounded by the call quota.
                    TIMERS.with_borrow_mut(|_| crate::clear_timer(head));
                    assert_eq!(TIMERS.with_borrow(BinaryHeap::len), count + 3);
                    rearm_ic0_timer();
                } else {
                    crate::clear_timer(head);
                }
                assert_eq!(TEST_IC0_TIMER.get(), (11, 2));
                assert_eq!(TIMERS.with_borrow(BinaryHeap::len), 2);
                assert_eq!(TIMERS.with_borrow(|q| q.peek().unwrap().task), next);
                for id in cancelled {
                    crate::clear_timer(id);
                }
                assert_eq!(TASKS.with_borrow(SlotMap::len), 2);
                crate::clear_timer(next);
                assert_eq!(TIMERS.with_borrow(|q| q.peek().unwrap().task), later);
                crate::clear_timer(later);
                assert!(TIMERS.with_borrow(BinaryHeap::is_empty));
                assert_eq!(TEST_IC0_TIMER.get(), (0, 3));
            }
        }
        reset();
    }

    #[test]
    fn equal_deadline_survives_cancellation_and_forced_rearm() {
        reset();
        let first = once(10);
        let second = once(10);
        crate::clear_timer(first);
        assert_eq!(TEST_IC0_TIMER.get(), (10, 1));
        assert_eq!(
            TIMERS.with_borrow(|timers| timers.peek().unwrap().task),
            second
        );
        rearm_ic0_timer();
        assert_eq!(TEST_IC0_TIMER.get(), (10, 2));
        crate::clear_timer(second);
        reset();
    }

    #[test]
    fn busy_heap_defers_cancellation_sync_until_clean_update() {
        reset();
        let first = once(10);
        let last = once(20);
        TIMERS.with_borrow_mut(|_| crate::clear_timer(first));
        assert_eq!(TEST_IC0_TIMER.get(), (10, 1));
        assert_eq!(MOST_RECENT.get(), Some(10));
        rearm_ic0_timer();
        assert_eq!(TEST_IC0_TIMER.get(), (20, 2));
        crate::clear_timer(last);
        reset();
    }

    #[test]
    fn capture_drop_can_cancel_another_registration_outside_borrows() {
        struct Cancel(TaskId, Rc<Cell<u32>>);
        impl Drop for Cancel {
            fn drop(&mut self) {
                assert!(TIMERS.with(|slot| slot.try_borrow_mut_if_initialized().is_ok()));
                crate::clear_timer(self.0);
                self.1.set(self.1.get() + 1);
            }
        }
        reset();
        let drops = Rc::new(Cell::new(0));
        let last = once(20);
        let capture = Cancel(last, drops.clone());
        let first = schedule(
            10,
            Task::Once(Box::pin(async move {
                drop(capture);
            })),
        );
        crate::clear_timer(first);
        assert_eq!(drops.get(), 1);
        assert_eq!(TEST_IC0_TIMER.get().0, 0);
        assert!(TIMERS.with_borrow(BinaryHeap::is_empty));
        reset();
    }

    #[test]
    fn deferred_wake_keeps_the_queue_and_yields_to_registration_and_cancellation() {
        reset();
        let overdue = once(10);
        let later = once(20);
        defer_ic0_timer(70);
        assert_eq!(TEST_IC0_TIMER.get(), (70, 2));
        assert_eq!(TIMERS.with_borrow(|timers| timers.peek().unwrap().time), 10);
        // An unchanged head still differs from the deferred wake.
        update_ic0_timer();
        assert_eq!(TEST_IC0_TIMER.get(), (10, 3));
        defer_ic0_timer(70);
        crate::clear_timer(overdue);
        assert_eq!(TEST_IC0_TIMER.get(), (20, 5));
        crate::clear_timer(later);
        reset();
    }

    #[test]
    fn reconciliation_does_not_recreate_released_backing() {
        reset();
        update_ic0_timer();
        rearm_ic0_timer();
        assert!(TIMERS.inspect(|value| value.is_none()));
        assert!(TASKS.inspect(|value| value.is_none()));
        assert_eq!(TEST_IC0_TIMER.get(), (0, 0));
    }
}

#[cfg(test)]
mod shutdown_tests {
    use super::*;
    use std::{cell::Cell, rc::Rc};
    struct Probe(Rc<Cell<u32>>);
    impl Drop for Probe {
        fn drop(&mut self) {
            self.0.set(self.0.get() + 1);
        }
    }
    #[test]
    fn shutdown_drops_timer_captures_and_backing_outside_borrows() {
        let drops = Rc::new(Cell::new(0));
        let capture = Probe(drops.clone());
        let id = TASKS.with_borrow_mut(|tasks| {
            tasks.insert(Task::Once(Box::pin(async move {
                drop(capture);
            })))
        });
        TIMERS.with_borrow_mut(|timers| timers.push(Timer::new(id, 100)));
        ALL_CALLS.set(1);
        assert!(shutdown().is_err());
        assert_eq!(drops.get(), 0);
        assert!(TASKS.with_borrow(|tasks| tasks.contains_key(id)));
        ALL_CALLS.set(0);
        shutdown().unwrap();
        assert_eq!(drops.get(), 1);
        assert_eq!(Rc::strong_count(&drops), 1);
        assert!(TASKS.inspect(|value| value.is_none()));
        assert!(TIMERS.inspect(|value| value.is_none()));
        shutdown().unwrap();
        assert_eq!(drops.get(), 1);
    }

    #[test]
    fn timer_partial_eq_matches_ord() {
        let a_id = TASKS.with_borrow_mut(|tasks| tasks.insert(Task::Once(Box::pin(async {}))));
        let b_id = TASKS.with_borrow_mut(|tasks| tasks.insert(Task::Once(Box::pin(async {}))));
        let first = Timer::new(a_id, 500);
        let second = Timer::new(b_id, 500);
        assert_ne!(first.cmp(&second), Ordering::Equal);
        assert_ne!(first, second);
        assert_eq!(first, Timer { time: first.time, counter: first.counter, task: b_id });
        shutdown().unwrap();
    }
}
