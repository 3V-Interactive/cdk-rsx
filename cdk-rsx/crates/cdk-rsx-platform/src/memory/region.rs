//! Borrowed retained address spaces without a whole-arena Rust slice.
use super::{Error, Result};
use core::{
    marker::PhantomData,
    ops::{Index, IndexMut, Range, RangeTo},
};

/// Authority for initialized Store-owned windows in a sparse physical image.
///
/// # Safety
/// A successful check must grant readable initialized bytes for the complete
/// range, pinned until the region loan ends. The mutable region additionally
/// requires exclusive payload authority. Checking must not allocate, reenter or
/// retain a reference to ownership controls that another domain can update.
pub unsafe trait RetainedBounds {
    fn contains(&self, range: Range<usize>) -> bool;
}

/// Immutable retained backing. `len` is an address bound, not a promise that
/// holes belong to Store. Every safe window checks its ownership before forming
/// a reference. No reference covers the complete address extent.
///
/// A region cannot escape its memory callback:
/// ```compile_fail
/// use cdk_rsx_platform::memory::{Memory, VecMemory};
/// let memory = VecMemory::new();
/// let escaped = memory.with_retained_region(|region| Ok(region)).unwrap();
/// println!("{}", escaped.len());
/// ```
#[derive(Clone, Copy)]
pub struct RetainedRegion<'a> {
    pointer: *const u8,
    extent: usize,
    bounds: Option<&'a dyn RetainedBounds>,
    marker: PhantomData<&'a [u8]>,
}
impl<'a> RetainedRegion<'a> {
    pub fn from_slice(bytes: &'a [u8]) -> Self {
        Self {
            pointer: bytes.as_ptr(),
            extent: bytes.len(),
            bounds: None,
            marker: PhantomData,
        }
    }
    /// # Safety
    /// The extent is initialized readable memory owned for `'a`, with no writes,
    /// release or growth during this borrow. The pointer must retain provenance
    /// for the entire claimed backing object, and every subsequently lent range
    /// must lie in that same object. Merely adjacent separate allocations do not
    /// satisfy this contract. The object may exceed the maximum length of one
    /// Rust slice; a bounded subrange never does.
    pub unsafe fn from_raw_parts(pointer: *const u8, extent: u64) -> Result<Self> {
        if pointer.is_null() || !address_extent(pointer.addr() as u64, extent, usize::MAX as u64) {
            return Err(Error::Bounds);
        }
        Ok(Self {
            pointer,
            extent: extent as usize,
            bounds: None,
            marker: PhantomData,
        })
    }
    /// Construct an address-space capability with independently owned windows.
    ///
    /// # Safety
    /// The origin has provenance for each admitted window and cannot wrap at
    /// `extent`. Only ranges accepted by `bounds` are claimed initialized and
    /// readable for `'a`; holes need not be owned. Those windows remain pinned
    /// and immutable for this loan. Disjoint owners may mutate their own bytes
    /// or grow the physical Wasm image without invalidating Store addresses.
    pub unsafe fn from_raw_parts_with_bounds(
        pointer: *const u8,
        extent: u64,
        bounds: &'a dyn RetainedBounds,
    ) -> Result<Self> {
        if pointer.is_null() || !address_extent(pointer.addr() as u64, extent, usize::MAX as u64) {
            return Err(Error::Bounds);
        }
        Ok(Self {
            pointer,
            extent: extent as usize,
            bounds: Some(bounds),
            marker: PhantomData,
        })
    }
    #[inline]
    pub fn len(&self) -> usize {
        self.extent
    }
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.extent == 0
    }
    #[inline]
    pub fn as_ptr(&self) -> *const u8 {
        self.pointer
    }
    #[inline]
    pub fn get(&self, range: Range<usize>) -> Option<&[u8]> {
        let len = range.end.checked_sub(range.start)?;
        if range.end > self.extent
            || len > isize::MAX as usize
            || self
                .bounds
                .is_some_and(|bounds| !bounds.contains(range.clone()))
        {
            return None;
        }
        // SAFETY: this admitted window is readable; range is bounded and its
        // final address cannot wrap. wrapping_add permits offsets above isizeMAX
        // without constructing an oversized Rust slice.
        Some(unsafe { core::slice::from_raw_parts(self.pointer.wrapping_add(range.start), len) })
    }
}
impl Index<Range<usize>> for RetainedRegion<'_> {
    type Output = [u8];
    #[inline]
    fn index(&self, r: Range<usize>) -> &[u8] {
        self.get(r).expect("retained window bounds")
    }
}
impl Index<RangeTo<usize>> for RetainedRegion<'_> {
    type Output = [u8];
    #[inline]
    fn index(&self, r: RangeTo<usize>) -> &[u8] {
        &self[0..r.end]
    }
}

