//! Bind the dispatch handles, reducers and immutable canister identity once.
use crate::{api, objects::Objects};
use cdk_rsx::{Principal, wire::Nat};
use cdk_rsx_reactor::Result;
use cdk_rsx_rechain::{Chain, DispatchError, Runtime};
use cdk_rsx_store::Scope;
use std::rc::Rc;
pub struct Main;
impl Chain for Main {
    const ID: u8 = 0;
    type Action = api::Action;
}
pub struct Commands {
    chain: Rc<Runtime>,
    objects: Rc<Objects>,
    counter: Rc<crate::counter::Counter>,
    canister: Principal,
}
impl Commands {
    pub fn new(
        chain: Rc<Runtime>,
        objects: Rc<Objects>,
        counter: Rc<crate::counter::Counter>,
        canister: Principal,
    ) -> Self {
        Self {
            chain,
            objects,
            counter,
            canister,
        }
    }
}
pub struct CommandsView<'a, 's> {
    service: &'a Commands,
    scope: &'a Scope<'s>,
}
impl Commands {
    pub fn view<'a, 's>(&'a self, scope: &'a Scope<'s>) -> CommandsView<'a, 's> {
        CommandsView {
            service: self,
            scope,
        }
    }
}
impl<'s> CommandsView<'_, 's> {
    fn chain(&self) -> cdk_rsx_rechain::View<'_, Scope<'s>> {
        self.service.chain.view(self.scope)
    }
    fn counter(&self) -> crate::counter::View<'_, Scope<'s>> {
        self.service.counter.view(self.scope)
    }
    fn objects(&self) -> crate::objects::View<'_, Scope<'s>> {
        self.service.objects.view(self.scope)
    }
    fn canister(&self) -> Principal {
        self.service.canister
    }

    pub fn create(&self, name: String, now: u64) -> Result<api::CreateResult> {
        let index = self
            .chain()
            .stats(Main::ID)?
            .expect("installed main chain")
            .next_index;
        let id = match cdk_rsx_dcid::encode_with_id(&self.canister(), &Nat::from(index)) {
            Ok(id) => id,
            Err(e) => return Ok(Err(DispatchError::App(api::Error::Dcid(e)))),
        };
        let action = api::Action::Create {
            id: id.clone(),
            name: name.clone(),
        };
        Ok(self
            .chain()
            .dispatch::<Main, _>(&action, &(self.counter(), self.objects()), now, |_, _| {
                Ok(())
            })?
            .map(|block_id| api::Object {
                id,
                block_id: block_id.into(),
                name,
            }))
    }
    pub fn add(
        &self,
        amount: Nat,
        now: u64,
    ) -> Result<core::result::Result<Nat, DispatchError<api::Error>>> {
        Ok(self
            .chain()
            .dispatch::<Main, _>(
                &api::Action::Add(amount.clone()),
                &(self.counter(), self.objects()),
                now,
                |_, _| Ok(()),
            )?
            .map(Nat::from))
    }
}
