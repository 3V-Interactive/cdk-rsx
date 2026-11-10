//! Typed Nyxus graph execution through borrowed actor-frame service views.
//!
//! One shared Reactor scheduler drives all workflows. Complete versioned owner
//! records retain progress, requests, results and accounting; transient drivers
//! are rebuilt at root binding. Actual lifecycle/performance qualification is
//! tracked in the isolated experiment's evidence, separately from source tests.
#![feature(arbitrary_self_types_pointers)]
pub mod adapters;
mod authoring;
pub mod coordination;
pub mod driver;
mod engine;
pub mod inspector;
pub mod memory;
pub mod migration;
mod payload;
pub use cdk_rsx_reactor::{Error, Result};
pub use payload::PayloadSize;
mod ready;
pub mod runtime;
mod state;
pub mod types;
pub use cdk_rsx_takt_derive::Progress;
pub use engine::{
    CallTicket, Engine, EngineView, ExecutionPage, HandlerTicket, HistoryMetadata, NodeSnapshot,
    PreparedRequest, Run, Snapshot,
};
pub use runtime::Runtime;
pub use types::*;
