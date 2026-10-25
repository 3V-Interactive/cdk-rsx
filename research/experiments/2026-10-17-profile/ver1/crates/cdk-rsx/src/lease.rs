use core::sync::atomic::{AtomicBool, Ordering};

/// Exclusive access to both of the canister's backing address spaces. A second
/// live store would violate the adapters' safety contracts even if both callers
/// only intended to read, because logical lengths and allocation metadata are
/// cached. One lease covers the entire graph, including cross-domain handles.
pub(super) struct Lease<'a>(&'a AtomicBool);

impl<'a> Lease<'a> {
    pub(super) fn acquire(flag: &'a AtomicBool) -> Option<Self> {
        flag.compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
            .ok()
            .map(|_| Self(flag))
    }
}

impl Drop for Lease<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn live_store_access_is_exclusive_and_released_on_drop() {
        let flag = AtomicBool::new(false);
        let first = Lease::acquire(&flag).unwrap();
        assert!(Lease::acquire(&flag).is_none());
        drop(first);
        assert!(Lease::acquire(&flag).is_some());
    }
}
