//! Small codec allocation locality pool backed by the ordinary Rust heap.
//!
//! Selection scopes affect only new allocations. Allocations can outlive scopes,
//! replies and awaits; origin determines free/realloc. Exhaustion uses System.

mod arena;

use arena::Arena;
use core::alloc::{GlobalAlloc, Layout};
use core::cell::Cell;
use core::ptr;
use std::alloc::System;

const CAPACITY: usize = 32 * 1024;
// A measured placement candidate for the pinned IC, not an assumed IC ABI.
const BACKING: Layout = unsafe { Layout::from_size_align_unchecked(CAPACITY, 64 * 1024) };

#[cfg(feature = "codec-diagnostics")]
#[derive(
    Clone, Copy, Debug, Default, cdk_rsx_wire::WireType, serde::Deserialize, serde::Serialize,
)]
pub struct Profile {
    pub base: u64,
    pub allocations: u64,
    pub fallbacks: u64,
    pub live_allocations: u64,
    pub live_requested_bytes: u64,
    pub peak_requested_bytes: u64,
}

struct Heap {
    arena: Arena,
    base: *mut u8,
    #[cfg(feature = "codec-diagnostics")]
    profile: Profile,
}

impl Heap {
    const fn empty() -> Self {
        Self {
            arena: Arena::empty(),
            base: ptr::null_mut(),
            #[cfg(feature = "codec-diagnostics")]
            profile: Profile {
                base: 0,
                allocations: 0,
                fallbacks: 0,
                live_allocations: 0,
                live_requested_bytes: 0,
                peak_requested_bytes: 0,
            },
        }
    }

    fn owns(&self, pointer: *mut u8) -> bool {
        !self.base.is_null() && pointer.addr().wrapping_sub(self.base.addr()) < CAPACITY
    }

    // No reference to Heap survives any user closure, allocator growth, or IC
    // call. System is called directly and cannot reenter this global allocator.
    unsafe fn allocate(&mut self, selected: bool, layout: Layout) -> *mut u8 {
        if selected {
            #[cfg(feature = "codec-diagnostics")]
            {
                self.profile.allocations += 1;
            }
            if self.base.is_null() {
                // SAFETY: bypasses this wrapper; backing is never resized or
                // freed while the canister is alive. Failure falls back below.
                let base = unsafe { System.alloc(BACKING) };
                if !base.is_null() {
                    unsafe { self.arena.initialize(base, CAPACITY) };
                    self.base = base;
                    #[cfg(feature = "codec-diagnostics")]
                    {
                        self.profile.base = base.addr() as u64;
                    }
                }
            }
            if !self.base.is_null() {
                // SAFETY: one exclusive operation on the owned backing.
                let pointer = unsafe { self.arena.allocate(layout) };
                if !pointer.is_null() {
                    #[cfg(feature = "codec-diagnostics")]
                    {
                        self.profile.live_allocations += 1;
                        self.profile.live_requested_bytes += layout.size() as u64;
                        self.profile.peak_requested_bytes = self
                            .profile
                            .peak_requested_bytes
                            .max(self.profile.live_requested_bytes);
                    }
                    return pointer;
                }
            }
            #[cfg(feature = "codec-diagnostics")]
            {
                self.profile.fallbacks += 1;
            }
        }
        // SAFETY: caller supplies GlobalAlloc's valid layout.
        unsafe { System.alloc(layout) }
    }

    unsafe fn release(&mut self, pointer: *mut u8, layout: Layout) {
        // SAFETY: caller supplies a live pointer and original layout. Its
        // address unambiguously identifies the disjoint backing allocation.
        unsafe {
            if self.owns(pointer) {
                #[cfg(feature = "codec-diagnostics")]
                {
                    self.profile.live_allocations -= 1;
                    self.profile.live_requested_bytes -= layout.size() as u64;
                }
                self.arena.release(pointer)
            } else {
                System.dealloc(pointer, layout)
            }
        }
    }

