//! Canister-local transient composition. Upgrade/reinstall discards all services.
use cdk_rsx::{Principal, wire::Nat};
use hrrt_common::{Error, Result};
use std::{cell::RefCell, rc::Rc};
pub struct Root {
    reactor: Rc<hrrt_reactor::Reactor>,
    rechain: Rc<hrrt_rechain::Runtime>,
    chat: Rc<crate::chat::Chat>,
    select: Rc<crate::chat::selectors::Selectors>,
    flow: Rc<hrrt_takt::Runtime>,
    send: Rc<crate::workflows::send::Send>,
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
        let concurrent = number(concurrent)?;
        let settings = hrrt_reactor::Settings {
            scheduler: hrrt_reactor::SchedulerSettings {
                instruction_budget: budget,
                max_callbacks: number(callbacks)?,
                reserved_control: 4,
            },
            max_batch_items: number(items)?,
            max_batch_bytes: number(bytes)?,
            ..Default::default()
        };
        let scheduler = hrrt_reactor::scheduler::Scheduler::new(settings.scheduler)?;
        let reactor = hrrt_reactor::Reactor::new(
            settings,
            hrrt_reactor::Runtime::new(canister, 1, scheduler.clone())?,
        )?;
        let rechain = hrrt_rechain::Runtime::new(&[hrrt_rechain::ChainConfig::of::<
            crate::workflows::send::operations::Business,
        >(
            "chat",
            "Chat business state",
            hrrt_rechain::Limits {
                record: false,
                ..Default::default()
            },
        )])?;
        let chat = crate::chat::Chat::new(owner, canister);
        let select = crate::chat::selectors::Selectors::new(chat.clone());
        let flow = hrrt_takt::Runtime::new(
            hrrt_takt::RuntimeSettings {
                max_pending: 20_000,
                max_concurrent: concurrent,
                max_physical: 40,
            },
            scheduler,
        )?;
        let send = crate::workflows::send::Send::new(
            owner,
            canister,
            concurrent,
            flow.clone(),
            rechain.clone(),
            chat.clone(),
            select.clone(),
        )?;
        Ok(Rc::new(Self {
            reactor,
            rechain,
            chat,
            select,
            flow,
            send,
        }))
    }
    pub fn reactor(&self) -> &Rc<hrrt_reactor::Reactor> {
        &self.reactor
    }
    pub fn rechain(&self) -> &Rc<hrrt_rechain::Runtime> {
        &self.rechain
    }
    pub fn chat(&self) -> &Rc<crate::chat::Chat> {
        &self.chat
    }
    pub fn select(&self) -> &Rc<crate::chat::selectors::Selectors> {
        &self.select
    }
    pub fn flow(&self) -> &Rc<hrrt_takt::Runtime> {
        &self.flow
    }
    pub fn send(&self) -> &Rc<crate::workflows::send::Send> {
        &self.send
    }
}
thread_local! {static APP:RefCell<Option<Rc<Root>>>=const{RefCell::new(None)};}
pub fn current() -> Rc<Root> {
    APP.with_borrow(|app| app.as_ref().expect("Chat is not initialized").clone())
}
pub fn checked<T>(result: Result<T>) -> T {
    result.unwrap_or_else(|e| cdk_rsx::trap(format!("HRRT Chat: {e:?}")))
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
        assert!(slot.is_none(), "Chat already initialized");
        *slot = Some(app.clone());
    });
    #[cfg(target_family = "wasm")]
    crate::start_runtime(app)?;
    Ok(())
}
