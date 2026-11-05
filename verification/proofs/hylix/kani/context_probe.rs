use super::*;
use crate::Block;
use core::cell::Cell;

struct TraceStorage { bytes: [u8; 16], events: Cell<u64> }
impl TraceStorage {
    fn event(&self, n: u64) { self.events.set((self.events.get() << 4) | n); }
}
impl Storage for TraceStorage {
    fn frame_begin(&self, writable: bool) -> Result<()> { self.event(if writable { 1 } else { 6 }); Ok(()) }
    fn frame_finish(&mut self) -> Result<()> { self.event(3); Ok(()) }
    fn frame_discard(&self) { self.event(5); }
    fn allocate(&mut self, _: u64) -> Result<Block> { Err(Error::Bounds) }
    fn deallocate(&mut self, _: Block) -> Result<()> { Err(Error::Bounds) }
    fn resize(&mut self, _: Block, _: u64) -> Result<Block> { Err(Error::Bounds) }
    fn len(&self, _: Block) -> Result<u64> { Ok(16) }
    fn read(&self, _: Block, at: u64, out: &mut [u8]) -> Result<()> {
        let start = usize::try_from(at).map_err(|_| Error::Bounds)?;
        let end = start.checked_add(out.len()).ok_or(Error::Bounds)?;
        out.copy_from_slice(self.bytes.get(start..end).ok_or(Error::Bounds)?);
        self.event(4); Ok(())
    }
    fn write(&mut self, _: Block, at: u64, bytes: &[u8]) -> Result<()> {
        let start = usize::try_from(at).map_err(|_| Error::Bounds)?;
        let end = start.checked_add(bytes.len()).ok_or(Error::Bounds)?;
        self.bytes.get_mut(start..end).ok_or(Error::Bounds)?.copy_from_slice(bytes);
        self.event(2); Ok(())
    }
}

#[kani::proof]
#[kani::unwind(20)]
fn actual_context_frontend_probe() {
    let mut storage = TraceStorage { bytes: [0; 16], events: Cell::new(0) };
    using(&mut storage, || {
        with_storage(|s| s.write(Block::NULL, 0, &[17]))?;
        Ok(())
    }).unwrap();
    assert!(storage.bytes[0] == 17 && storage.events.get() == 0x123);
}
