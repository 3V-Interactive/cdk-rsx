#![cfg(not(target_family = "wasm"))]

use cdk_rsx::transient::{Reclaimable, ReclaimableKey};
use cdk_rsx_store::{Actor, Error, Store};
use std::{cell::Cell, rc::Rc};

#[derive(Debug, PartialEq)]
pub(crate) enum DomainError {
    Rejected,
    Memory(Error),
}
impl From<Error> for DomainError {
    fn from(error: Error) -> Self {
        Self::Memory(error)
    }
}

#[cdk_rsx::service(actor = actor, error = DomainError)]
pub(crate) struct DomainApp {
    actor: Actor<memory::Memory>,
}

thread_local! {
    static CACHE: Reclaimable<Option<Rc<u64>>> = const { Reclaimable::new() };
    static CHECKS: Cell<u32> = const { Cell::new(0) };
    static SHUTDOWNS: Cell<u32> = const { Cell::new(0) };
    static BUSY: Cell<bool> = const { Cell::new(false) };
}

#[cdk_rsx::root(
    state = DomainApp,
    error = DomainError,
    init = install,
    restore = reopen,
    check = domain_check,
    shutdown = domain_shutdown,
    transients = [CACHE]
)]
pub mod memory {
    #[cdk_rsx_store::memory(owner = crate, data = ())]
    pub struct Memory;
}

fn install((): ()) -> Result<(), DomainError> {
    Ok(())
}
fn reopen() -> Result<(), DomainError> {
    Ok(())
}
fn domain_check() -> Result<(), DomainError> {
    CHECKS.set(CHECKS.get() + 1);
    if BUSY.get() {
        Err(DomainError::Rejected)
    } else {
        Ok(())
    }
}
fn domain_shutdown() -> Result<(), DomainError> {
    SHUTDOWNS.set(SHUTDOWNS.get() + 1);
    Ok(())
}

#[test]
fn explicit_hooks_and_complete_generated_inventory_are_enforced() {
    let store = Store::default();
    let actor = store
        .install(&memory::KEY, |scope| scope.create(&memory::KEY, ()))
        .unwrap();
    let typed = DomainApp::new(store.open(&memory::KEY).unwrap());
    assert_eq!(
        typed.read(|_| Err::<(), _>(DomainError::Rejected)),
        Err(DomainError::Rejected)
    );
    assert_eq!(
        typed.with(|_| Err::<(), _>(DomainError::Rejected)),
        Err(DomainError::Rejected)
    );
    actor
        .with(|_, _| {
            assert_eq!(
                typed.read(|_| Ok(())),
                Err(DomainError::Memory(Error::ActiveScope))
            );
            assert_eq!(
                typed.with(|_| Ok(())),
                Err(DomainError::Memory(Error::ActiveScope))
            );
            Ok(())
        })
        .unwrap();
    save(typed);
    assert_eq!(read(|_| Ok(7)), 7);
    assert_eq!(with(|_| Ok(8)), 8);
    let value = Rc::new(7);
    CACHE.with_borrow_mut(|slot| *slot = Some(value.clone()));
    BUSY.set(true);
    assert_eq!(__cdk_rsx_check_root(), Err(DomainError::Rejected));
    assert_eq!(CHECKS.get(), 1);
    BUSY.set(false);
    __cdk_rsx_check_root().unwrap();
    __cdk_rsx_shutdown_root().unwrap();
    assert_eq!(SHUTDOWNS.get(), 1);
    assert_eq!(Rc::strong_count(&value), 1);
    cdk_rsx::transient::assert_registered_drained();
    CACHE.with_borrow_mut(|slot| *slot = Some(value.clone()));
    assert!(std::panic::catch_unwind(cdk_rsx::transient::assert_registered_drained).is_err());
    __cdk_rsx_clear_transient_0();
    cdk_rsx::transient::assert_registered_drained();
}

#[cdk_rsx::service]
struct LeafService {
    value: u64,
}

impl LeafServiceView<'_, cdk_rsx_store::ReadScope<'_>> {
    fn value(&self) -> u64 {
        self.service.value
    }
}

#[cdk_rsx::service(actor = actor, error = DomainError)]
struct CfgApp {
    actor: Actor<memory::Memory>,
    #[cfg(all())]
    #[service]
    active_leaf: Rc<LeafService>,
    #[cfg(any())]
    #[service]
    disabled_leaf: Rc<NonExistentService>,
    #[cfg(any())]
    disabled_flag: NonExistentType,
}

#[test]
fn service_respects_cfg_on_projected_and_plain_fields() {
    let store = Store::default();
    let actor = store
        .install(&memory::KEY, |scope| scope.create(&memory::KEY, ()))
        .unwrap();
    let app = CfgApp::new(actor, Rc::new(LeafService::new(42)));
    assert_eq!(app.read(|view| Ok(view.active_leaf().value())), Ok(42));
}
