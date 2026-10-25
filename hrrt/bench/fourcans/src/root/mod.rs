//! One canister-local heap composition; reinstall and upgrade discard every service.
use cdk_rsx::{Principal, wire::Nat};
use hrrt_common::{Error, Result};
use hrrt_reactor::{
    Reactor, Runtime as ReactorRuntime, SchedulerSettings, Settings, scheduler::Scheduler,
};
use std::{cell::RefCell, rc::Rc};

pub struct Root {
    reactor: Rc<Reactor>,
    rechain: Rc<hrrt_rechain::Runtime>,
    coordinator: Rc<hrrt_takt::coordination::Coordinator>,
    select: crate::ledger::selectors::Selectors,
    commands: Rc<crate::ledger::Commands>,
    flows: Rc<crate::flows::Flows>,
    config: crate::config::Config,
}
impl Root {
    pub fn new(
        owner: Principal,
        items: Nat,
        budget: u64,
        concurrent: Nat,
        bytes: Nat,
        callbacks: Nat,
        canister: Principal,
    ) -> Result<Rc<Self>> {
        fn number(n: Nat) -> Result<u32> {
            n.try_to_u64()
                .and_then(|value| u32::try_from(value).ok())
                .ok_or(Error::InvalidInput("configuration exceeds u32"))
        }
        let settings = Settings {
            scheduler: SchedulerSettings {
                instruction_budget: budget,
                max_callbacks: number(callbacks)?,
                reserved_control: 4,
            },
            max_batch_items: number(items)?,
            max_batch_bytes: number(bytes)?,
            ..Default::default()
        };
        let scheduler = Scheduler::new(settings.scheduler)?;
        let reactor = Reactor::new(
            settings,
            ReactorRuntime::new(canister, 1, scheduler.clone())?,
        )?;
        let rechain = hrrt_rechain::Runtime::new(&crate::ledger::chains())?;
        let coordinator = hrrt_takt::coordination::Coordinator::new(
            reactor.clone(),
            hrrt_takt::coordination::Runtime::new(scheduler.clone()),
        );
        let work = crate::ledger::Work::new(owner);
        let select = crate::ledger::selectors::Selectors::new(work.clone());
        let commands = Rc::new(crate::ledger::Commands::new(
            rechain.clone(),
            hrrt_rechain::idempotency::Idempotency::new(0, 100_000)?,
            work,
            coordinator.clone(),
            reactor.clone(),
            Rc::new(hrrt_rechain::cleanup::Cleanup::default()),
            canister,
        ));
        let flows = crate::flows::Flows::new(
            number(concurrent)?,
            scheduler,
            commands.clone(),
            coordinator.clone(),
            reactor.clone(),
        )?;
        Ok(Rc::new(Self {
            reactor,
            rechain,
            coordinator,
            select,
            commands,
            flows,
            config: Default::default(),
        }))
    }
    pub fn reactor(&self) -> &Rc<Reactor> {
        &self.reactor
    }
    pub fn rechain(&self) -> &Rc<hrrt_rechain::Runtime> {
        &self.rechain
    }
    pub fn coordinator(&self) -> &Rc<hrrt_takt::coordination::Coordinator> {
        &self.coordinator
    }
    pub fn select(&self) -> &crate::ledger::selectors::Selectors {
        &self.select
    }
    pub fn commands(&self) -> &Rc<crate::ledger::Commands> {
        &self.commands
    }
    pub fn flows(&self) -> &Rc<crate::flows::Flows> {
        &self.flows
    }
    pub fn config(&self) -> &crate::config::Config {
        &self.config
    }
}
thread_local! {static APP:RefCell<Option<Rc<Root>>>=const{RefCell::new(None)};}
pub fn current() -> Rc<Root> {
    APP.with_borrow(|app| app.as_ref().expect("Fourcans is not initialized").clone())
}
pub fn checked<T>(result: Result<T>) -> T {
    result.unwrap_or_else(|error| cdk_rsx::trap(format!("HRRT Fourcans: {error:?}")))
}
pub fn read<T>(f: impl FnOnce(&Root) -> Result<T>) -> T {
    let app = current();
    checked(f(&app))
}
pub fn with<T>(f: impl FnOnce(&Root) -> Result<T>) -> T {
    read(f)
}
pub fn initialize(
    (owner, items, budget, concurrent, bytes, callbacks): (Principal, Nat, u64, Nat, Nat, Nat),
) -> Result<()> {
    let app = Root::new(
        owner,
        items,
        budget,
        concurrent,
        bytes,
        callbacks,
        cdk_rsx::api::canister_self(),
    )?;
    APP.with_borrow_mut(|slot| {
        assert!(slot.is_none(), "Fourcans already initialized");
        *slot = Some(app.clone());
    });
    #[cfg(target_family = "wasm")]
    crate::start_runtime(app)?;
    Ok(())
}