/// Exclusive counterpart. A readable reborrow cannot outlive this exclusive
/// capability, and no Copy/Deref conversion can leak its original lifetime.
///
/// A readable loan prevents mutation while it remains in use:
/// ```compile_fail
/// use cdk_rsx_platform::memory::RetainedRegionMut;
/// let mut bytes = [0u8; 32];
/// let mut region = RetainedRegionMut::from_slice(&mut bytes);
/// let read = region.as_region();
/// region[0] = 1;
/// assert_eq!(read[0], 0);
/// ```
/// Mutable windows cannot overlap through repeated safe loans:
/// ```compile_fail
/// use cdk_rsx_platform::memory::RetainedRegionMut;
/// let mut bytes = [0u8; 32];
/// let mut region = RetainedRegionMut::from_slice(&mut bytes);
/// let first = region.get_mut(0..16).unwrap();
/// let second = region.get_mut(8..24).unwrap();
/// first[0] = second[0];
/// ```
pub struct RetainedRegionMut<'a> {
    region: RetainedRegion<'a>,
    marker: PhantomData<&'a mut [u8]>,
}
impl<'a> RetainedRegionMut<'a> {
    pub fn from_slice(bytes: &'a mut [u8]) -> Self {
        Self {
            region: RetainedRegion {
                pointer: bytes.as_mut_ptr(),
                extent: bytes.len(),
                bounds: None,
                marker: PhantomData,
            },
            marker: PhantomData,
        }
    }
    /// # Safety
    /// The extent is exclusively owned initialized writable memory for `'a`.
    /// No growth, disposal or overlapping capability may occur during the loan.
    /// The pointer has provenance for the complete backing object as required
    /// by [`RetainedRegion::from_raw_parts`]; separate adjacent allocations do
    /// not qualify.
    pub unsafe fn from_raw_parts(pointer: *mut u8, extent: u64) -> Result<Self> {
        // SAFETY: exclusive readable/writable ownership is supplied by caller.
        Ok(Self {
            region: unsafe { RetainedRegion::from_raw_parts(pointer, extent)? },
            marker: PhantomData,
        })
    }
    /// # Safety
    /// The sparse ownership contract of
    /// [`RetainedRegion::from_raw_parts_with_bounds`] applies, with exclusive
    /// writable authority over accepted windows. Disjoint domains may remain
    /// live; no overlapping Store capability may mutate the lent windows.
    pub unsafe fn from_raw_parts_with_bounds(
        pointer: *mut u8,
        extent: u64,
        bounds: &'a dyn RetainedBounds,
    ) -> Result<Self> {
        Ok(Self {
            region: unsafe { RetainedRegion::from_raw_parts_with_bounds(pointer, extent, bounds)? },
            marker: PhantomData,
        })
    }
    #[inline]
    pub fn as_region(&self) -> RetainedRegion<'_> {
        RetainedRegion {
            pointer: self.region.pointer,
            extent: self.region.extent,
            bounds: self.region.bounds,
            marker: PhantomData,
        }
    }
    #[inline]
    pub fn len(&self) -> usize {
        self.region.len()
    }
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.region.is_empty()
    }
    #[inline]
    pub fn as_ptr(&self) -> *const u8 {
        self.region.pointer
    }
    #[inline]
    pub fn as_mut_ptr(&mut self) -> *mut u8 {
        self.region.pointer.cast_mut()
    }
    #[inline]
    pub fn get(&self, r: Range<usize>) -> Option<&[u8]> {
        self.region.get(r)
    }
    #[inline]
    pub fn get_mut(&mut self, r: Range<usize>) -> Option<&mut [u8]> {
        let len = r.end.checked_sub(r.start)?;
        if r.end > self.region.extent
            || len > isize::MAX as usize
            || self
                .region
                .bounds
                .is_some_and(|bounds| !bounds.contains(r.clone()))
        {
            return None;
        }
        // SAFETY: checked bounded subrange of the exclusive capability.
        Some(unsafe {
            core::slice::from_raw_parts_mut(
                self.region.pointer.cast_mut().wrapping_add(r.start),
                len,
            )
        })
    }
}
impl Index<Range<usize>> for RetainedRegionMut<'_> {
    type Output = [u8];
    #[inline]
    fn index(&self, r: Range<usize>) -> &[u8] {
        self.get(r).expect("retained window bounds")
    }
}
impl IndexMut<Range<usize>> for RetainedRegionMut<'_> {
    #[inline]
    fn index_mut(&mut self, r: Range<usize>) -> &mut [u8] {
        self.get_mut(r).expect("retained window bounds")
    }
}
impl Index<RangeTo<usize>> for RetainedRegionMut<'_> {
    type Output = [u8];
    #[inline]
    fn index(&self, r: RangeTo<usize>) -> &[u8] {
        &self[0..r.end]
    }
}
impl IndexMut<RangeTo<usize>> for RetainedRegionMut<'_> {
    #[inline]
    fn index_mut(&mut self, r: RangeTo<usize>) -> &mut [u8] {
        &mut self[0..r.end]
    }
}

