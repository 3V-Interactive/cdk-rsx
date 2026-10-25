//! Root owns opaque child memory; the service receives only its own handle.
#[cdk_rsx::root(bindings = crate::Workflows, bind = |_, memory| Ok(crate::Workflows::bind(memory.workflows)))]
pub mod memory;
