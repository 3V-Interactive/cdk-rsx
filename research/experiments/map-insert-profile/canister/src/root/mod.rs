//! Only persistent attachment and startup dependency wiring live in the root.
#[cdk_rsx::root(bindings = crate::map_service::Bench, bind = |_, saved| Ok(crate::map_service::Bench::bind(saved.bench)))]
pub mod memory;
