//! Actor attachment and startup wiring; measured operations live in the service.
#[cdk_rsx::root(bindings = crate::map_service::Bench, bind = |_, saved| Ok(crate::map_service::Bench::bind(saved.entries)))]
pub mod memory;
