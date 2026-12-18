//! Exact source/configuration contract for the retained local definition.
mod memory;
mod operations;
mod rules;
cdk_rsx_takt::workflow!("flow");

use crate::probe::Probe;
use cdk_rsx_store::Scope;
use cdk_rsx_takt::DefinitionFactory;
use operations::Operations;
use std::rc::Rc;

pub use memory::{Memory, Progress};

pub fn confirmed_receipt() -> Progress {
    let mut bytes = memory::v1::Receipt::default();
    bytes.push(41);
    Progress::Receipt(bytes)
}

#[cfg(test)]
pub const GRAPH: Option<[u8; 32]> =
    <generated::Workflow<Operations<'_, '_>> as cdk_rsx_takt::Definition>::SIGNATURE;

pub const CONTRACT: [u8; 32] = cdk_rsx_memory_abi::semantic_source(
    "pending-local/definition/v1",
    &[
        include_str!("flow.takt.json"),
        include_str!("mod.rs"),
        include_str!("operations.rs"),
        include_str!("rules.rs"),
        include_str!("../probe.rs"),
        include_str!("../lib.rs"),
        include_str!("../root/mod.rs"),
        if cfg!(feature = "bad-definition") {
            "bad"
        } else {
            "local"
        },
    ],
);

pub struct Factory {
    pub probe: Rc<Probe>,
}
impl DefinitionFactory for Factory {
    type Data = Progress;
    type Error = u32;
    type View<'a, 's>
        = generated::Workflow<Operations<'a, 's>>
    where
        Self: 'a,
        's: 'a;
    fn view<'a, 's>(&'a self, scope: &'a Scope<'s>) -> Self::View<'a, 's> {
        generated::Workflow::new(Operations {
            probe: &self.probe,
            scope,
        })
    }
}
