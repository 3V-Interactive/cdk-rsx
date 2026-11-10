//! Immutable shared arrays with one Nyxus allocation and a thin owner.
//!
//! The real sized header is reflected with its `[T; 0]` element contract. The
//! checked dynamic tail, initialization, counts and destruction below are a
//! separate source-qualified recipe carried by the native-data proof.
use super::{Nyxus, NyxusData};
use core::{
    alloc::Layout,
    borrow::Borrow,
    cell::Cell,
    cmp::Ordering,
    fmt,
    hash::{Hash, Hasher},
    mem::MaybeUninit,
    ops::{Deref, Range},
    ptr::{self, NonNull},
};
use serde::{Serialize, Serializer};
use std::alloc::{Allocator, handle_alloc_error};

/// This is the actual allocation header, not a mirror of a private std type.
/// The zero-length tail fixes its real element offset/alignment and makes the
/// complete element ABI reachable through the ordinary physical graph.
#[repr(C)]
struct Header<T> {
    strong: Cell<usize>,
    len: usize,
    elements: [T; 0],
}

fn layout<T>(len: usize) -> Layout {
    const {
        assert!(core::mem::offset_of!(Header<T>, elements) == size_of::<Header<T>>());
    }
    let array = Layout::array::<T>(len).expect("shared slice capacity overflow");
    let (layout, offset) = Layout::new::<Header<T>>()
        .extend(array)
        .expect("shared slice capacity overflow");
    debug_assert_eq!(offset, core::mem::offset_of!(Header<T>, elements));
    layout.pad_to_align()
}

fn elements<T>(header: NonNull<Header<T>>) -> *mut T {
    // SAFETY: only computes the actual header's zero-array field address. The
    // live allocation extends that field by the checked number of elements.
    unsafe { ptr::addr_of_mut!((*header.as_ptr()).elements).cast::<T>() }
}

struct Building<T: NyxusData> {
    header: NonNull<Header<T>>,
    initialized: usize,
    layout: Layout,
}
impl<T: NyxusData> Building<T> {
    fn new(len: usize) -> Self {
        let layout = layout::<T>(len);
        let allocation = Nyxus
            .allocate(layout)
            .unwrap_or_else(|_| handle_alloc_error(layout));
        let header = allocation.cast::<Header<T>>();
        // SAFETY: the checked allocation contains the aligned actual header and
        // tail. No owner or reference to uninitialized elements exists yet.
        unsafe {
            header.as_ptr().write(Header {
                strong: Cell::new(1),
                len,
                elements: [],
            });
        }
        Self {
            header,
            initialized: 0,
            layout,
        }
    }
    fn push(&mut self, value: T) {
        // Do not rely on any caller's iterator size hint for memory safety.
        assert!(self.initialized < unsafe { self.header.as_ref() }.len);
        // SAFETY: this previously uninitialized element is inside the tail.
        unsafe { elements(self.header).add(self.initialized).write(value) };
        self.initialized += 1;
    }
    fn finish(self) -> SharedSlice<T> {
        assert_eq!(self.initialized, unsafe { self.header.as_ref() }.len);
        let header = self.header;
        core::mem::forget(self);
        SharedSlice { header }
    }
}
impl<T: NyxusData> Drop for Building<T> {
    fn drop(&mut self) {
        let _allocation = Release {
            pointer: self.header.cast(),
            layout: self.layout,
        };
        // SAFETY: exactly this prefix was initialized before a constructor
        // failed. Release runs even if an element destructor panics.
        unsafe {
            ptr::drop_in_place(ptr::slice_from_raw_parts_mut(
                elements(self.header),
                self.initialized,
            ));
        }
    }
}
struct Release {
    pointer: NonNull<u8>,
    layout: Layout,
}
impl Drop for Release {
    fn drop(&mut self) {
        // SAFETY: owns the exact live allocation and its original layout.
        unsafe { Nyxus.deallocate(self.pointer, self.layout) };
    }
}

/// Immutable shared Nyxus elements. Cloning aliases the same allocation.
/// There is no mutable projection, weak owner, raw constructor or resizing API.
/// ```compile_fail
/// let mut bytes = cdk_rsx_collections::nyxus::SharedSlice::copy_from_slice(&[1u8, 2]);
/// bytes[0] = 9;
/// ```
#[repr(transparent)]
pub struct SharedSlice<T: NyxusData> {
    header: NonNull<Header<T>>,
}

impl SharedSlice<u8> {
    /// Private append-builder capability. All bytes are initialized before any
    /// immutable span can exist; only its unpublished tail may then be written.
    pub(super) fn zeroed_for_spans(len: usize) -> (Self, NonNull<u8>) {
        let mut allocation = Building::<u8>::new(len);
        let tail = NonNull::new(elements(allocation.header)).expect("shared byte tail");
        // SAFETY: Building exclusively owns this checked u8 tail. Initializing
        // its complete capacity makes every later bounded span initialized.
        unsafe { ptr::write_bytes(tail.as_ptr(), 0, len) };
        allocation.initialized = len;
        (allocation.finish(), tail)
    }

