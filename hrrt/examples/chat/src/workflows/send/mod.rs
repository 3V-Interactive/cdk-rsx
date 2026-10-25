pub mod data;
pub mod operations;
pub mod rules;
#[allow(dead_code, unused_variables)]
pub mod generated {
    include!(concat!(env!("OUT_DIR"), "/send.rs"));
}
use crate::{
    api,
    chat::{Chat, selectors::Selectors},
};
use cdk_rsx::Principal;
use data as M;
use hrrt_common::{Error, Result};
use hrrt_takt::{Engine, Runtime};
use std::{cell::Cell, rc::Rc};
pub struct Send {
    owner: Principal,
    canister: Principal,
    admitted: Cell<u64>,
    rejected: Cell<u64>,
    engine: Rc<Engine<M::Progress, M::Error>>,
    chain: Rc<hrrt_rechain::Runtime>,
    chat: Rc<Chat>,
    select: Rc<Selectors>,
}
impl Send {
    pub fn new(
        owner: Principal,
        canister: Principal,
        concurrent: u32,
        runtime: Rc<Runtime>,
        chain: Rc<hrrt_rechain::Runtime>,
        chat: Rc<Chat>,
        select: Rc<Selectors>,
    ) -> Result<Rc<Self>> {
        let settings = hrrt_takt::Settings {
            max_pending: 20_000,
            max_concurrent: concurrent,
            max_results: 4096,
            ..Default::default()
        };
        Ok(Rc::new(Self {
            owner,
            canister,
            admitted: Cell::new(0),
            rejected: Cell::new(0),
            engine: Rc::new(Engine::new(1, generated::settings(settings), runtime)?),
            chain,
            chat,
            select,
        }))
    }
    pub fn engine(&self) -> &Rc<Engine<M::Progress, M::Error>> {
        &self.engine
    }
    pub fn admitted(&self) -> Result<u64> {
        Ok(self.admitted.get())
    }
    pub fn rejected(&self) -> Result<u64> {
        Ok(self.rejected.get())
    }
    pub fn status(&self, caller: Principal, id: u64, now: u64) -> Result<api::WorkflowStatus> {
        let Some(saved) = self.engine.status(id, now)? else {
            return Ok(api::WorkflowStatus::Missing);
        };
        if caller != self.owner && !rules::authorized(caller, &saved) {
            return Ok(api::WorkflowStatus::Missing);
        }
        Ok(rules::status(&saved))
    }
    pub fn definition(self: &Rc<Self>) -> generated::Workflow<Rc<Self>> {
        generated::Workflow::new(self.clone())
    }
    pub fn start_driver(self: &Rc<Self>, reactor: Rc<hrrt_reactor::Reactor>) -> Result<()> {
        hrrt_takt::driver::attach(self.engine.clone(), self.definition(), reactor, |e| {
            error(format!("{e:?}"))
        })?;
        Ok(())
    }
    fn reject(&self, reason: impl Into<String>) -> Result<api::Outcome> {
        self.rejected
            .set(self.rejected.get().checked_add(1).ok_or(Error::Overflow)?);
        Ok(api::Outcome::Err(reason.into()))
    }
    pub fn submit(
        self: &Rc<Self>,
        caller: Principal,
        input: api::SendInput,
        now: u64,
    ) -> Result<api::Outcome> {
        if input.body.is_empty() || input.body.len() > 4096 {
            return self.reject("Body must contain 1..4096 bytes");
        }
        let (Some(sender), Some(target), Some(nonce)) = (
            crate::chat::identity(&input.sender),
            crate::chat::identity(&input.target),
            crate::chat::identity(&input.nonce),
        ) else {
            return self.reject("Identity exceeds the stored 128-bit range");
        };
        if self.select.principal(sender)? != Some(caller) {
            return self.reject("Sender does not belong to caller on this shard");
        }
        let Ok((destination, object)) = cdk_rsx_dcid::decode_with_id(&input.target) else {
            return self.reject("Invalid target DCID");
        };
        let Some(object) = crate::chat::identity(&object) else {
            return self.reject("Invalid target DCID");
        };
        let request = M::Request {
            caller,
            canister: self.canister,
            destination,
            direct: object % 2 == 0,
            sender,
            target,
            nonce,
            body: Rc::new(input.body),
            timestamp: now,
            sequence: 0,
            failure: error(""),
        };
        match self
            .engine
            .send(&self.definition(), M::Progress::Request(request), now, 32)?
        {
            Ok(id) => {
                self.admitted
                    .set(self.admitted.get().checked_add(1).ok_or(Error::Overflow)?);
                Ok(api::Outcome::Ok(id.into()))
            }
            Err(problem) => self.reject(format!("{problem:?}")),
        }
    }
}
pub fn error(text: impl AsRef<str>) -> M::Error {
    let text = text.as_ref();
    let mut end = text.len().min(1024);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    M::Error(text[..end].into())
}
