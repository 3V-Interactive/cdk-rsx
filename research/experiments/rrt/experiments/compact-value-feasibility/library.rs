#![feature(generic_const_exprs, specialization)]
#![allow(incomplete_features)]
//! Compiler-only experiment. No persistence or ownership implementation.
use std::marker::PhantomData;

pub trait Native: 'static {
    type Slot: Copy;
}
impl Native for u64 { type Slot = Self; }
impl<const N: usize> Native for [u8; N] { type Slot = Self; }
impl<const N: usize> Native for [u64; N] { type Slot = Self; }
impl Native for () { type Slot = Self; }

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellHandle { pub image: [u8; 16], pub slot: u64, pub serial: u64 }

const fn selected_bytes<T: Native, const LIMIT: usize>() -> usize {
    if size_of::<T::Slot>() <= LIMIT { size_of::<T::Slot>() } else { size_of::<CellHandle>() }
}

trait Buffer: Copy {
    fn zeroed() -> Self;
    fn as_ptr(&self) -> *const u8;
    fn as_mut_ptr(&mut self) -> *mut u8;
}
impl<const N: usize> Buffer for [u8; N] {
    fn zeroed() -> Self { [0; N] }
    fn as_ptr(&self) -> *const u8 { self.as_slice().as_ptr() }
    fn as_mut_ptr(&mut self) -> *mut u8 { self.as_mut_slice().as_mut_ptr() }
}
trait Storage<T: Native, const LIMIT: usize> { type Bytes: Buffer; }
impl<T: Native, const LIMIT: usize> Storage<T, LIMIT> for () {
    default type Bytes = [u8; size_of::<CellHandle>()];
}
impl<T: Native, const LIMIT: usize> Storage<T, LIMIT> for ()
where [(); selected_bytes::<T, LIMIT>()]: {
    type Bytes = [u8; selected_bytes::<T, LIMIT>()];
}

pub struct Compact<T: Native, const LIMIT: usize> {
    bytes: <() as Storage<T, LIMIT>>::Bytes,
    marker: PhantomData<fn() -> T>,
}
impl<T: Native, const LIMIT: usize> Copy for Compact<T, LIMIT> {}
impl<T: Native, const LIMIT: usize> Clone for Compact<T, LIMIT> { fn clone(&self) -> Self { *self } }
impl<T: Native, const LIMIT: usize> Compact<T, LIMIT> {
    pub const IS_INLINE: bool = size_of::<T::Slot>() <= LIMIT;
    pub fn from_inline(slot: T::Slot) -> Self {
        assert!(Self::IS_INLINE);
        let mut result = Self { bytes: Buffer::zeroed(), marker: PhantomData };
        assert_eq!(size_of_val(&result.bytes), size_of::<T::Slot>());
        // Compiler-only copied slot stand-in. Real Retained slots use their
        // existing write method to avoid copying uninitialized padding.
        unsafe { result.bytes.as_mut_ptr().cast::<T::Slot>().write_unaligned(slot); }
        result
    }
    pub fn inline(self) -> T::Slot {
        assert!(Self::IS_INLINE);
        unsafe { self.bytes.as_ptr().cast::<T::Slot>().read_unaligned() }
    }
    pub fn from_cell(cell: CellHandle) -> Self {
        assert!(!Self::IS_INLINE);
        let mut result = Self { bytes: Buffer::zeroed(), marker: PhantomData };
        assert_eq!(size_of_val(&result.bytes), size_of::<CellHandle>());
        unsafe { result.bytes.as_mut_ptr().cast::<CellHandle>().write_unaligned(cell); }
        result
    }
    pub fn cell(self) -> CellHandle {
        assert!(!Self::IS_INLINE);
        unsafe { self.bytes.as_ptr().cast::<CellHandle>().read_unaligned() }
    }
}

pub struct GenericHead<T: Native> { pub payload: Compact<T, 384>, pub counter: u64 }
pub fn generic_roundtrip<T: Native, const N: usize>(value: Compact<T, N>) -> Compact<T, N> { value }
pub fn generic_head_size<T: Native>() -> usize { size_of::<GenericHead<T>>() }
