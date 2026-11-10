//! Explicit transient owner inventory; no service or future is retained.
use crate::{probe::Probe, root};
use cdk_rsx::transient::{Reclaimable, ReclaimableKey, TransientRoot};
use cdk_rsx_reactor::Result;
use cdk_rsx_store::{Actor, Scope, Store};
use std::rc::Rc;
pub struct App {
    pub actor: Actor<root::memory::current::Memory>,
    pub store: Store,
    pub probe: Rc<Probe>,
    pub reactor_runtime: Rc<cdk_rsx_reactor::Runtime>,
    pub reactor: Rc<cdk_rsx_reactor::Reactor>,
    pub takt_runtime: Rc<cdk_rsx_takt::Runtime>,
    pub engine: Rc<cdk_rsx_takt::Engine<u64, u32>>,
}
impl App {
    pub fn with<R>(&self, f: impl for<'s> FnOnce(&Scope<'s>) -> Result<R>) -> Result<R> {
        self.store.with(|scope| Ok(f(scope)))?
    }
    pub fn check_drained(&self) -> Result<()> {
        self.store.read(|scope| {
            Ok((|| -> Result<()> {
                self.reactor_runtime.view(scope).assert_drained()?;
                let counts = self.takt_runtime.view(scope).stats()?;
                if counts.pending != 0 || counts.logical_calls != 0 || counts.physical_calls != 0 {
                    return Err(cdk_rsx_reactor::Error::InvalidInput(
                        "callback probe requires full business and transport drain",
                    ));
                }
                Ok(())
            })())
        })??;
        Ok(())
    }
}
thread_local! { static APP: Reclaimable<Option<Rc<App>>> = const { Reclaimable::new() }; }
pub fn with<R>(f: impl FnOnce(&Rc<App>) -> Result<R>) -> Result<R> {
    APP.with_borrow(|slot| f(slot.as_ref().expect("callback fixture runtime")))
}
pub fn install(app: Rc<App>) -> Result<()> {
    #[cfg(target_family = "wasm")]
    {
        cdk_rsx_takt::driver::attach(
            app.store.clone(),
            app.engine.clone(),
            crate::flow::Factory {
                store: app.store.clone(),
                probe: app.probe.clone(),
            },
            app.reactor.clone(),
            |_| 99,
        )?;
        cdk_rsx_reactor::ic::start(
            app.store.clone(),
            Rc::new(crate::probe::Adapter {
                reactor: app.reactor.clone(),
                probe: app.probe.clone(),
            }),
            app.reactor_runtime.clone(),
        );
    }
    APP.with_borrow_mut(|slot| {
        assert!(slot.is_none());
        *slot = Some(app);
    });
    Ok(())
}
fn clear_app() {
    if let Some(Some(app)) = APP.take() {
        crate::checked(cdk_rsx_reactor::ic::shutdown());
        crate::checked(app.with(|scope| app.takt_runtime.view(scope).shutdown()));
        crate::checked(app.reactor_runtime.shutdown());
        crate::checked(app.reactor_runtime.scheduler.shutdown());
        drop(app);
    }
}
fn app_clear() -> bool {
    APP.inspect(|slot| slot.is_none_or(Option::is_none))
}
static ROOTS: &[TransientRoot] = &[
    TransientRoot {
        name: "callback fixture services",
        clear: clear_app,
        is_clear: app_clear,
    },
    TransientRoot {
        name: "Reactor controller",
        clear: || crate::checked(cdk_rsx_reactor::ic::shutdown()),
        is_clear: cdk_rsx_reactor::ic::is_shutdown,
    },
];
pub fn shutdown() -> cdk_rsx_store::Result<()> {
    cdk_rsx::transient::run_registered(ROOTS);
    Ok(())
}
