//! Install and reopen exact owner declarations. No application behavior lives here.
#[cdk_rsx::root(
    state = Rc<App>, view = AppView, error = Error,
    init = initialize, restore = restore, check = check_upgrade, shutdown = shutdown,
    arguments = (u8, cdk_rsx::Principal, cdk_rsx::Principal)
)]
pub mod memory;

use crate::{projection::Projection, service};
use cdk_rsx::{Principal, transient::RootKey};
use cdk_rsx_reactor::{Error, Result, Runtime, SchedulerSettings, scheduler::Scheduler};
use cdk_rsx_rechain::{archive, reader};
use cdk_rsx_store::{Actor, Scope, Store};
use memory::current as Mem;
use std::rc::Rc;

pub enum Role {
    Source(Rc<cdk_rsx_rechain::Runtime>, Rc<archive::Coordinator>),
    Archive(Rc<archive::Store>),
    Indexer(Rc<reader::Reader>, Projection),
}

#[cdk_rsx::service(actor = actor, error = Error)]
pub struct App {
    pub role: Role,
    pub source: Principal,
    pub archive: Principal,
    pub runtime: Rc<Runtime>,
    actor: Actor<Mem::Memory>,
}

impl App {
    fn install(
        store: &Store,
        role: u8,
        me: Principal,
        source: Principal,
        archive: Principal,
    ) -> Result<Self> {
        if role > 2
            || source == archive
            || source == Principal::anonymous()
            || archive == Principal::anonymous()
            || (role == 0 && me != source)
            || (role == 1 && me != archive)
            || (role == 2 && (me == source || me == archive))
        {
            return Err(Error::InvalidInput("invalid archive Reader topology"));
        }
        let actor = store.install(&Mem::KEY, |scope| {
            let record = scope.create(
                &Mem::KEY,
                Mem::Data {
                    role,
                    me,
                    source,
                    archive,
                },
            )?;
            let children = record.reference().children(scope, &Mem::KEY)?;
            children.transport.attach(
                scope,
                checked(cdk_rsx_reactor::memory::new_runtime(scope, me, 1)),
            )?;
            match role {
                0 => {
                    children.history.attach(
                        scope,
                        checked(cdk_rsx_rechain::memory::new(
                            scope,
                            &[service::chain(source)],
                        )),
                    )?;
                    children.coordinator.attach(
                        scope,
                        checked(archive::coordinator::memory::new(scope, source, 1, 4)),
                    )?;
                }
                1 => {
                    children.archived.attach(
                        scope,
                        checked(archive::memory::new(
                            scope,
                            source,
                            service::GENESIS,
                            service::ARCHIVE_LIMITS,
                            &[service::chain(source).read_config()],
                        )),
                    )?;
                }
                2 => {
                    children.reader.attach(
                        scope,
                        checked(reader::memory::new(
                            scope,
                            source,
                            service::GENESIS,
                            0,
                            service::RECORD_CONTRACT,
                            reader::Start::At(0),
                        )),
                    )?;
                    children
                        .projection
                        .attach(scope, crate::projection::create(scope)?)?;
                }
                _ => unreachable!("validated role"),
            }
            Ok(record)
        })?;
        let app = Self::bind(actor)?;
        if let Role::Source(_, coordinator) = &app.role {
            let registered = app.write_scope(|scope| {
                coordinator
                    .view(scope)
                    .register(archive, service::ARCHIVE_LIMITS)
            })?;
            registered.map_err(|_| Error::InvalidInput("cannot register configured archive"))?;
        }
        Ok(app)
    }

    fn bind(actor: Actor<Mem::Memory>) -> Result<Self> {
        let (data, runtime, role) = actor.read(|scope, root| {
            let data = *root.read(scope, &Mem::KEY)?;
            let children = root.children(scope, &Mem::KEY)?;
            let missing = cdk_rsx_store::Error::NotInstalled;
            let scheduler = checked(Scheduler::new(SchedulerSettings {
                max_callbacks: 2,
                reserved_control: 1,
                ..Default::default()
            }));
            let runtime = checked(Runtime::bind(
                scope,
                children
                    .transport
                    .reference(scope)?
                    .ok_or(missing.clone())?,
                data.me,
                1,
                scheduler,
            ));
            let role = match data.role {
                0 => Role::Source(
                    checked(cdk_rsx_rechain::Runtime::bind_with_read_limits(
                        scope,
                        children.history.reference(scope)?.ok_or(missing.clone())?,
                        &[service::chain(data.source)],
                        cdk_rsx_rechain::ReadLimits {
                            max_block_request_ranges: 1_001,
                        },
                    )),
                    checked(archive::Coordinator::bind(
                        scope,
                        children
                            .coordinator
                            .reference(scope)?
                            .ok_or(missing.clone())?,
                        data.source,
                    )),
                ),
                1 => Role::Archive(checked(archive::Store::bind(
                    scope,
                    children.archived.reference(scope)?.ok_or(missing.clone())?,
                    data.source,
                    service::GENESIS,
                    service::ARCHIVE_LIMITS,
                    &[service::chain(data.source).read_config()],
                ))),
                2 => Role::Indexer(
                    checked(reader::Reader::bind(
                        scope,
                        children.reader.reference(scope)?.ok_or(missing.clone())?,
                        data.source,
                        service::GENESIS,
                        0,
                        service::RECORD_CONTRACT,
                        service::READER_LIMITS,
                    )),
                    Projection::bind(children.projection.reference(scope)?.ok_or(missing)?),
                ),
                _ => return Err(cdk_rsx_store::Error::NotInstalled),
            };
            Ok((data, runtime, role))
        })?;
        Ok(Self {
            actor,
            source: data.source,
            archive: data.archive,
            runtime,
            role,
        })
    }

