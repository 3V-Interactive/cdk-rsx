//! Typed cdk-rsx endpoints over a root with stable workflow memory.
//! The root marker owns installation and upgrades. Domain operations keep each
//! step synchronous and bounded, returning owned public response values.

pub mod api;
pub mod root;
mod workflows;

pub use workflows::{Completion, Progress, Workflows};

use cdk_rsx::{query, update};

#[update(guard = cdk_rsx::guards::controller)]
fn admit(id: u64, nodes: u32, input: Vec<u8>) {
    root::with(|workflows| workflows.admit(id, nodes, &input));
}

#[update(guard = cdk_rsx::guards::controller)]
fn advance(id: u64) -> Option<api::Completion> {
    root::with(|workflows| Ok(workflows.advance(id)?.map(api::Completion::from)))
}

#[query]
fn progress(id: u64) -> api::Progress {
    root::read(|workflows| Ok(workflows.progress(id)?.into()))
}

#[query]
fn recent(id: u64) -> Vec<api::Completion> {
    root::read(|workflows| {
        Ok(workflows
            .recent(id)?
            .into_iter()
            .map(api::Completion::from)
            .collect())
    })
}

#[query]
fn build_revision() -> u32 {
    if cfg!(feature = "revision-two") { 2 } else { 1 }
}
