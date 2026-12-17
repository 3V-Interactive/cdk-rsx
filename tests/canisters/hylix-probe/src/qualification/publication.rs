//! Fail a real dirty-segment flush after a different segment changed stable bytes.
use cdk_rsx_platform::{
    StableMemory,
    memory::{Memory, MemoryError, MemoryResult},
};
use std::cell::Cell;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Fault {
    Off,
    Armed,
    Written(u64),
}

thread_local! {
    // The failed update must restore this control to Off along with the heap.
    static FAULT: Cell<Fault> = const { Cell::new(Fault::Off) };
}

pub(crate) fn arm() {
    assert!(FAULT.replace(Fault::Armed) == Fault::Off);
}

pub(crate) struct Probe(pub(crate) StableMemory);

// SAFETY: this wrapper owns the sole stable capability and forwards every
// successful operation unchanged. A failed write aborts via the IC host.
unsafe impl Memory for Probe {
    fn len(&self) -> u64 {
        self.0.len()
    }

    fn grow_to(&mut self, len: u64) -> MemoryResult<()> {
        self.0.grow_to(len)
    }

    fn read(&self, at: u64, out: &mut [u8]) -> MemoryResult<()> {
        self.0.read(at, out)
    }

    fn write(&mut self, at: u64, bytes: &[u8]) -> MemoryResult<()> {
        let segment = at / cdk_rsx_engine_hylix::WorkingSetConfig::default().segment_bytes as u64;
        match FAULT.get() {
            Fault::Off => {}
            Fault::Armed => {
                let mut before = vec![0; bytes.len()];
                self.0.read(at, &mut before)?;
                self.0.write(at, bytes)?;
                if before != bytes {
                    FAULT.set(Fault::Written(segment));
                }
                return Ok(());
            }
            Fault::Written(first) if first != segment => {
                return Err(MemoryError::InvalidInput(
                    "injected late Hylix flush failure",
                ));
            }
            Fault::Written(_) => {}
        }
        self.0.write(at, bytes)
    }

    fn abort(&self, error: MemoryError) -> ! {
        self.0.abort(error)
    }
}
