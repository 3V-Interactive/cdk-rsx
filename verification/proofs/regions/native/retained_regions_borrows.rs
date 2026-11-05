#![allow(dead_code, unexpected_cfgs)]
mod memory;
use memory::{Memory, MemoryError as Error, MemoryResult as Result, RetainedRegionMut};

struct Image { bytes: [u8; 32] }
// SAFETY: the fixture exclusively owns its initialized array and lends only
// actual in-bounds references. It supplies a typechecking/runtime context for
// the complete actual Memory trait, not a claimed production provider proof.
unsafe impl Memory for Image {
    fn len(&self) -> u64 { 32 }
    fn grow_to(&mut self, bytes: u64) -> Result<()> {
        if bytes <= 32 { Ok(()) } else { Err(Error::Capacity) }
    }
    fn read(&self, offset: u64, out: &mut [u8]) -> Result<()> {
        self.with_retained_bytes(offset, out.len(), |bytes| { out.copy_from_slice(bytes); Ok(()) })
    }
    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {
        self.with_retained_bytes_mut(offset, bytes.len(), |out| { out.copy_from_slice(bytes); Ok(()) })
    }
    fn with_retained_bytes<T>(&self, offset: u64, length: usize,
        f: impl FnOnce(&[u8]) -> Result<T>) -> Result<T> {
        let start = usize::try_from(offset).map_err(|_| Error::Bounds)?;
        let end = start.checked_add(length).ok_or(Error::Overflow)?;
        f(self.bytes.get(start..end).ok_or(Error::Bounds)?)
    }
    fn with_retained_bytes_mut<T>(&mut self, offset: u64, length: usize,
        f: impl FnOnce(&mut [u8]) -> Result<T>) -> Result<T> {
        let start = usize::try_from(offset).map_err(|_| Error::Bounds)?;
        let end = start.checked_add(length).ok_or(Error::Overflow)?;
        f(self.bytes.get_mut(start..end).ok_or(Error::Bounds)?)
    }
}

#[cfg(case_positive)]
fn main() {
    let mut image = Image { bytes: [0xa5; 32] };
    assert_eq!(image.with_retained_region(|region| Ok(region[8])).unwrap(), 0xa5);
    image.with_retained_region_mut(|mut region| {
        region[8..12].copy_from_slice(&[1, 2, 3, 4]);
        Ok(())
    }).unwrap();
    image.with_retained_region(|region| {
        assert_eq!(&region[8..12], &[1, 2, 3, 4]);
        assert_eq!(region[7], 0xa5);
        assert_eq!(region[12], 0xa5);
        Ok(())
    }).unwrap();
    println!("retained_regions_borrow_context_ok");
}

#[cfg(case_escape)]
fn main() {
    let image = Image { bytes: [0; 32] };
    let escaped = image.with_retained_region(|region| Ok(region)).unwrap();
    println!("{}", escaped.len());
}

#[cfg(case_shared)]
fn main() {
    let mut bytes = [0; 32];
    let mut cap = RetainedRegionMut::from_slice(&mut bytes);
    let read = cap.as_region();
    cap[0] = 1;
    assert_eq!(read[0], 0);
}

#[cfg(case_overlap)]
fn main() {
    let mut bytes = [0; 32];
    let mut cap = RetainedRegionMut::from_slice(&mut bytes);
    let first = cap.get_mut(0..16).unwrap();
    let second = cap.get_mut(8..24).unwrap();
    first[0] = second[0];
}
