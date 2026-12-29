use cdk_rsx::{Principal, api, call::Call, futures};
use cdk_rsx_timers::{
    TimerId, clear_timer, set_timer, set_timer_interval, set_timer_interval_serial,
};
use std::{
    cell::Cell,
    future::{pending, poll_fn},
    rc::Rc,
    task::{Poll, Waker},
    time::Duration,
};

thread_local! {
    static COUNTS: Cell<[u64; 5]> = const { Cell::new([0; 5]) };
    static TRAP: Cell<bool> = const { Cell::new(true) };
    static MIGRATORY_ARGUMENT_BYTES: Cell<u64> = const { Cell::new(0) };
    // The handles returned by the latest one-shot and concurrent interval.
    static HANDLES: Cell<[Option<TimerId>; 2]> = const { Cell::new([None; 2]) };
}

fn keep_handle(index: usize, id: TimerId) {
    let mut handles = HANDLES.get();
    handles[index] = Some(id);
    HANDLES.set(handles);
}

fn count(index: usize) {
    let mut counts = COUNTS.get();
    counts[index] += 1;
    COUNTS.set(counts);
}

#[cdk_rsx::query]
fn timer_counts() -> [u64; 5] {
    COUNTS.get()
}

#[cdk_rsx::update]
fn timer_once(delay_ms: u64) {
    keep_handle(
        0,
        set_timer(Duration::from_millis(delay_ms), async { count(0) }),
    );
}

#[cdk_rsx::update]
fn timer_periodic(interval_ms: u64) {
    let interval = Duration::from_millis(interval_ms);
    keep_handle(1, set_timer_interval(interval, || async { count(1) }));
    set_timer_interval_serial(interval, async || count(2));
}

/// Cancel the saved one-shot and concurrent interval with their original
/// handles. Returns how many handles were saved.
#[cdk_rsx::update]
fn timer_cancel_saved() -> u64 {
    let handles = HANDLES.replace([None; 2]);
    handles.into_iter().flatten().map(clear_timer).count() as u64
}

#[cdk_rsx::update]
fn timer_serial_with_trap_after_await(peer: Principal, interval_ms: u64) {
    set_timer_interval_serial(Duration::from_millis(interval_ms), async move || {
        count(3);
        Call::unbounded_wait(peer, "echo")
            .with_arg(1u64)
            .await
            .expect("timer must receive its peer reply");
        if TRAP.get() {
            cdk_rsx::trap("timer recovery fixture trapped after await");
        }
        count(4);
    });
}

#[cdk_rsx::update]
fn timer_allow_completion() {
    TRAP.set(false);
}

#[cdk_rsx::update]
fn timer_keep_liquid_cycles(keep: u128) {
    api::cycles_burn(api::canister_liquid_cycle_balance().saturating_sub(keep));
}

// Only the test fixture can discard the physical wake without editing the heap.
#[cdk_rsx::update]
fn timer_disarm() -> u64 {
    api::global_timer_set(0)
}

#[cdk_rsx::update]
fn timer_queue_migratory_work() {
    struct WakeOnDrop(Rc<Cell<Option<Waker>>>);
    impl Drop for WakeOnDrop {
        fn drop(&mut self) {
            let waker = self.0.take().expect("migratory task saved its waker");
            waker.wake();
        }
    }

    let waker = Rc::new(Cell::new(None));
    let guard = WakeOnDrop(waker.clone());
    futures::spawn_migratory(async move {
        let mut first = true;
        poll_fn(|cx| {
            if first {
                first = false;
                waker.set(Some(cx.waker().clone()));
                Poll::Pending
            } else {
                Poll::Ready(())
            }
        })
        .await;
        // The timer executor's self-call has arguments. A global timer system
        // task has none, and the IC traps if it tries to read them.
        MIGRATORY_ARGUMENT_BYTES.set(api::msg_arg_data().len() as u64);
    });
    futures::spawn_weak(async move {
        // The executor drops the pending weak task after polling this entry.
        let _guard = guard;
        pending::<()>().await;
    });
    // Drop liquid balance in this entry. A later update would poll the
    // woken task before the timer had a chance to run.
    timer_keep_liquid_cycles(0);
}

#[cdk_rsx::query]
fn timer_migratory_argument_bytes() -> u64 {
    MIGRATORY_ARGUMENT_BYTES.get()
}

// Keep part of a single dispatch batch queued across a round boundary so
// stop_canister can run before the self-calls have all entered Wasm.
#[cdk_rsx::update]
fn timer_batch(delay_ms: u64, total: u32) {
    for _ in 0..total {
        set_timer(Duration::from_millis(delay_ms), async {
            while api::performance_counter(0) < 300_000_000 {
                for i in 0..100_000 {
                    std::hint::black_box(i);
                }
            }
            count(0);
        });
    }
}