    pub fn read_scope<T>(
        &self,
        use_scope: impl FnOnce(&cdk_rsx_store::ReadScope<'_>) -> Result<T>,
    ) -> Result<T> {
        self.actor.read(|scope, _| Ok(use_scope(scope)))?
    }
    pub fn write_scope<T>(&self, use_scope: impl FnOnce(&Scope<'_>) -> Result<T>) -> Result<T> {
        self.actor.with(|scope, _| Ok(use_scope(scope)))?
    }
}

pub fn checked<T>(result: Result<T>) -> T {
    result.unwrap_or_else(|error| cdk_rsx::trap(format!("Archive Reader probe: {error:?}")))
}

pub fn current() -> Rc<App> {
    RootKey::with(&APP, Rc::clone)
}

fn install_app(app: App) -> Result<()> {
    let app = Rc::new(app);
    save(app.clone());
    #[cfg(target_family = "wasm")]
    {
        cdk_rsx_reactor::ic::start(
            app.actor.store().clone(),
            Rc::new(DirectCalls),
            app.runtime.clone(),
        );
        if let Role::Source(history, _) = &app.role {
            app.read_scope(|scope| {
                cdk_rsx_rechain::ic::start(history.view(scope), app.runtime.scheduler.clone());
                Ok(())
            })?;
        }
    }
    Ok(())
}

fn initialize((role, source, archive): (u8, Principal, Principal)) -> Result<()> {
    #[cfg(target_family = "wasm")]
    let store = Store::initialize()?;
    #[cfg(not(target_family = "wasm"))]
    let store = Store::default();
    install_app(App::install(
        &store,
        role,
        cdk_rsx::api::canister_self(),
        source,
        archive,
    )?)
}

fn restore() -> Result<()> {
    #[cfg(target_family = "wasm")]
    {
        let store = unsafe { Store::reopen() }?;
        install_app(App::bind(store.open(&Mem::KEY)?)?)
    }
    #[cfg(not(target_family = "wasm"))]
    {
        Err(Error::InvalidInput(
            "restore requires a prepared Wasm image",
        ))
    }
}

fn check_upgrade() -> Result<()> {
    let app = current();
    if app.runtime.scheduler.stats().permits != 0 {
        return Err(Error::InvalidInput(
            "drain archive Reader calls before restart",
        ));
    }
    if let Role::Source(_, coordinator) = &app.role {
        if app.read_scope(|scope| coordinator.view(scope).has_pending())? {
            return Err(Error::InvalidInput(
                "finish the archive acknowledgement before restart",
            ));
        }
    }
    Ok(())
}

fn shutdown() -> Result<()> {
    let app = current();
    cdk_rsx_rechain::ic::shutdown();
    cdk_rsx_reactor::ic::shutdown()?;
    app.runtime.scheduler.shutdown()
}

/// The application uses bounded direct RPC under the shared controller's
/// permits. It registers no Reactor delivery routes.
#[cfg(target_family = "wasm")]
struct DirectCalls;

#[cfg(target_family = "wasm")]
impl cdk_rsx_reactor::ic::Host for DirectCalls {
    fn receive(
        &self,
        _: &Scope<'_>,
        _: Principal,
        _: cdk_rsx_reactor::wire::BatchRef<'_>,
        _: u64,
    ) -> Result<cdk_rsx_reactor::Acknowledgement> {
        Err(Error::InvalidInput(
            "archive Reader probe has no Reactor delivery routes",
        ))
    }
    fn process(&self, _: &Scope<'_>, _: cdk_rsx_reactor::Priority, _: u64) -> Result<bool> {
        Ok(false)
    }
    fn fanout(&self, _: &Scope<'_>, _: u64) -> Result<bool> {
        Ok(false)
    }
    fn prepare(
        &self,
        _: &Scope<'_>,
        _: cdk_rsx_reactor::Priority,
        _: u64,
    ) -> Result<Option<cdk_rsx_reactor::Exchange>> {
        Ok(None)
    }
    fn finish(
        &self,
        _: &Scope<'_>,
        _: &mut cdk_rsx_reactor::Exchange,
        _: Option<cdk_rsx_reactor::Acknowledgement>,
        _: cdk_rsx_reactor::ic::PhysicalDisposition,
        _: u64,
    ) -> Result<()> {
        Err(Error::Corrupt("unexpected Reactor delivery completion"))
    }
}
