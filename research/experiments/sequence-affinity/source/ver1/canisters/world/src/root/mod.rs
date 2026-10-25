//! Root owns opaque child memory; the service receives only its own handle.
#[cdk_rsx::root(bindings = crate::World, bind = |_, memory| Ok(crate::World::bind(memory.world)))]
pub mod memory;
