use cdk_rsx::Principal;
use hrrt_common::{Error, Result};
use serde::Deserialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SchedulerSettings {
    pub instruction_budget: u64,
    pub max_callbacks: u32,
    pub reserved_control: u32,
}
impl Default for SchedulerSettings {
    fn default() -> Self {
        Self {
            instruction_budget: 1_000_000_000,
            max_callbacks: 40,
            reserved_control: 4,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub scheduler: SchedulerSettings,
    pub max_batch_items: u32,
    pub max_batch_bytes: u32,
    pub call_timeout_millis: u32,
    pub retry_millis: u32,
    pub max_retry_millis: u32,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            scheduler: SchedulerSettings::default(),
            max_batch_items: 64,
            max_batch_bytes: 1_900_000,
            call_timeout_millis: 10_000,
            retry_millis: 1_000,
            max_retry_millis: 60_000,
        }
    }
}
impl Settings {
    pub fn validate(self) -> Result<()> {
        if self.scheduler.instruction_budget == 0
            || self.scheduler.max_callbacks == 0
            || self.scheduler.reserved_control > self.scheduler.max_callbacks
            || self.max_batch_items == 0
            || self.max_batch_items > 1024
            || !(1024..=1_900_000).contains(&self.max_batch_bytes)
            || self.retry_millis == 0
            || self.max_retry_millis < self.retry_millis
            || self.call_timeout_millis == 0
            || self.call_timeout_millis > 300_000
        {
            return Err(Error::InvalidInput("invalid Reactor settings"));
        }
        Ok(())
    }
}
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, cdk_rsx::WireType, serde::Deserialize, serde::Serialize,
)]
pub struct Address {
    pub canister: Principal,
    pub id: u64,
}
impl Ord for Address {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.canister
            .as_slice()
            .cmp(other.canister.as_slice())
            .then(self.id.cmp(&other.id))
    }
}
impl PartialOrd for Address {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompletionKind {
    Response,
    Event,
}
