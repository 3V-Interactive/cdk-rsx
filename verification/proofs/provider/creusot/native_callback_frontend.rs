//! Actual callback receiver/type frontend probe; not a physical capability axiom.
use super::*;
use creusot_std::prelude::*;

impl VecMemory {
    #[erasure(<VecMemory as Memory>::with_retained_region)]
    #[requires(forall<region: RetainedRegion> f.precondition((region,)))]
    #[ensures(exists<region: RetainedRegion> f.postcondition_once((region,), result))]
    fn frontend_callback_probe<T>(
        &self,
        f: impl FnOnce(RetainedRegion<'_>) -> Result<T>,
    ) -> Result<T> {
        if !self.sparse {
            return f(RetainedRegion::from_slice(&self.bytes));
        }
        let bounds = self.bounds();
        // SAFETY: this is the original SDK call, checked by strict erasure.
        f(unsafe {
            RetainedRegion::from_raw_parts_with_bounds(self.bytes.as_ptr(), self.len(), &bounds)?
        })
    }

    #[erasure(<VecMemory as Memory>::with_retained_region_mut)]
    #[requires(forall<region: RetainedRegionMut> f.precondition((region,)))]
    #[ensures(exists<region: RetainedRegionMut> f.postcondition_once((region,), result))]
    fn frontend_callback_mut_probe<T>(
        &mut self,
        f: impl FnOnce(RetainedRegionMut<'_>) -> Result<T>,
    ) -> Result<T> {
        if !self.sparse {
            return f(RetainedRegionMut::from_slice(&mut self.bytes));
        }
        let bounds = self.bounds();
        let len = self.len();
        f(unsafe {
            RetainedRegionMut::from_raw_parts_with_bounds(self.bytes.as_mut_ptr(), len, &bounds)?
        })
    }
}

pub fn concrete_closure_probe() {
    let mut image = VecMemory { bytes: creusot_std::vec![7u8; 65536], sparse: true };
    let read = image.frontend_callback_probe(|_region| Ok(17usize));
    assert!(read == Ok(17usize));
    let write = image.frontend_callback_mut_probe(|_region| Ok(23usize));
    assert!(write == Ok(23usize));
}
