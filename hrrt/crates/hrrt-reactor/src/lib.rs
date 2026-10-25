//! Ordinary Rust heap scheduler and authenticated batched canister transport.
//! Reinstall starts fresh; upgrades are unsupported and discard heap state.
pub mod ic;
pub mod profile;
pub mod scheduler;
mod settings;
mod transport;
pub mod typed;
pub mod wire;
pub use settings::{Address, CompletionKind, SchedulerSettings, Settings};
pub use transport::*;
pub use wire::{
    Acknowledgement, Batch, Context, Decision, Origin, Outcome, Priority, WorkPriority,
};
#[cfg(test)]
mod tests;
