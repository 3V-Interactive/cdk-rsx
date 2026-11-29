//! Controller pause switch for outgoing calls during upgrade preparation.

use std::cell::Cell;

pub use cdk_rsx_executor::dispatch::is_paused;

thread_local! {
    static RESUME_HOOK: Cell<Option<fn()>> = const { Cell::new(None) };
}

/// Snapshot returned by the controller-only `set_dispatch_paused` update.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    cdk_rsx_macros::WireTypeStandalone,
)]
pub struct DispatchStatus {
    pub paused: bool,
    /// Physical SDK call callbacks, including callbacks whose waiter was dropped.
    pub pending_call_callbacks: u64,
    /// Physical SDK timer callbacks.
    pub pending_timer_callbacks: u32,
}

#[doc(hidden)]
pub const __LIMITS: crate::wire::Limits = crate::wire::Limits {
    bytes: 64,
    allocation: 8 * 1024,
    nodes: 32,
    depth: 8,
};

/// Register Reactor's IC controller resume notification.
#[doc(hidden)]
pub fn set_resume_hook(hook: Option<fn()>) {
    RESUME_HOOK.set(hook);
}

#[doc(hidden)]
pub fn __start() {
    cdk_rsx_executor::dispatch::set_paused(false);
    set_resume_hook(None);
}

/// Called by the generated update after its controller check.
#[doc(hidden)]
pub fn __set_paused(paused: bool) -> DispatchStatus {
    if cdk_rsx_executor::dispatch::set_paused(paused) {
        if !paused && let Some(resume) = RESUME_HOOK.get() {
            resume();
        }
        #[cfg(target_family = "wasm")]
        cdk_rsx_timers::dispatch_changed();
    }
    DispatchStatus {
        paused,
        pending_call_callbacks: crate::call::pending_callbacks(),
        pending_timer_callbacks: cdk_rsx_timers::pending_callbacks(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wire::evolve::{self, Fixed};

    #[derive(crate::wire::upstream::Wire)]
    #[wire(crate = "crate::wire::upstream")]
    struct Reply(Fixed<DispatchStatus>);

    #[test]
    fn full_width_dispatch_status_fits_the_scoped_wire_reply() {
        let status = DispatchStatus {
            paused: true,
            pending_call_callbacks: u64::MAX,
            pending_timer_callbacks: u32::MAX,
        };
        let frame = evolve::with_encoded_payload(Reply(Fixed(status)), __LIMITS, <[u8]>::to_vec)
            .expect("the generated status shape must fit its published allowance");
        let decoded = evolve::decode_payload::<Reply>(&frame, __LIMITS).unwrap();
        assert_eq!(decoded.0.0, status);
    }
}
