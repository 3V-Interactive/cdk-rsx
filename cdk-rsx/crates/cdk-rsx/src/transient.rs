//! Old-code teardown for explicitly registered transient roots.
#[doc(hidden)]
pub use cdk_rsx_executor::lifecycle::{HotRoot, RootKey};
pub use cdk_rsx_executor::lifecycle::{Reclaimable, ReclaimableKey};
#[cfg(target_family = "wasm")]
use cdk_rsx_platform::profile::{
    BOOTSTRAP_BASE, ROOT_CLEAN_MARKER_MAGIC, ROOT_CLEAN_MARKER_OFFSET,
};

/// Root wiring and old-code teardown policy used by the admission catalog.
#[doc(hidden)]
pub const __ROOT_POLICY: [u8; 32] = {
    let root = cdk_rsx_macros::__root_policy_source!().as_bytes();
    let transient = include_bytes!("transient.rs");
    cdk_rsx_const_sha256::Sha256::new()
        .update(b"cdk-rsx-root-lifecycle-policy-v1\0")
        .update(&(root.len() as u64).to_le_bytes())
        .update(root)
        .update(&(transient.len() as u64).to_le_bytes())
        .update(transient)
        .finalize()
};

thread_local! {
    // A nonowning old-code inventory, never persisted in a retained contract.
    static INVENTORY: std::cell::Cell<Option<&'static [TransientRoot]>> = const { std::cell::Cell::new(None) };
}

/// An explicit supported owning static. Both callbacks run with the old code;
/// `is_clear` must be a pure allocation-free inspection of that static.
pub struct TransientRoot {
    pub name: &'static str,
    pub clear: fn(),
    pub is_clear: fn() -> bool,
}
/// Clear every declared root before checking any root, so reinitialization by
/// another destructor cannot silently survive. This does not find undeclared
/// statics or collect arbitrary strong data cycles/forgotten clones.
pub fn run_registered(roots: &'static [TransientRoot]) {
    INVENTORY.with(|inventory| {
        assert!(
            inventory.get().is_none(),
            "one transient inventory per runtime lifetime"
        );
        inventory.set(Some(roots));
    });
    for root in roots {
        (root.clear)();
    }
    assert_registered_drained();
}
/// Recheck after SDK-owned futures/destructors have also been dropped.
pub fn assert_registered_drained() {
    let roots = INVENTORY
        .with(|inventory| inventory.get())
        .expect("upgrade requires an explicit transient root inventory");
    for root in roots {
        assert!(
            (root.is_clear)(),
            "transient root recreated during teardown: {}",
            root.name
        );
    }
}

/// Clear the prior handoff before ordinary initialization/rebinding allocates.
pub fn mark_running() {
    INVENTORY.with(|inventory| inventory.set(None));
    #[cfg(target_family = "wasm")]
    // SAFETY: this aligned protected bootstrap word belongs to this lifecycle.
    unsafe {
        ((BOOTSTRAP_BASE + ROOT_CLEAN_MARKER_OFFSET) as *mut u64).write(0);
    }
}
/// Final old-code operation. Known roots, registries and teardown temporaries
/// must already have dropped; do not create a new owner after returning. Orphaned
/// Runtime payload is discarded only by the admitted new executable startup.
pub fn finish_shutdown() {
    #[cfg(target_family = "wasm")]
    crate::assert_upgrade_ready();
    assert_registered_drained();
    cdk_rsx_executor::lifecycle::assert_providers_drained();
    #[cfg(target_family = "wasm")]
    // SAFETY: same protected word; publishing follows final old-code quiescence,
    // declared-root and provider checks. No old Runtime page is freed here.
    unsafe {
        ((BOOTSTRAP_BASE + ROOT_CLEAN_MARKER_OFFSET) as *mut u64).write(ROOT_CLEAN_MARKER_MAGIC);
    }
}

/// Release SDK registrations and backing after application/service teardown.
/// Runs outside executor context, then releases registered library caches.
#[doc(hidden)]
pub fn shutdown_sdk() {
    cdk_rsx_timers::shutdown().unwrap_or_else(|error| crate::trap(error));
    cdk_rsx_executor::shutdown().unwrap_or_else(|error| crate::trap(error));
    cdk_rsx_executor::lifecycle::clear_providers();
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;
    thread_local! {
        static CACHE: Reclaimable<Option<Rc<u32>>> = const { Reclaimable::new() };
        static UNREGISTERED: std::cell::RefCell<Option<Rc<u32>>> = const { std::cell::RefCell::new(None) };
    }
    fn clear_cache() {
        drop(CACHE.take());
    }
    fn cache_clear() -> bool {
        CACHE.inspect(|value| value.is_none())
    }
    #[test]
    fn registered_tls_drops_an_alias_that_allocates_no_new_rc_block() {
        let payload = Rc::new(91);
        for _ in 0..4 {
            mark_running();
            CACHE.with_borrow_mut(|cache| *cache = Some(payload.clone()));
            assert_eq!(Rc::strong_count(&payload), 2);
            run_registered(&[TransientRoot {
                name: "cache",
                clear: clear_cache,
                is_clear: cache_clear,
            }]);
            assert_eq!(Rc::strong_count(&payload), 1);
            assert!(cache_clear());
        }
    }
    #[test]
    fn undeclared_alias_is_outside_the_registered_static_guarantee() {
        mark_running();
        let payload = Rc::new(92);
        UNREGISTERED.with_borrow_mut(|cache| *cache = Some(payload.clone()));
        run_registered(&[]);
        assert_eq!(Rc::strong_count(&payload), 2);
        UNREGISTERED.with_borrow_mut(|cache| *cache = None);
        assert_eq!(Rc::strong_count(&payload), 1);
    }
    #[test]
    fn final_inventory_check_rejects_an_alias_recreated_by_a_later_destructor() {
        mark_running();
        let payload = Rc::new(93);
        run_registered(&[TransientRoot {
            name: "cache",
            clear: clear_cache,
            is_clear: cache_clear,
        }]);
        // Model a timer future's Drop after the application's initial clearing.
        CACHE.with_borrow_mut(|cache| *cache = Some(payload.clone()));
        assert!(std::panic::catch_unwind(assert_registered_drained).is_err());
        clear_cache();
        assert_registered_drained();
        assert_eq!(Rc::strong_count(&payload), 1);
    }
}
