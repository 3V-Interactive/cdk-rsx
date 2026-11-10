//! Experimental native fixed-record views with stable offset identities.
//!
//! This is an explicit native-layout authoring proof alongside the codec adapter.
//! Root catalogs must freeze each application's complete native record contract
//! (physical field offsets, target endianness and meanings) before deployment.
use crate::{Arena, Block, Error, Result, Storage};
use cdk_rsx_platform::memory::Memory;
use core::{
    marker::PhantomData,
    mem::{align_of, size_of},
};

/// Pointer-free, padding-free, immutable-layout native record certificate.
///
/// # Safety
/// Every bit pattern must be valid, every byte initialized, and the complete
/// representation must contain no heap/code/reference pointers or owning Rust
/// containers. Copy alone is insufficient. Only integer fields, arrays and
/// similarly certified stable offset carriers belong in this representation.
/// Declared version contracts must freeze field offsets, size and endianness.
/// No Drop or hidden ownership operation may be required on byte copying.
pub unsafe trait Plain: Copy + 'static {}
macro_rules! plain { ($($t:ty),*) => { $(unsafe impl Plain for $t {})* }; }
plain!(u8, u16, u32, u64, i8, i16, i32, i64);
// SAFETY: arrays concatenate identical padding-free valid representations.
unsafe impl<T: Plain, const N: usize> Plain for [T; N] {}

/// Nonowning typed stable identity; it never stores a native address.
#[derive(Debug)]
pub struct Offset<T: Plain> {
    block: Block,
    marker: PhantomData<fn() -> T>,
}
impl<T: Plain> Copy for Offset<T> {}
impl<T: Plain> Clone for Offset<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T: Plain> Offset<T> {
    pub fn block(self) -> Block {
        self.block
    }
}
impl<M: Memory> Arena<M> {
    fn plain_geometry<T: Plain>(&self) -> Result<()> {
        if !self.working_active() {
            return Err(Error::InvalidInput("plain view requires active frame"));
        }
        if size_of::<T>() == 0
            || align_of::<T>() > align_of::<u64>()
            || (size_of::<T>() + 16).next_power_of_two() > self.segment_bytes()
        {
            return Err(Error::InvalidInput("plain record geometry"));
        }
        Ok(())
    }
    pub fn new_plain<T: Plain>(&mut self, value: T) -> Result<Offset<T>> {
        self.plain_geometry::<T>()?;
        let block = self.allocate(size_of::<T>() as u64)?;
        let offset = Offset {
            block,
            marker: PhantomData,
        };
        self.write_plain(offset, |record| *record = value)?;
        Ok(offset)
    }
    pub fn read_plain<T: Plain, R>(&self, offset: Offset<T>, f: impl FnOnce(&T) -> R) -> Result<R> {
        self.plain_geometry::<T>()?;
        self.visit_plain(offset.block, size_of::<T>(), |bytes| {
            if !(bytes.as_ptr() as usize).is_multiple_of(align_of::<T>()) {
                return Err(Error::Corrupt("plain record alignment"));
            }
            // SAFETY: Plain certifies every initialized bit pattern; the
            // checked allocation and pinned view outlive this callback only.
            Ok(f(unsafe { &*bytes.as_ptr().cast::<T>() }))
        })
    }
    pub fn write_plain<T: Plain, R>(
        &mut self,
        offset: Offset<T>,
        f: impl FnOnce(&mut T) -> R,
    ) -> Result<R> {
        self.plain_geometry::<T>()?;
        self.edit_plain(offset.block, size_of::<T>(), |bytes| {
            if !(bytes.as_ptr() as usize).is_multiple_of(align_of::<T>()) {
                return Err(Error::Corrupt("plain record alignment"));
            }
            // SAFETY: the same certificate, with the arena's exclusive borrow.
            Ok(f(unsafe { &mut *bytes.as_mut_ptr().cast::<T>() }))
        })
    }
}

/// An exclusive typed working capability. Its arena cannot be replaced, moved
/// or reopened while native references are lent. Persistent outputs are offsets.
pub struct Frame<'a, M: Memory> {
    arena: &'a mut Arena<M>,
}
impl<M: Memory> Frame<'_, M> {
    pub fn new<T: Plain>(&mut self, value: T) -> Result<Offset<T>> {
        self.arena.new_plain(value)
    }
    pub fn read<T: Plain, R>(&self, offset: Offset<T>, f: impl FnOnce(&T) -> R) -> Result<R> {
        self.arena.read_plain(offset, f)
    }
    pub fn write<T: Plain, R>(
        &mut self,
        offset: Offset<T>,
        f: impl FnOnce(&mut T) -> R,
    ) -> Result<R> {
        self.arena.write_plain(offset, f)
    }
    pub fn retire<T: Plain>(&mut self, offset: Offset<T>) -> Result<()> {
        self.arena.deallocate(offset.block)
    }
}
struct Discard<M: Memory> {
    arena: *const Arena<M>,
    complete: bool,
}
impl<M: Memory> Drop for Discard<M> {
    fn drop(&mut self) {
        // SAFETY: the outer exclusive arena borrow outlives this guard. Frame
        // exposes no way to move/replace it; all callback views have ended.
        if !self.complete {
            unsafe {
                (&*self.arena).frame_discard();
            }
        }
    }
}
impl<M: Memory> Arena<M> {
    pub fn plain_frame<R>(&mut self, f: impl FnOnce(&mut Frame<'_, M>) -> Result<R>) -> Result<R> {
        self.frame_begin(true)?;
        let mut discard = Discard {
            arena: self as *const Self,
            complete: false,
        };
        let result = f(&mut Frame { arena: self });
        self.frame_finish()?;
        discard.complete = true;
        result
    }
}
