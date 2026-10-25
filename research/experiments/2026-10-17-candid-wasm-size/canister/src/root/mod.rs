#[cdk_rsx::root(bindings = crate::echo::Echo, bind = |_, _| Ok(crate::echo::Echo {}))]
pub mod memory;
