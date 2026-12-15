//! Count successful writes to the actual provider during one dispatch.
//! The listener runs before the Store frame commits its remaining dirty segments.
use cdk_rsx_platform::memory::{Memory, MemoryError, MemoryResult};
use std::cell::Cell;

thread_local! {
    static WRITTEN: Cell<usize> = const { Cell::new(0) };
}

pub fn reset() {
    WRITTEN.set(0);
}

pub fn bytes() -> usize {
    WRITTEN.get()
}

pub struct Observed<M>(pub M);

// SAFETY: the provider is moved into the wrapper and remains exclusive.
// Only the byte count is observable. All access and aborts go to the provider.
unsafe impl<M: Memory> Memory for Observed<M> {
    fn abort(&self, error: MemoryError) -> ! {
        self.0.abort(error)
    }

    fn len(&self) -> u64 {
        self.0.len()
    }

    fn grow_to(&mut self, len: u64) -> MemoryResult<()> {
        self.0.grow_to(len)
    }

    fn read(&self, offset: u64, out: &mut [u8]) -> MemoryResult<()> {
        self.0.read(offset, out)
    }

    fn write(&mut self, offset: u64, bytes: &[u8]) -> MemoryResult<()> {
        self.0.write(offset, bytes)?;
        WRITTEN.set(WRITTEN.get() + bytes.len());
        Ok(())
    }
}
