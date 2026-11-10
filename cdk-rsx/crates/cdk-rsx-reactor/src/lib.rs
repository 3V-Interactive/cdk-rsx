//! Direct retained transport, accessed through one borrowed actor frame.
#![feature(arbitrary_self_types_pointers, allocator_ext)]
mod error;
pub use error::{Error, Result};
pub mod ic;
pub mod profile;
pub mod scheduler;
mod settings;
mod transport;
#[cfg(feature = "tripwire-workload")]
pub mod tripwire_codec;
pub mod typed;
pub mod wire;
pub use settings::{Address, CompletionKind, SchedulerSettings, Settings};
pub use transport::*;
pub use wire::{
    Acknowledgement, Batch, Context, Decision, Origin, Outcome, Priority, WorkPriority,
};
#[cfg(test)]
mod tests;