    unsafe fn resize(&mut self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        if !self.owns(pointer) {
            // SAFETY: System-origin allocations retain their original owner.
            return unsafe { System.realloc(pointer, layout, size) };
        }
        // SAFETY: live arena allocation, original layout and valid new size.
        let replacement = unsafe { self.arena.resize(pointer, layout, size) };
        if !replacement.is_null() {
            #[cfg(feature = "codec-diagnostics")]
            {
                self.profile.live_requested_bytes =
                    self.profile.live_requested_bytes - layout.size() as u64 + size as u64;
                self.profile.peak_requested_bytes = self
                    .profile
                    .peak_requested_bytes
                    .max(self.profile.live_requested_bytes);
            }
            return replacement;
        }
        // GlobalAlloc::realloc guarantees the new layout is valid. Moving to
        // System preserves alignment, all live bytes and failure ownership.
        let new_layout = unsafe { Layout::from_size_align_unchecked(size, layout.align()) };
        let replacement = unsafe { System.alloc(new_layout) };
        if !replacement.is_null() {
            unsafe {
                ptr::copy_nonoverlapping(pointer, replacement, layout.size().min(size));
                self.release(pointer, layout);
            }
        }
        replacement
    }
}

struct Selection(Cell<bool>);
impl Selection {
    const fn new() -> Self {
        Self(Cell::new(false))
    }
    fn scope<T>(&self, f: impl FnOnce() -> T) -> T {
        self.with(true, f)
    }
    fn with<T>(&self, selected: bool, f: impl FnOnce() -> T) -> T {
        struct Restore<'a>(&'a Cell<bool>, bool);
        impl Drop for Restore<'_> {
            fn drop(&mut self) {
                self.0.set(self.1);
            }
        }
        let restore = Restore(&self.0, self.0.replace(selected));
        let result = f();
        drop(restore);
        result
    }
}

#[cfg(target_family = "wasm")]
mod global {
    use super::*;
    use core::cell::UnsafeCell;

    struct Allocator {
        heap: UnsafeCell<Heap>,
        selection: Selection,
    }
    // SAFETY: wasm canisters execute one thread; atomics targets are rejected
    // at the crate boundary. No allocator reference survives an operation.
    unsafe impl Sync for Allocator {}
    // SAFETY: operations route using allocation origin and honor GlobalAlloc
    // alignment, lifetime, realloc and failure contracts. Direct System calls
    // cannot reenter this wrapper; no user code runs while Heap is borrowed.
    unsafe impl GlobalAlloc for Allocator {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            cdk_rsx_page_profile::scope_block!(
                cdk_rsx_page_profile::labels::HEAP_ALLOCATE,
                unsafe { (&mut *self.heap.get()).allocate(self.selection.0.get(), layout) }
            )
        }
        unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
            cdk_rsx_page_profile::scope_block!(cdk_rsx_page_profile::labels::HEAP_RELEASE, unsafe {
                (&mut *self.heap.get()).release(pointer, layout)
            })
        }
        unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
            cdk_rsx_page_profile::scope_block!(
                cdk_rsx_page_profile::labels::HEAP_ALLOCATE,
                unsafe { (&mut *self.heap.get()).resize(pointer, layout, size) }
            )
        }
    }
    #[global_allocator]
    static ALLOCATOR: Allocator = Allocator {
        heap: UnsafeCell::new(Heap::empty()),
        selection: Selection::new(),
    };
    pub(crate) fn scope<T>(f: impl FnOnce() -> T) -> T {
        ALLOCATOR.selection.scope(f)
    }
    pub(crate) fn general_bytes(bytes: Vec<u8>) -> Vec<u8> {
        // The origin lookup ends before copying; no Heap reference survives
        // allocation. Existing System allocations transfer without a copy.
        let pooled = unsafe { (*ALLOCATOR.heap.get()).owns(bytes.as_ptr().cast_mut()) };
        if pooled {
            ALLOCATOR.selection.with(false, || bytes.to_vec())
        } else {
            bytes
        }
    }
    #[cfg(feature = "codec-diagnostics")]
    pub(super) fn profile() -> Profile {
        // No allocation or call occurs while reading this Copy snapshot.
        unsafe { (*ALLOCATOR.heap.get()).profile }
    }
}

#[cfg(target_family = "wasm")]
pub(crate) use global::general_bytes;
#[cfg(target_family = "wasm")]
pub(crate) use global::scope as with_codec_allocations;

#[cfg(feature = "codec-diagnostics")]
pub fn profile() -> Profile {
    #[cfg(target_family = "wasm")]
    {
        global::profile()
    }
    #[cfg(not(target_family = "wasm"))]
    {
        Profile::default()
    }
}

#[cfg(test)]
mod tests;
