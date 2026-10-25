//! Root attachment and startup dependency wiring only.
use crate::{client::Client, fields::Fields};
use cdk_rsx_store::{Bindings, Result, module::Module};
use std::rc::Rc;

#[cdk_rsx::root(bindings = Root, bind = Root::bind)]
pub mod memory;
use memory::current as Mem;

#[derive(Bindings)]
pub struct Root {
    pub fields: Rc<Fields>,
    pub first: Client,
    pub second: Client,
}
impl Root {
    fn bind(_: Module<Mem::Memory>, saved: &Mem::Memory) -> Result<Self> {
        let fields = Rc::new(Fields::bind(saved.fields));
        Ok(Self {
            first: Client::bind(fields.clone()),
            second: Client::bind(fields.clone()),
            fields,
        })
    }
}
