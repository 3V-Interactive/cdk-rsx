//! Actor attachment and startup wiring.
#[cdk_rsx::root(bindings = crate::scores::Scores, bind = |_, saved| Ok(crate::scores::Scores::bind(saved.players)))]
pub mod memory;
