//! Test-only address bias. This puts the complete Store image above 3 GiB
//! without materializing the unused prefix. Relative Store addresses stay small.
use cdk_rsx_platform::RetainedMemory;
use cdk_rsx_store::{
    Result, StoreId,
    memory::{Memory, RetainedRegion, RetainedRegionMut},
};
pub struct Shifted {
    pub memory: RetainedMemory,
    pub base: u64,
}
impl Memory for Shifted {
    fn fresh_store_id(&self) -> Result<StoreId> {
        self.memory.fresh_store_id()
    }
    fn expected_store_id(&self) -> Option<StoreId> {
        self.memory.expected_store_id()
    }
    fn abort(&self, e: cdk_rsx_store::Error) -> ! {
        self.memory.abort(e)
    }
    fn len(&self) -> u64 {
        self.memory.len() - self.base
    }
    fn grow_to(&mut self, len: u64) -> Result<()> {
        self.memory.grow_to(self.base.checked_add(len).unwrap())
    }
    fn read(&self, o: u64, b: &mut [u8]) -> Result<()> {
        self.memory.read(self.base.checked_add(o).unwrap(), b)
    }
    fn write(&mut self, o: u64, b: &[u8]) -> Result<()> {
        self.memory.write(self.base.checked_add(o).unwrap(), b)
    }
    fn with_bytes<T>(
        &self,
        o: u64,
        n: usize,
        s: &mut Vec<u8>,
        f: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        self.memory
            .with_bytes(self.base.checked_add(o).unwrap(), n, s, f)
    }
    fn with_retained_bytes<T>(
        &self,
        o: u64,
        n: usize,
        f: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        self.memory
            .with_retained_bytes(self.base.checked_add(o).unwrap(), n, f)
    }
    fn with_retained_bytes_mut<T>(
        &mut self,
        o: u64,
        n: usize,
        f: impl FnOnce(&mut [u8]) -> Result<T>,
    ) -> Result<T> {
        self.memory
            .with_retained_bytes_mut(self.base.checked_add(o).unwrap(), n, f)
    }
    fn with_retained_pair<T>(
        &mut self,
        a: (u64, usize),
        b: (u64, usize),
        f: impl FnOnce(&[u8], &mut [u8]) -> Result<T>,
    ) -> Result<T> {
        self.memory.with_retained_pair(
            (self.base.checked_add(a.0).unwrap(), a.1),
            (self.base.checked_add(b.0).unwrap(), b.1),
            f,
        )
    }
    fn with_retained_region<T>(
        &self,
        f: impl FnOnce(RetainedRegion<'_>) -> Result<T>,
    ) -> Result<T> {
        self.memory.with_retained_region(|r| {
            // SAFETY: a checked suffix of the same uniquely owned backing object;
            // the callback lifetime excludes mutation/growth and cannot escape.
            let suffix = unsafe {
                RetainedRegion::from_raw_parts(
                    r.as_ptr().wrapping_add(self.base as usize),
                    r.len() as u64 - self.base,
                )?
            };
            f(suffix)
        })
    }
    fn with_retained_region_mut<T>(
        &mut self,
        f: impl FnOnce(RetainedRegionMut<'_>) -> Result<T>,
    ) -> Result<T> {
        let base = self.base;
        self.memory.with_retained_region_mut(|mut r| {
            // SAFETY: the exclusive loan is reborrowed only for this suffix.
            let suffix = unsafe {
                RetainedRegionMut::from_raw_parts(
                    r.as_mut_ptr().wrapping_add(base as usize),
                    r.len() as u64 - base,
                )?
            };
            f(suffix)
        })
    }
}