    /// Initialize immutable bytes directly in their one final Nyxus allocation.
    ///
    /// The callback must return an initialized slice covering exactly its
    /// destination. A foreign or short span panics before an owner is published.
    /// Empty bytes do not invoke the callback. Allocation failure or callback
    /// panic follows the same trapping contract as the other constructors.
    pub fn from_reader(
        len: usize,
        fill: impl for<'buffer> FnOnce(&'buffer mut [MaybeUninit<u8>]) -> &'buffer mut [u8],
    ) -> Self {
        let mut allocation = Building::<u8>::new(len);
        if len != 0 {
            {
                // SAFETY: Building owns the checked header-plus-u8-tail layout.
                // No initialized element reference or shared owner exists yet.
                let destination = unsafe {
                    core::slice::from_raw_parts_mut(
                        elements(allocation.header).cast::<MaybeUninit<u8>>(),
                        len,
                    )
                };
                let expected_pointer = destination.as_mut_ptr().cast::<u8>();
                let initialized = fill(destination);
                assert!(
                    initialized.as_mut_ptr() == expected_pointer && initialized.len() == len,
                    "shared byte reader returned a different initialized span"
                );
            }
            // The returned valid u8 reference proved initialization of exactly
            // the final tail. Its borrow ended above. Until this assignment,
            // unwinding releases the allocation with zero initialized elements.
            allocation.initialized = len;
        }
        allocation.finish()
    }
}

impl<T: NyxusData> SharedSlice<T> {
    /// Copy an immutable scalar/Copy array directly into its one allocation.
    pub fn copy_from_slice(values: &[T]) -> Self
    where
        T: Copy,
    {
        let mut allocation = Building::new(values.len());
        // SAFETY: the new allocation is disjoint, correctly aligned, and its
        // checked layout contains the full source length. Copy values have no
        // element destructor and all source elements remain initialized.
        unsafe {
            ptr::copy_nonoverlapping(values.as_ptr(), elements(allocation.header), values.len());
        }
        allocation.initialized = values.len();
        allocation.finish()
    }
    pub fn from_slice(values: &[T]) -> Self
    where
        T: Clone,
    {
        Self::from_slice_in(values, Nyxus)
    }
    pub fn from_slice_in(values: &[T], _: Nyxus) -> Self
    where
        T: Clone,
    {
        let mut allocation = Building::new(values.len());
        for value in values {
            allocation.push(value.clone());
        }
        allocation.finish()
    }
    /// Move values out of a native Vec, preserving their identities. Its old
    /// allocator releases only the old buffer; it is never relabeled Nyxus.
    pub fn from_std_vec<A: Allocator>(values: std::vec::Vec<T, A>) -> Self {
        let mut allocation = Building::new(values.len());
        for value in values {
            allocation.push(value);
        }
        allocation.finish()
    }
    pub fn from_vec(values: super::Vec<T>) -> Self {
        Self::from_std_vec(values.into_std())
    }
    pub fn len(&self) -> usize {
        // SAFETY: this owner pins the actual header. Reading its immutable
        // length does not create a reference covering the dynamic tail.
        unsafe { self.header.as_ref() }.len
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub fn as_slice(&self) -> &[T] {
        // SAFETY: construction initialized exactly len elements. Owners never
        // resize. Public whole owners cannot mutate the tail; the private
        // append builder never exposes its complete owner. The final owner
        // alone destroys the tail.
        unsafe { core::slice::from_raw_parts(elements(self.header), self.header.as_ref().len) }
    }
    /// Project only the requested range, without first borrowing the complete
    /// tail. The private append builder never exposes its complete owner, so
    /// immutable published spans cannot cover its disjoint unpublished tail.
    ///
    /// # Safety
    /// The range must lie within this owner's initialized tail. For append
    /// builders, it must lie wholly within an already published immutable span.
    pub(super) unsafe fn as_range_unchecked(&self, range: Range<usize>) -> &[T] {
        // SAFETY: the caller proved the range lies in the initialized retained
        // tail. This owner keeps the allocation alive for the returned borrow.
        unsafe {
            core::slice::from_raw_parts(
                elements(self.header).add(range.start),
                range.end - range.start,
            )
        }
    }
    pub fn ptr_eq(left: &Self, right: &Self) -> bool {
        left.header == right.header
    }
    pub fn strong_count(this: &Self) -> usize {
        // SAFETY: this owner pins the live header. It cannot be resurrected.
        unsafe { this.header.as_ref() }.strong.get()
    }
}
impl<T: NyxusData> Clone for SharedSlice<T> {
    fn clone(&self) -> Self {
        // SAFETY: only live owners can clone; there are no weak/raw constructors
        // that could resurrect a zero count. Published ranges stay immutable.
        let strong = &unsafe { self.header.as_ref() }.strong;
        strong.set(
            strong
                .get()
                .checked_add(1)
                .expect("shared slice owner overflow"),
        );
        Self {
            header: self.header,
        }
    }
}
impl<T: NyxusData> Drop for SharedSlice<T> {
    fn drop(&mut self) {
        let header = unsafe { self.header.as_ref() };
        let remaining = header
            .strong
            .get()
            .checked_sub(1)
            .expect("shared slice owner underflow");
        header.strong.set(remaining);
        if remaining == 0 {
            let len = header.len;
            let _allocation = Release {
                pointer: self.header.cast(),
                layout: layout::<T>(len),
            };
            // SAFETY: no other owner/borrow survives this final drop. The exact
            // initialized tail is destroyed before its allocation is released.
            unsafe {
                ptr::drop_in_place(ptr::slice_from_raw_parts_mut(elements(self.header), len));
            }
        }
    }
}
// SAFETY: the only pointer owns the actual Nyxus Header<T> plus its checked
// initialized T tail. Published ranges stay immutable; the private byte-span
// builder can write only its disjoint unpublished tail. Count mutation is
// private allocation metadata, with no code, transient references, public
// interior mutability or hidden module ownership.
unsafe impl<T: NyxusData> NyxusData for SharedSlice<T> {
    const __NYXUS_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("shared.rs");
}
impl<T: NyxusData> Deref for SharedSlice<T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        self.as_slice()
    }
}
impl<T: NyxusData> AsRef<[T]> for SharedSlice<T> {
    fn as_ref(&self) -> &[T] {
        self.as_slice()
    }
}
impl<T: NyxusData> Borrow<[T]> for SharedSlice<T> {
    fn borrow(&self) -> &[T] {
        self.as_slice()
    }
}
impl<T: NyxusData + fmt::Debug> fmt::Debug for SharedSlice<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.as_slice().fmt(f)
    }
}
impl<T: NyxusData + PartialEq> PartialEq for SharedSlice<T> {
    fn eq(&self, other: &Self) -> bool {
        self.as_slice() == other.as_slice()
    }
}
impl<T: NyxusData + Eq> Eq for SharedSlice<T> {}
impl<T: NyxusData + PartialOrd> PartialOrd for SharedSlice<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.as_slice().partial_cmp(other.as_slice())
    }
}
impl<T: NyxusData + Ord> Ord for SharedSlice<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.as_slice().cmp(other.as_slice())
    }
}
impl<T: NyxusData + Hash> Hash for SharedSlice<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_slice().hash(state)
    }
}
impl<T: NyxusData + Serialize> Serialize for SharedSlice<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.as_slice().serialize(serializer)
    }
}
impl<T: NyxusData + Clone> From<&[T]> for SharedSlice<T> {
    fn from(values: &[T]) -> Self {
        Self::from_slice(values)
    }
}