const fn address_extent(base: u64, len: u64, maximum: u64) -> bool {
    match base.checked_add(len) {
        Some(end) => end <= maximum,
        None => false,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn high_address_math_without_invalid_dereference() {
        let max32 = u32::MAX as u64;
        assert!(address_extent(16 << 20, (4u64 << 30) - (17 << 20), max32));
        assert!(address_extent(3 << 30, 1024, max32));
        assert!(!address_extent(3 << 30, 1 << 30, max32));
        assert!(!address_extent(u64::MAX, 1, u64::MAX));
    }
    #[test]
    fn bounded_loans_and_exclusive_reborrow() {
        let mut bytes = [0u8; 32];
        let mut region = RetainedRegionMut::from_slice(&mut bytes);
        region[8..12].copy_from_slice(&[1, 2, 3, 4]);
        assert_eq!(&region.as_region()[8..12], &[1, 2, 3, 4]);
        assert!(region.get_mut(31..33).is_none());
        assert!(region.get_mut(4..3).is_none());
    }

    #[test]
    fn sparse_windows_keep_authority_through_every_safe_projection() {
        struct Bounds;
        // SAFETY: the test owns and pins the entire array; only these disjoint
        // ranges are admitted to the sparse capability.
        unsafe impl RetainedBounds for Bounds {
            fn contains(&self, r: Range<usize>) -> bool {
                r.start <= r.end && (r.end <= 8 || (r.start >= 16 && r.end <= 24))
            }
        }
        let mut bytes = [0u8; 32];
        let mut region = unsafe {
            RetainedRegionMut::from_raw_parts_with_bounds(bytes.as_mut_ptr(), 32, &Bounds)
        }
        .unwrap();
        region[16..20].copy_from_slice(&[1, 2, 3, 4]);
        region[23] = 7;
        assert_eq!(&region.as_region()[16..20], &[1, 2, 3, 4]);
        assert_eq!(region.as_region()[23], 7);
        assert!(region.get(7..17).is_none());
        assert!(region.get_mut(8..9).is_none());
        assert!(region.as_region().get(24..25).is_none());
        assert!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| region.as_region()[8]))
                .is_err()
        );
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| region[8] = 1)).is_err());
        assert!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let _ = &region[..9];
            }))
            .is_err()
        );
        assert!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                region[..9].fill(0);
            }))
            .is_err()
        );
        assert!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(
                || region.as_region()[usize::MAX]
            ))
            .is_err()
        );
    }
}

impl Index<usize> for RetainedRegion<'_> {
    type Output = u8;
    #[inline]
    fn index(&self, i: usize) -> &u8 {
        &self
            .get(i..i.checked_add(1).expect("retained window bounds"))
            .expect("retained window bounds")[0]
    }
}
impl Index<usize> for RetainedRegionMut<'_> {
    type Output = u8;
    #[inline]
    fn index(&self, i: usize) -> &u8 {
        &self.region[i]
    }
}
impl IndexMut<usize> for RetainedRegionMut<'_> {
    #[inline]
    fn index_mut(&mut self, i: usize) -> &mut u8 {
        &mut self
            .get_mut(i..i.checked_add(1).expect("retained window bounds"))
            .expect("retained window bounds")[0]
    }
}
