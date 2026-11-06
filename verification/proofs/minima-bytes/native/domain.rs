use cdk_rsx_platform::memory::{Memory, MemoryError, MemoryResult, VecMemory};
use std::{cell::{Cell, RefCell}, rc::Rc};
#[derive(Default)]
pub struct Observer {
    pub drops: Cell<usize>,
    pub fail_write: Cell<Option<usize>>,
    pub grows: Cell<usize>,
    pub writes: RefCell<Vec<(u64, usize)>>,
}
pub struct Domain { bytes: VecMemory, observer: Rc<Observer> }
impl Domain {
    pub fn new(observer: Rc<Observer>) -> Self { Self { bytes: VecMemory::new(), observer } }
    pub fn snapshot(&self, at: u64, len: usize) -> Vec<u8> {
        let mut bytes = vec![0; len]; self.bytes.read(at, &mut bytes).unwrap(); bytes
    }
}
impl Drop for Domain { fn drop(&mut self) { self.observer.drops.set(self.observer.drops.get() + 1); } }
// SAFETY: sole VecMemory byte owner. Observer aliases only counters/trace.
unsafe impl Memory for Domain {
    fn len(&self) -> u64 { self.bytes.len() }
    fn grow_to(&mut self, len: u64) -> MemoryResult<()> {
        self.observer.grows.set(self.observer.grows.get() + 1); self.bytes.grow_to(len)
    }
    fn read(&self, at: u64, out: &mut [u8]) -> MemoryResult<()> { self.bytes.read(at, out) }
    fn write(&mut self, at: u64, bytes: &[u8]) -> MemoryResult<()> {
        if self.observer.fail_write.get() == Some(self.observer.writes.borrow().len()) {
            return Err(MemoryError::Capacity);
        }
        self.bytes.write(at, bytes)?;
        self.observer.writes.borrow_mut().push((at, bytes.len())); Ok(())
    }
    fn abort(&self, error: MemoryError) -> ! { self.bytes.abort(error) }
}
