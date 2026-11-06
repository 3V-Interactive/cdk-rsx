//! Frontend feasibility only. The original check_range callee is uncontracted;
//! this is not a physical callback or alias theorem.
use super::*;
use creusot_std::prelude::*;

impl VecMemory {
    #[erasure(<VecMemory as Memory>::with_retained_bytes)]
    #[requires(forall<bytes: &[u8]> f.precondition((bytes,)))]
    fn direct_read_frontend<T>(
        &self,
        offset: u64,
        len: usize,
        f: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        f(&self.bytes[self.check_range(offset, len)?])
    }

    #[erasure(<VecMemory as Memory>::with_retained_bytes_mut)]
    #[requires(forall<bytes: &mut [u8]> f.precondition((bytes,)))]
    fn direct_mut_frontend<T>(
        &mut self,
        offset: u64,
        len: usize,
        f: impl FnOnce(&mut [u8]) -> Result<T>,
    ) -> Result<T> {
        let range = self.check_range(offset, len)?;
        f(&mut self.bytes[range])
    }
}
