//! Supplied owning I/O seam, separate from the production cache algorithm.
use crate::{Error, Result};
use crate::memory::Memory;
use core::cell::{Cell, RefCell};

pub struct WorkingSet<M: Memory> {
    pub(crate) memory: RefCell<M>,
    active: Cell<bool>,
    writable: Cell<bool>,
}
impl<M: Memory> WorkingSet<M> {
    pub(crate) fn new(memory: M, active: bool, writable: bool) -> Self {
        Self { memory: RefCell::new(memory), active: Cell::new(active),
            writable: Cell::new(writable) }
    }
    pub(crate) fn active(&self) -> bool { self.active.get() }
    pub(crate) fn writable(&self) -> bool { self.writable.get() }
    pub(crate) fn segment_bytes(&self) -> usize { 512 }
    pub(crate) fn len(&self) -> u64 { self.memory.borrow().len() }
    pub(crate) fn read(&self, at: u64, bytes: &mut [u8]) -> Result<()> {
        self.memory.borrow().read(at, bytes)
    }
    pub(crate) fn write(&mut self, at: u64, bytes: &[u8]) -> Result<()> {
        if self.active() && !self.writable() {
            return Err(Error::InvalidInput("read-only supplied byte provider"));
        }
        self.memory.get_mut().write(at, bytes)
    }
    pub(crate) fn grow(&mut self, end:u64) {
        if let Err(error)=self.memory.get_mut().grow_to(end) {self.abort(error);}
    }
    pub(crate) fn discard(&self) {
        self.active.set(false);
        self.writable.set(false);
    }
    pub(crate) fn abort(&self, error: Error) -> ! { std::panic::panic_any(error) }
}
