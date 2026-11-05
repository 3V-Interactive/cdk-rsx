use super::*;
use crate::Block;
use core::cell::Cell;

// A conditional Storage contract fixture: one live initialized 16-byte block,
// exact bounded writes/reads, read-only discard, successful begin/finish. It is
// not an Arena allocator or a producer of IC-wide physical stable authority.
struct TraceStorage { bytes: [u8; 16], events: Cell<u64> }
impl TraceStorage {
    fn new(value: u8) -> Self { Self { bytes: [value; 16], events: Cell::new(0) } }
    fn event(&self, n: u64) { self.events.set((self.events.get() << 4) | n); }
}
impl Storage for TraceStorage {
    fn frame_begin(&self, writable: bool) -> Result<()> { self.event(if writable { 1 } else { 6 }); Ok(()) }
    fn frame_finish(&mut self) -> Result<()> { self.event(3); Ok(()) }
    fn frame_discard(&self) { self.event(5); }
    fn allocate(&mut self, _: u64) -> Result<Block> { Err(Error::Bounds) }
    fn deallocate(&mut self, _: Block) -> Result<()> { Err(Error::Bounds) }
    fn resize(&mut self, _: Block, _: u64) -> Result<Block> { Err(Error::Bounds) }
    fn len(&self, block: Block) -> Result<u64> {
        if block == crate::storage::fixture_block() { Ok(16) } else { Err(Error::Bounds) }
    }
    fn read(&self, block: Block, at: u64, out: &mut [u8]) -> Result<()> {
        self.len(block)?;
        let start = usize::try_from(at).map_err(|_| Error::Bounds)?;
        let end = start.checked_add(out.len()).ok_or(Error::Bounds)?;
        out.copy_from_slice(self.bytes.get(start..end).ok_or(Error::Bounds)?);
        self.event(4); Ok(())
    }
    fn write(&mut self, block: Block, at: u64, bytes: &[u8]) -> Result<()> {
        self.len(block)?;
        let start = usize::try_from(at).map_err(|_| Error::Bounds)?;
        let end = start.checked_add(bytes.len()).ok_or(Error::Bounds)?;
        self.bytes.get_mut(start..end).ok_or(Error::Bounds)?.copy_from_slice(bytes);
        self.event(2); Ok(())
    }
}
fn outcome(result: Result<usize>, fail: bool, value: usize) -> bool {
    match result { Ok(n) => !fail && n == value, Err(Error::Bounds) => fail, Err(_) => false }
}
