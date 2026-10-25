#![feature(associated_type_defaults)]
//! Compiler/type-layout proof only. No Store, persistence or ownership protocol.
use core::marker::PhantomData;

pub trait Buffer: Copy + 'static {
    fn zeroed() -> Self;
    fn pointer(&self) -> *const u8;
    fn pointer_mut(&mut self) -> *mut u8;
}
#[derive(Clone, Copy)]
pub struct Bytes<const N: usize>([u8; N]);
impl<const N: usize> Buffer for Bytes<N> {
    fn zeroed() -> Self { Self([0; N]) }
    fn pointer(&self) -> *const u8 { self.0.as_ptr() }
    fn pointer_mut(&mut self) -> *mut u8 { self.0.as_mut_ptr() }
}
#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct Fixed([u8; 384]);
impl Buffer for Fixed {
    fn zeroed() -> Self { Self([0; 384]) }
    fn pointer(&self) -> *const u8 { self.0.as_ptr() }
    fn pointer_mut(&mut self) -> *mut u8 { self.0.as_mut_ptr() }
}

// Deliberately only a compiler stand-in for real Retained.
pub unsafe trait Retained: Copy + 'static {
    type ValueBuffer: Buffer = Fixed;
}
pub trait Native: 'static { type Slot: Retained; }
impl<T: Retained> Native for T { type Slot = T; }
unsafe impl Retained for u64 { type ValueBuffer = Bytes<8>; }
unsafe impl Retained for u32 { type ValueBuffer = Bytes<4>; }
unsafe impl Retained for () { type ValueBuffer = Bytes<0>; }
// Conservative generic implementation; no const expression involving T or N.
unsafe impl<T: Retained, const N: usize> Retained for [T; N] {}

pub const fn selected_bytes(bytes: usize) -> usize {
    if bytes <= 384 { bytes } else { 32 }
}

pub struct ValueSlot<T: Native> {
    buffer: <T::Slot as Retained>::ValueBuffer,
    marker: PhantomData<fn() -> T>,
}
impl<T: Native> Copy for ValueSlot<T> {}
impl<T: Native> Clone for ValueSlot<T> { fn clone(&self) -> Self { *self } }
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellImage { pub store: [u8; 16], pub slot: u64, pub serial: u64 }
impl<T: Native> ValueSlot<T> {
    pub fn inline(value: T::Slot) -> Self {
        assert!(size_of::<T::Slot>() <= 384);
        assert!(size_of::<<T::Slot as Retained>::ValueBuffer>() >= size_of::<T::Slot>());
        let mut result = Self { buffer: Buffer::zeroed(), marker: PhantomData };
        // Compiler-only roundtrip, not Retained writing or persistence proof.
        unsafe { result.buffer.pointer_mut().cast::<T::Slot>().write_unaligned(value); }
        result
    }
    pub fn read_inline(self) -> T::Slot {
        assert!(size_of::<T::Slot>() <= 384);
        unsafe { self.buffer.pointer().cast::<T::Slot>().read_unaligned() }
    }
    pub fn cell(value: CellImage) -> Self {
        assert!(size_of::<T::Slot>() > 384);
        assert!(size_of::<<T::Slot as Retained>::ValueBuffer>() >= size_of::<CellImage>());
        let mut result = Self { buffer: Buffer::zeroed(), marker: PhantomData };
        unsafe { result.buffer.pointer_mut().cast::<CellImage>().write_unaligned(value); }
        result
    }
    pub fn read_cell(self) -> CellImage {
        assert!(size_of::<T::Slot>() > 384);
        unsafe { self.buffer.pointer().cast::<CellImage>().read_unaligned() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MediumSlot(pub [u64; 38]);
unsafe impl Retained for MediumSlot {
    type ValueBuffer = Bytes<{ selected_bytes(size_of::<MediumSlot>()) }>;
}
// Non-Copy application type; a concrete Native derive would emit this slot.
pub struct Medium(pub String);
impl Native for Medium { type Slot = MediumSlot; }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaximumSlot(pub [u8; 1_048_512]);
unsafe impl Retained for MaximumSlot {
    type ValueBuffer = Bytes<{ selected_bytes(size_of::<MaximumSlot>()) }>;
}
pub struct Maximum;
impl Native for Maximum { type Slot = MaximumSlot; }

#[repr(C, align(524288))]
#[derive(Clone, Copy)]
pub struct OverAlignedSlot(pub u8);
unsafe impl Retained for OverAlignedSlot {
    type ValueBuffer = Bytes<{ selected_bytes(size_of::<OverAlignedSlot>()) }>;
}
pub struct OverAligned;
impl Native for OverAligned { type Slot = OverAlignedSlot; }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericSlot<T: Retained> { pub counter: u64, pub value: T }
unsafe impl<T: Retained> Retained for GenericSlot<T> {}
pub struct Generic<T: Retained>(pub T);
impl<T: Retained> Native for Generic<T> { type Slot = GenericSlot<T>; }

#[repr(C)]
pub struct Cell<T: Native> { pub image: CellImage, marker: PhantomData<fn() -> T> }
impl<T: Native> Copy for Cell<T> {}
impl<T: Native> Clone for Cell<T> { fn clone(&self) -> Self { *self } }
unsafe impl<T: Native> Retained for Cell<T> { type ValueBuffer = Bytes<32>; }
impl<T: Native> Cell<T> {
    pub fn new(image: CellImage) -> Self { Self { image, marker: PhantomData } }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecursiveSlot { pub next: Cell<Recursive> }
unsafe impl Retained for RecursiveSlot {
    type ValueBuffer = Bytes<{ selected_bytes(size_of::<RecursiveSlot>()) }>;
}
pub struct Recursive;
impl Native for Recursive { type Slot = RecursiveSlot; }

#[repr(C)]
pub struct Head<D: Native, E: Native> {
    pub data: ValueSlot<D>,
    pub error: ValueSlot<E>,
    pub counter: u64,
}
pub fn generic_roundtrip<T: Native>(value: ValueSlot<T>) -> ValueSlot<T> { value }
pub fn generic_head_size<D: Native, E: Native>() -> usize { size_of::<Head<D, E>>() }
