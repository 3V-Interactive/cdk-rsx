//! Benchmark controls. Fault injection is transient and never changes reducer state.

use hrrt_common::Result;
use std::cell::{Cell, RefCell};

#[derive(Default)]
pub struct Faults {
    remaining: u8,
    rejected: Option<Vec<u8>>,
    mismatch: bool,
}

#[derive(Default)]
pub struct Config {
    endpoint_telemetry: Cell<bool>,
    faults: RefCell<Faults>,
    counters: RefCell<(u64, u64)>,
}
impl Config {
    pub fn telemetry(&self) -> Result<bool> {
        Ok(self.endpoint_telemetry.get())
    }
    pub fn admissions(&self) -> (u64, u64) {
        *self.counters.borrow()
    }
    pub fn retry_bytes_match(&self) -> bool {
        !self.faults.borrow().mismatch
    }
}
impl Config {
    pub fn set_telemetry(&self, enabled: bool) -> Result<()> {
        self.endpoint_telemetry.set(enabled);
        Ok(())
    }
    pub fn record_admission(&self, accepted: bool) {
        let mut counts = self.counters.borrow_mut();
        if accepted {
            counts.0 += 1;
        } else {
            counts.1 += 1;
        }
    }
    pub fn reject_next(&self, count: u8) {
        *self.faults.borrow_mut() = Faults {
            remaining: count,
            ..Default::default()
        };
    }
    pub fn should_reject(&self, command: &crate::wire::Command) -> bool {
        let mut faults = self.faults.borrow_mut();
        if faults.remaining == 0 && faults.rejected.is_none() {
            return false;
        }
        let bytes = hrrt_takt::encode_message(command).expect("typed fault probe");
        if let Some(saved) = &faults.rejected {
            let mismatch = saved != &bytes;
            faults.mismatch |= mismatch;
            if faults.remaining == 0 {
                faults.rejected = None;
            }
        }
        if faults.remaining == 0 {
            return false;
        }
        faults.remaining -= 1;
        faults.rejected = Some(bytes);
        true
    }
}
