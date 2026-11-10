//! Bounded physical-timer and cancellation probes; never compiled into Fourcans.
use cdk_rsx::{Principal, query, update};
use cdk_rsx_timers::{TimerId, clear_timer};
#[cfg(target_family = "wasm")]
use cdk_rsx_timers::{set_timer, set_timer_interval, set_timer_interval_serial};
use serde::{Deserialize, Serialize};
use std::cell::Cell;
#[cfg(target_family = "wasm")]
use std::time::Duration;

#[derive(Clone, Copy, Default, Serialize, Deserialize, cdk_rsx::WireType)]
pub struct Counts {
    started: u64,
    finished: u64,
    drops: u64,
    registered: bool,
}
thread_local! {
    // These contain only numbers/non-owning generation keys; SDK registrations
    // and physical callbacks own every future/capture and enforce full drain.
    static COUNTS: Cell<Counts> = const { Cell::new(Counts { started: 0, finished: 0, drops: 0, registered: false }) };
    static REGISTRATION: Cell<Option<TimerId>> = const { Cell::new(None) };
}
fn change(f: impl FnOnce(&mut Counts)) {
    COUNTS.with(|counts| {
        let mut value = counts.get();
        f(&mut value);
        counts.set(value);
    });
}
fn reset() {
    assert!(REGISTRATION.get().is_none());
    let counts = COUNTS.get();
    assert_eq!(counts.started, counts.finished);
    COUNTS.set(Counts::default());
}
// The IC has no getter. Read and restore its exact previous deadline in this
// one synchronous update, so the probe leaves physical scheduling unchanged.
fn physical_timer() -> u64 {
    let previous = cdk_rsx_sys::global_timer_set(0);
    if previous != 0 {
        cdk_rsx_sys::global_timer_set(previous);
    }
    previous
}
struct CountDrop;
impl Drop for CountDrop {
    fn drop(&mut self) {
        change(|counts| counts.drops += 1);
    }
}
struct CancelOther(TimerId);
impl Drop for CancelOther {
    fn drop(&mut self) {
        clear_timer(self.0);
        change(|counts| counts.drops += 1);
    }
}

#[update]
fn timer_cancel_probe() -> Vec<u64> {
    reset();
    assert_eq!(
        physical_timer(),
        0,
        "idle startup must leave no physical timer"
    );
    let now = cdk_rsx::api::time();
    let first = set_timer(Duration::from_secs(60), async {});
    let last = set_timer(Duration::from_secs(120), async {});
    let initial = physical_timer();
    assert_eq!(initial, now + 60_000_000_000);
    clear_timer(first);
    let later = physical_timer();
    assert_eq!(later, now + 120_000_000_000);
    clear_timer(last);
    let disabled = physical_timer();
    assert_eq!(disabled, 0);

    let target_capture = CountDrop;
    let target = set_timer(Duration::from_secs(120), async move {
        drop(target_capture);
    });
    let cancel_capture = CancelOther(target);
    let reentrant = set_timer(Duration::from_secs(60), async move {
        drop(cancel_capture);
    });
    clear_timer(reentrant);
    assert_eq!(COUNTS.get().drops, 2);
    assert_eq!(physical_timer(), 0);

    let first = set_timer(Duration::from_secs(60), async {});
    let same_time = set_timer(Duration::from_secs(60), async {});
    clear_timer(first);
    let equal = physical_timer();
    assert_eq!(equal, now + 60_000_000_000);
    clear_timer(same_time);
    assert_eq!(physical_timer(), 0);
    vec![initial, later, disabled, equal, COUNTS.get().drops]
}

async fn invoke(peer: Principal, tag: u64) {
    let _capture = CountDrop;
    change(|counts| counts.started += 1);
    let response = cdk_rsx::call::Call::unbounded_wait(peer, "native_echo")
        .with_raw_args(&tag.to_le_bytes())
        .await
        .expect("timer probe native call");
    assert_eq!(response.into_bytes(), tag.to_le_bytes());
    change(|counts| counts.finished += 1);
}
#[update]
fn timer_run(peer: Principal, kind: u8, tag: u64) {
    reset();
    let interval = Duration::from_secs(1);
    let id = match kind {
        0 => set_timer(interval, invoke(peer, tag)),
        1 => set_timer_interval(interval, move || invoke(peer, tag)),
        2 => set_timer_interval_serial(interval, async move || invoke(peer, tag).await),
        _ => panic!("unknown timer mode"),
    };
    REGISTRATION.set(Some(id));
    change(|counts| counts.registered = true);
}
#[update]
fn timer_cancel() -> Counts {
    clear_timer(REGISTRATION.take().expect("timer probe registration"));
    change(|counts| counts.registered = false);
    assert_eq!(physical_timer(), 0);
    COUNTS.get()
}
#[query]
fn timer_counts() -> Counts {
    COUNTS.get()
}
#[update]
fn timer_deadline() -> u64 {
    physical_timer()
}

#[update]
fn timer_trap_probe() {
    reset();
    let capture = CountDrop;
    let target = set_timer(Duration::from_secs(60), async move {
        drop(capture);
    });
    let cancel = CancelOther(target);
    set_timer(Duration::ZERO, async move {
        let _capture = cancel;
        cdk_rsx::trap("intentional one-shot timer trap before reply");
    });
}
