//! Two startup-injected clients use the same module without knowing its owner.
use crate::{fields::Fields, protocol::Work};
use cdk_rsx_store::binding::{Access, MutAccess};
use cdk_rsx_store::{Bindings, Result};
use std::rc::Rc;

#[derive(Bindings)]
pub struct Client {
    fields: Rc<Fields>,
}
impl Client {
    pub fn bind(fields: Rc<Fields>) -> Self {
        Self { fields }
    }
}
impl<A: Access> ClientView<'_, A> {
    pub fn read(&self, work: Work) -> Result<u64> {
        match work {
            Work::ScalarRead => self.fields().counter(),
            Work::CellRead => self.fields().cell(),
            Work::DequeRead => self.fields().first(),
            _ => unreachable!(),
        }
    }
}
impl<A: MutAccess> ClientView<'_, A> {
    pub fn write(&self, work: Work, value: u64) -> Result<()> {
        match work {
            Work::ScalarWrite => self.fields().set_counter(value),
            Work::DequePush => self.fields().push(value),
            _ => unreachable!(),
        }
    }
}
