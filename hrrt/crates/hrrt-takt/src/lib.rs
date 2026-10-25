//! Typed graph execution on the ordinary Rust heap.
//!
//! One shared Reactor scheduler drives all workflows. This experiment preserves
//! execution and effect identities while running, and intentionally loses every
//! workflow, request and result on upgrade or reinstall.
pub mod adapters;
pub mod coordination;
pub mod driver;
mod engine;
mod ready;
pub mod inspector;
pub mod runtime;
mod state;
pub mod types;
pub use engine::{
    CallTicket, Engine, ExecutionPage, HandlerTicket, HistoryMetadata, NodeSnapshot, Run, Snapshot,
};
pub use runtime::Runtime;
pub use types::*;
