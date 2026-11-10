//! Explicit opt-in cold reader-upgrade lifecycle and retained transport host.
use cdk_rsx::transient::{Reclaimable, ReclaimableKey, TransientRoot};
use cdk_rsx_reactor::Result;
use cdk_rsx_reactor::{
    Acknowledgement, Exchange, Priority, Reactor, Runtime,
    ic::{Host, PhysicalDisposition},
    wire::BatchRef,
};
use cdk_rsx_store::{Actor, ReadScope, Scope, Store};
use std::rc::Rc;

pub struct App {
    pub actor: Actor<crate::root::memory::current::Memory>,
    pub store: Store,
    pub runtime: Rc<Runtime>,
    pub reactor: Rc<Reactor>,
    pub observer: Rc<crate::observer::Observer>,
}
impl App {
    pub fn with<T>(&self, f: impl for<'s> FnOnce(&Scope<'s>) -> Result<T>) -> Result<T> {
        self.store.with(|scope| Ok(f(scope)))?
    }
    pub fn read<T>(&self, f: impl for<'s> FnOnce(&ReadScope<'s>) -> Result<T>) -> Result<T> {
        self.store.read(|scope| Ok(f(scope)))?
    }
    pub fn check_reader_upgrade(&self) -> Result<()> {
        // This fixture owns no business workflow or unresolved application address.
        self.read(|scope| self.reactor.view(scope).assert_reader_upgrade_ready())
    }
}
thread_local! { static APP: Reclaimable<Option<Rc<App>>> = const { Reclaimable::new() }; }
pub fn with<T>(f: impl FnOnce(&Rc<App>) -> Result<T>) -> Result<T> {
    APP.with_borrow(|slot| f(slot.as_ref().expect("reader fixture runtime")))
}
pub fn install(app: Rc<App>) -> Result<()> {
    app.with(|scope| {
        app.reactor
            .view(scope)
            .add_peer(crate::self_id(), cdk_rsx::api::time())
    })?;
    #[cfg(target_family = "wasm")]
    cdk_rsx_reactor::ic::start(
        app.store.clone(),
        Rc::new(Adapter {
            reactor: app.reactor.clone(),
            observer: app.observer.clone(),
        }),
        app.runtime.clone(),
    );
    APP.with_borrow_mut(|slot| {
        assert!(slot.is_none());
        *slot = Some(app);
    });
    Ok(())
}
fn clear_app() {
    if let Some(Some(app)) = APP.take() {
        crate::checked(cdk_rsx_reactor::ic::shutdown_for_reader_upgrade());
        crate::checked(app.runtime.shutdown());
        crate::checked(app.runtime.scheduler.shutdown());
        drop(app);
    }
}
fn app_clear() -> bool {
    APP.inspect(|slot| slot.is_none_or(Option::is_none))
}
static ROOTS: &[TransientRoot] = &[
    TransientRoot {
        name: "reader fixture services",
        clear: clear_app,
        is_clear: app_clear,
    },
    TransientRoot {
        name: "Reactor controller",
        clear: || crate::checked(cdk_rsx_reactor::ic::shutdown_for_reader_upgrade()),
        is_clear: cdk_rsx_reactor::ic::is_shutdown,
    },
];
pub fn shutdown() -> cdk_rsx_store::Result<()> {
    cdk_rsx::transient::run_registered(ROOTS);
    Ok(())
}
struct Adapter {
    reactor: Rc<Reactor>,
    observer: Rc<crate::observer::Observer>,
}
impl Host for Adapter {
    fn receive(
        &self,
        scope: &Scope<'_>,
        sender: cdk_rsx::Principal,
        batch: BatchRef<'_>,
        now: u64,
    ) -> Result<Acknowledgement> {
        self.reactor
            .view(scope)
            .receive(sender, batch, now, || cdk_rsx::api::performance_counter(0))
    }
    fn process(&self, scope: &Scope<'_>, priority: Priority, now: u64) -> Result<bool> {
        self.reactor
            .view(scope)
            .process_one(priority, now, |context, route, body| {
                assert!(
                    cfg!(feature = "reader-two"),
                    "reader one cannot process generation two"
                );
                assert_eq!(context.peer, crate::self_id());
                assert_eq!(route, "reader.notify.v1");
                self.observer
                    .view(scope)
                    .delivered(body, &context.origin.operation)?;
                Ok(cdk_rsx_reactor::Decision::Reply(vec![]))
            })
    }
    fn fanout(&self, scope: &Scope<'_>, now: u64) -> Result<bool> {
        self.reactor.view(scope).fanout_one(now)
    }
    fn prepare(&self, scope: &Scope<'_>, priority: Priority, now: u64) -> Result<Option<Exchange>> {
        let exchange = self.reactor.view(scope).prepare_exchange(priority, now)?;
        if let Some(exchange) = &exchange {
            let bytes = cdk_rsx::wire::encode_request(
                cdk_rsx_reactor::wire::RECEIVE_METHOD_ID,
                &exchange.batch,
                cdk_rsx_reactor::wire::PAYLOAD_LIMITS,
            )
            .unwrap();
            self.observer.view(scope).prepared(&bytes)?;
        }
        Ok(exchange)
    }
    fn finish(
        &self,
        scope: &Scope<'_>,
        exchange: &mut Exchange,
        ack: Option<Acknowledgement>,
        _disposition: PhysicalDisposition,
        now: u64,
    ) -> Result<()> {
        self.reactor.view(scope).finish_exchange(exchange, ack, now)
    }
}