/// Immutable UTF-8 text sharing the same one-allocation byte carrier.
#[repr(transparent)]
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct SharedString {
    bytes: SharedSlice<u8>,
}
impl SharedString {
    /// Validate UTF-8 and adopt the same immutable shared byte allocation.
    pub fn from_utf8(bytes: SharedSlice<u8>) -> Result<Self, core::str::Utf8Error> {
        core::str::from_utf8(&bytes)?;
        Ok(Self { bytes })
    }

    pub fn as_str(&self) -> &str {
        // SAFETY: only valid str bytes enter this private immutable carrier.
        unsafe { core::str::from_utf8_unchecked(&self.bytes) }
    }
    pub fn ptr_eq(left: &Self, right: &Self) -> bool {
        SharedSlice::ptr_eq(&left.bytes, &right.bytes)
    }
}
// SAFETY: owns only its immutable Nyxus byte carrier with valid UTF-8.
unsafe impl NyxusData for SharedString {
    const __NYXUS_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("shared.rs");
}
impl Hash for SharedString {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_str().hash(state)
    }
}
impl From<&str> for SharedString {
    fn from(value: &str) -> Self {
        Self {
            bytes: SharedSlice::copy_from_slice(value.as_bytes()),
        }
    }
}
impl From<std::string::String> for SharedString {
    fn from(value: std::string::String) -> Self {
        Self::from(value.as_str())
    }
}
impl Deref for SharedString {
    type Target = str;
    fn deref(&self) -> &str {
        self.as_str()
    }
}
impl AsRef<str> for SharedString {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}
impl Borrow<str> for SharedString {
    fn borrow(&self) -> &str {
        self.as_str()
    }
}
impl fmt::Debug for SharedString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.as_str().fmt(f)
    }
}
impl fmt::Display for SharedString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.as_str().fmt(f)
    }
}
impl Serialize for SharedString {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
