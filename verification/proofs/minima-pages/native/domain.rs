use cdk_rsx_platform::memory::{Memory, MemoryError, MemoryResult, VecMemory};
use std::{cell::Cell, rc::Rc};

#[derive(Default)]
pub struct Observer {
    pub drops: Cell<usize>,
    pub reads: Cell<usize>,
    pub writes: Cell<usize>,
    pub grows: Cell<usize>,
}
// No Clone/Copy: only this value owns the byte image. The observer owns no bytes.
pub struct Domain {
    bytes: VecMemory,
    pub observer: Rc<Observer>,
}
impl Domain {
    pub fn new(observer: Rc<Observer>) -> Self { Self { bytes: VecMemory::new(), observer } }
}
impl Drop for Domain {
    fn drop(&mut self) { self.observer.drops.set(self.observer.drops.get() + 1); }
}
// SAFETY: exactly one VecMemory owns these bytes. Observer aliases only counters.
unsafe impl Memory for Domain {
    fn len(&self) -> u64 { self.bytes.len() }
    fn grow_to(&mut self, bytes: u64) -> MemoryResult<()> {
        self.observer.grows.set(self.observer.grows.get() + 1);
        self.bytes.grow_to(bytes)
    }
    fn read(&self, at: u64, out: &mut [u8]) -> MemoryResult<()> {
        self.observer.reads.set(self.observer.reads.get() + 1);
        self.bytes.read(at, out)
    }
    fn write(&mut self, at: u64, bytes: &[u8]) -> MemoryResult<()> {
        self.observer.writes.set(self.observer.writes.get() + 1);
        self.bytes.write(at, bytes)
    }
    fn abort(&self, error: MemoryError) -> ! { self.bytes.abort(error) }
}
