//! A downstream call site for the paused-dispatch clause of call-adapter/v1.
//! Only the paused, drained case can consume that clause. No IC API is emulated.
use cdk_rsx::{
    Principal,
    call::{Call, CallErrorExt, CallFailed, Error},
    dispatch,
};
use std::task::{Context, Poll, Waker};

fn try_paused_request() -> Option<Error> {
    if !dispatch::is_paused() {
        return None;
    }
    // Reading the current status with the same setting cannot change the switch.
    let before = dispatch::__set_paused(true);
    if before.pending_call_callbacks != 0 {
        return None;
    }
    let request = Call::bounded_wait(Principal::anonymous(), "paused_target");
    let mut future = std::pin::pin!(request.into_future());
    let mut context = Context::from_waker(Waker::noop());
    // No yield or intervening state change between checking and polling.
    let Poll::Ready(Err(failure @ CallFailed::DispatchPaused(_))) =
        future.as_mut().poll(&mut context)
    else {
        panic!("admitted call did not return DispatchPaused immediately");
    };
    assert_eq!(dispatch::__set_paused(true).pending_call_callbacks, 0);
    Some(failure.into())
}

#[test]
fn guarded_paused_dispatch() {
    // Enumerate the switch in a fresh native context with no outstanding calls.
    for paused in [false, true] {
        let status = dispatch::__set_paused(paused);
        assert_eq!(status.pending_call_callbacks, 0);
        assert_eq!(dispatch::is_paused(), paused);
        match (paused, try_paused_request()) {
            (false, None) => {}
            (true, Some(error @ Error::DispatchPaused(_))) => {
                assert!(error.is_clean_reject());
                assert!(!error.is_immediately_retryable());
            }
            _ => panic!("caller consumed a guarantee outside its domain"),
        }
    }
    dispatch::__set_paused(false);
}
