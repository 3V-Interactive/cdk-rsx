//! Bind the owner once; binding reads no Probe or Child fields.
#[cdk_rsx::root(bindings = crate::probe::Probe, bind = |_, saved| Ok(crate::probe::Probe::bind(saved.probe)))]
pub mod memory;
