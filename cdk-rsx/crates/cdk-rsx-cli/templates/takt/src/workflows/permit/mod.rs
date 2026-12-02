pub mod memory;
pub mod operations;

cdk_rsx_takt::workflow!("permit");

pub use generated::Engine as PermitEngine;
pub use operations::Operations;
