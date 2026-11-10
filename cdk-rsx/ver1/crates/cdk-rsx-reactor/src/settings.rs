pub use crate::transport::memory::v1::{Address, CompletionKind, SchedulerSettings, Settings};
use cdk_rsx_common::{Error, Result};

impl Default for SchedulerSettings {
    fn default() -> Self {
        Self {
            instruction_budget: 1_000_000_000,
            max_callbacks: 40,
            reserved_control: 4,
        }
    }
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
