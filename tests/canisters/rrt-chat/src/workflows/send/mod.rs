pub mod memory;
pub mod operations;
#[cfg(feature = "delivery-pilot")]
pub(crate) mod pilot;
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
use cdk_rsx_reactor::Result;
use cdk_rsx_store::{
    Access, ModuleRef, Scope,
    binding::{Memory as Binding, MemoryView},
};
use cdk_rsx_takt::{Engine, Runtime};
use memory::current as Mem;
use std::rc::Rc;
pub struct Send {
    memory: Binding<Mem::Memory>,
    pub engine: Rc<Engine<Mem::Progress, Mem::Error>>,
    chain: Rc<cdk_rsx_rechain::Runtime>,
    chat: Rc<Chat>,
    select: Rc<Selectors>,
}
impl Send {
    pub fn bind(
        access: &impl Access,
        reference: ModuleRef<Mem::Memory>,
        concurrent: u32,
        runtime: Rc<Runtime>,
        chain: Rc<cdk_rsx_rechain::Runtime>,
        chat: Rc<Chat>,
        select: Rc<Selectors>,
    ) -> Result<Rc<Self>> {
        let children = reference.children(access, &Mem::KEY)?;
        let engine = Rc::new(Engine::bind(
            children.engine.reference(access)?.unwrap(),
            1,
            generated::settings(Mem::settings(concurrent)),
            runtime,
        )?);
        Ok(Rc::new(Self {
            memory: Mem::bind(reference),
            engine,
            chain,
            chat,
            select,
        }))
    }
    pub fn view<'a, A: Access>(&'a self, access: &'a A) -> SendView<'a, A> {
        SendView {
            service: self,
            access,
            memory: self.memory.view(access),
        }
    }
}
pub struct SendView<'a, A: Access> {
    service: &'a Send,
    access: &'a A,
    memory: MemoryView<'a, A, Mem::Memory>,
}
impl<A: Access> Copy for SendView<'_, A> {}
impl<A: Access> Clone for SendView<'_, A> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<A: Access> SendView<'_, A> {
    pub fn engine(&self) -> cdk_rsx_takt::EngineView<'_, A, Mem::Progress, Mem::Error> {
        self.service.engine.view(self.access)
    }
    fn chain(&self) -> cdk_rsx_rechain::View<'_, A> {
        self.service.chain.view(self.access)
    }
    fn chat(&self) -> crate::chat::ChatView<'_, A> {
        self.service.chat.view(self.access)
    }
    fn select(&self) -> crate::chat::selectors::SelectorsView<'_, A> {
        self.service.select.view(self.access)
    }
}
pub fn error(text: impl AsRef<str>) -> Mem::Error {
    let text = text.as_ref();
    let mut end = text.len().min(1024);
    while !text.is_char_boundary(end) {
        end -= 1
    }
    text[..end].into()
}
impl<A: Access> SendView<'_, A> {
    pub fn admitted(&self) -> Result<u64> {
        Ok(self.memory.read()?.admitted)
    }
    pub fn rejected(&self) -> Result<u64> {
        Ok(self.memory.read()?.rejected)
    }
    pub fn status(&self, caller: Principal, id: u64, now: u64) -> Result<api::WorkflowStatus> {
        let Some(snapshot) = self.engine().status(id, now)? else {
            return Ok(api::WorkflowStatus::Missing);
        };
        if caller != self.memory.read()?.owner && !rules::authorized(caller, &snapshot) {
            return Ok(api::WorkflowStatus::Missing);
        }
        Ok(rules::status(&snapshot))
    }
}
impl SendView<'_, Scope<'_>> {
    pub fn definition(&self) -> generated::Workflow<Self> {
        generated::Workflow::new(*self)
    }
    fn reject(&self, reason: impl Into<String>) -> Result<api::Outcome> {
        let mut state = self.memory.write()?;
        state.rejected = state.rejected.checked_add(1).expect("admission counter");
        Ok(api::Outcome::Err(reason.into()))
    }
    pub fn submit(
        &self,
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
        if self.select().principal(sender)? != Some(caller) {
            return self.reject("Sender does not belong to caller on this shard");
        }
        let Ok((destination, object)) = cdk_rsx_dcid::decode_with_id(&input.target) else {
            return self.reject("Invalid target DCID");
        };
        let Some(object) = crate::chat::identity(&object) else {
            return self.reject("Invalid target DCID");
        };
        // An ingress replay must carry the original deadline, even when it
        // creates a new workflow. Never rebase it on the time of submission.
        #[cfg(feature = "expiry-pilot")]
        let Some(timestamp) = input
            .expires_at
            .checked_sub(crate::chat::LIFETIME_NS)
            .filter(|start| *start <= now && now < input.expires_at)
        else {
            return self.reject("TransactionExpired");
        };
        #[cfg(not(feature = "expiry-pilot"))]
        let timestamp = now;
        let request = Mem::Request {
            caller,
            canister: self.memory.read()?.canister,
            destination,
            direct: object % 2 == 0,
            sender,
            target,
            nonce,
            body: cdk_rsx_collections::nyxus::SharedSlice::from_std_vec(input.body),
            timestamp,
            sequence: 0,
            failure: error(""),
        };
        match self
            .engine()
            .send(&self.definition(), Mem::Progress::Request(request), now, 32)?
        {
            Ok(id) => {
                let mut state = self.memory.write()?;
                state.admitted = state.admitted.checked_add(1).expect("admission counter");
                Ok(api::Outcome::Ok(id.into()))
            }
            Err(problem) => self.reject(format!("{problem:?}")),
        }
    }
}

pub struct Factory(pub Rc<Send>);
impl cdk_rsx_takt::DefinitionFactory for Factory {
    type Data = Mem::Progress;
    type Error = Mem::Error;
    type View<'a, 's>
        = generated::Workflow<SendView<'a, Scope<'s>>>
    where
        Self: 'a,
        's: 'a;
    fn view<'a, 's>(&'a self, scope: &'a Scope<'s>) -> Self::View<'a, 's> {
        self.0.view(scope).definition()
    }
}
