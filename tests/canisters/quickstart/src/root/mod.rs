//! Root composition and one transient service graph.
#[cdk_rsx::root(state = App, init = install, restore = reopen)]
pub mod memory;
use crate::scores::{self, Scores};
use cdk_rsx_store::{Actor, Error, Result, Store};
use memory::current as Mem;

#[cdk_rsx::service(actor = actor)]
pub(crate) struct App {
    actor: Actor<Mem::Memory>,
    #[service]
    scores: Scores,
}
impl App {
    pub(crate) fn install(store: &Store) -> Result<Self> {
        let actor = store.install(&Mem::KEY, |scope| {
            let root = scope.create(&Mem::KEY, ())?;
            root.reference()
                .children(scope, &Mem::KEY)?
                .scores
                .attach(scope, scores::memory::new(scope)?)?;
            Ok(root)
        })?;
        Self::bind(actor)
    }
    pub(crate) fn open(store: &Store) -> Result<Self> {
        Self::bind(store.open(&Mem::KEY)?)
    }
    fn bind(actor: Actor<Mem::Memory>) -> Result<Self> {
        let scores = actor.read(|scope, root| {
            Ok(Scores::bind(
                root.children(scope, &Mem::KEY)?
                    .scores
                    .reference(scope)?
                    .ok_or(Error::NotInstalled)?,
            ))
        })?;
        Ok(Self::new(actor, scores))
    }
}
fn install((): ()) -> Result<()> {
    #[cfg(target_family = "wasm")]
    let store = Store::initialize()?;
    #[cfg(not(target_family = "wasm"))]
    let store = Store::default();
    save(App::install(&store)?);
    Ok(())
}
fn reopen() -> Result<()> {
    #[cfg(target_family = "wasm")]
    {
        // SAFETY: the canonical raw hook admitted the complete catalog first.
        let store = unsafe { Store::reopen() }?;
        save(App::open(&store)?);
        Ok(())
    }
    #[cfg(not(target_family = "wasm"))]
    {
        Err(Error::NotInstalled)
    }
}

#[cfg(test)]
mod lifecycle_tests {
    use super::{App, Mem};
    use cdk_rsx::transient::{Reclaimable, ReclaimableKey};
    use cdk_rsx_store::{Actor, Error};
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
        actor: Actor<Mem::Memory>,
    }
    thread_local! {
        static CACHE: Reclaimable<Option<Rc<u64>>> = const { Reclaimable::new() };
        static CHECKS: Cell<u32> = const { Cell::new(0) };
        static SHUTDOWNS: Cell<u32> = const { Cell::new(0) };
        static BUSY: Cell<bool> = const { Cell::new(false) };
    }
    #[cdk_rsx::root(state = DomainApp, error = DomainError, init = install, restore = reopen,
        check = domain_check, shutdown = domain_shutdown, transients = [CACHE])]
    pub mod memory {}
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
        let store = cdk_rsx_store::Store::default();
        let app = App::install(&store).unwrap();
        let typed = DomainApp::new(store.open(&Mem::KEY).unwrap());
        assert_eq!(
            typed.read(|_| Err::<(), _>(DomainError::Rejected)),
            Err(DomainError::Rejected)
        );
        assert_eq!(
            typed.with(|_| Err::<(), _>(DomainError::Rejected)),
            Err(DomainError::Rejected)
        );
        app.with(|_| {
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
}
