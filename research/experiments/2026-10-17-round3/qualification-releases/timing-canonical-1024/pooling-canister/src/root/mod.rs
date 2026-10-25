//! Persistent attachment and startup wiring only.
#[cdk_rsx::root(bindings = crate::probe::Probe, bind = |_, saved| Ok(crate::probe::Probe::bind(saved.probe)))]
pub mod memory;
