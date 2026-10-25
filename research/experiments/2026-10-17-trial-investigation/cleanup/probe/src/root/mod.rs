//! Root attachments and startup wiring only.
#[cdk_rsx::root(bindings = Root, bind = Root::bind)]
pub mod memory;

#[derive(cdk_rsx_store::Bindings)]
pub struct Root {
    pub branches: crate::branches::Branches,
}

impl Root {
    fn bind(
        _: cdk_rsx_store::module::Module<memory::v1::Memory>,
        saved: &memory::v1::Memory,
    ) -> cdk_rsx_store::Result<Self> {
        Ok(Self {
            branches: crate::branches::Branches::bind(saved.branches),
        })
    }
}
