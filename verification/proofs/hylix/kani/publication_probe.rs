use super::*;
use cdk_rsx_platform::memory::{MemoryError, MemoryResult};

struct Image { bytes: [u8; 1536], writes: usize }
unsafe impl Memory for Image {
    fn len(&self) -> u64 { self.bytes.len() as u64 }
    fn grow_to(&mut self, len: u64) -> MemoryResult<()> {
        if len <= self.len() { Ok(()) } else { Err(MemoryError::Bounds) }
    }
    fn read(&self, at: u64, out: &mut [u8]) -> MemoryResult<()> {
        let start = usize::try_from(at).map_err(|_| MemoryError::Bounds)?;
        let end = start.checked_add(out.len()).ok_or(MemoryError::Bounds)?;
        out.copy_from_slice(self.bytes.get(start..end).ok_or(MemoryError::Bounds)?);
        Ok(())
    }
    fn write(&mut self, at: u64, bytes: &[u8]) -> MemoryResult<()> {
        let start = usize::try_from(at).map_err(|_| MemoryError::Bounds)?;
        let end = start.checked_add(bytes.len()).ok_or(MemoryError::Bounds)?;
        self.bytes.get_mut(start..end).ok_or(MemoryError::Bounds)?.copy_from_slice(bytes);
        self.writes += 1;
        Ok(())
    }
}

#[kani::proof]
#[kani::unwind(20)]
fn actual_working_set_frontend_probe() {
    let mut ws = WorkingSet::new(Image { bytes: [0; 1536], writes: 0 },
        WorkingSetConfig { segment_bytes: 512, max_segments: 1, retain_clean: false }).unwrap();
    ws.begin(true).unwrap();
    ws.write(8, &[17]).unwrap();
    let mut got = [0; 1];
    ws.read(8, &mut got).unwrap();
    assert!(got[0] == 17);
    assert!(ws.memory.borrow().writes == 0);
    ws.finish().unwrap();
    assert!(ws.memory.borrow().bytes[8] == 17 && ws.memory.borrow().writes == 1);
}
