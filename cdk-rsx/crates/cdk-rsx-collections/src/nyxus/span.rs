//! Checked immutable byte/text spans retaining one shared Nyxus allocation.
use super::{NyxusData, SharedSlice};
use core::{
    borrow::Borrow,
    cmp::Ordering,
    fmt,
    hash::{Hash, Hasher},
    mem::MaybeUninit,
    ops::{Deref, Range},
    ptr::NonNull,
};
use serde::{Serialize, Serializer};

/// An immutable range retaining its complete shared byte allocation.
///
/// Cloning or slicing copies only this descriptor and retains the same owner;
/// neither operation allocates or copies payload bytes. Offsets are private,
/// checked, relative to the original allocation, and at most `u32::MAX`.
/// Even an empty span retains the complete allocation until its final owner
/// is dropped. There is no mutable projection or raw-pointer constructor.
///
/// ```compile_fail
/// let mut bytes = cdk_rsx_collections::nyxus::SharedBytes::copy_from_slice(b"packet");
/// bytes[0] = b'P';
/// ```
#[repr(C)]
#[derive(Clone)]
pub struct SharedBytes {
    owner: SharedSlice<u8>,
    start: u32,
    len: u32,
}

impl SharedBytes {
    /// Adopt a complete immutable owner without allocating or copying bytes.
    /// Panics if its length exceeds the span's `u32` representation.
    pub fn whole(owner: SharedSlice<u8>) -> Self {
        let len = u32::try_from(owner.len()).expect("shared byte span length exceeds u32");
        Self {
            owner,
            start: 0,
            len,
        }
    }

    /// Copy bytes into one final shared Nyxus allocation.
    pub fn copy_from_slice(bytes: &[u8]) -> Self {
        let len = u32::try_from(bytes.len()).expect("shared byte span length exceeds u32");
        Self {
            owner: SharedSlice::copy_from_slice(bytes),
            start: 0,
            len,
        }
    }

    /// Fill one final shared allocation, with the same initialization and
    /// failure contract as [`SharedSlice::<u8>::from_reader`].
    pub fn from_reader(
        len: usize,
        fill: impl for<'buffer> FnOnce(&'buffer mut [MaybeUninit<u8>]) -> &'buffer mut [u8],
    ) -> Self {
        let span_len = u32::try_from(len).expect("shared byte span length exceeds u32");
        Self {
            owner: SharedSlice::from_reader(len, fill),
            start: 0,
            len: span_len,
        }
    }

    /// Retain a checked subrange relative to this span, without a payload copy.
    /// Invalid or reversed ranges return `None` without retaining another owner.
    pub fn slice(&self, range: Range<usize>) -> Option<Self> {
        if range.start > range.end || range.end > self.len() {
            return None;
        }
        // The relative bounds fit self.len:u32; this span's absolute end was
        // already checked within its owner's at-most-u32 byte capacity.
        let start = self.start + range.start as u32;
        let len = (range.end - range.start) as u32;
        Some(Self {
            owner: self.owner.clone(),
            start,
            len,
        })
    }

    pub fn as_slice(&self) -> &[u8] {
        let start = self.start as usize;
        // SAFETY: private construction/slicing checked this immutable range
        // against its owner. A builder publishes only fully initialized ranges
        // and never writes them again. No full-tail reference is constructed.
        unsafe { self.owner.as_range_unchecked(start..start + self.len()) }
    }

    pub fn len(&self) -> usize {
        self.len as usize
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Whether both descriptors name the same range of the same allocation.
    pub fn ptr_eq(left: &Self, right: &Self) -> bool {
        Self::shares_owner(left, right) && left.start == right.start && left.len == right.len
    }

    /// Whether both spans retain the same allocation, regardless of range.
    pub fn shares_owner(left: &Self, right: &Self) -> bool {
        SharedSlice::ptr_eq(&left.owner, &right.owner)
    }

    /// Whether this span retains the supplied complete allocation.
    pub fn shares_slice(this: &Self, owner: &SharedSlice<u8>) -> bool {
        SharedSlice::ptr_eq(&this.owner, owner)
    }

    pub fn strong_count(this: &Self) -> usize {
        SharedSlice::strong_count(&this.owner)
    }
}

// SAFETY: the only owner is an admitted immutable SharedSlice<u8>. Private
// checked scalar bounds retain a range within that same allocation, never a
// transient pointer or reference. Its typed field edge includes SharedSlice's
// complete header/tail, initialization, reference-count and destruction recipe.
unsafe impl NyxusData for SharedBytes {
    const __NYXUS_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("span.rs");
}

impl From<SharedSlice<u8>> for SharedBytes {
    fn from(owner: SharedSlice<u8>) -> Self {
        Self::whole(owner)
    }
}
impl From<&[u8]> for SharedBytes {
    fn from(bytes: &[u8]) -> Self {
        Self::copy_from_slice(bytes)
    }
}
impl Deref for SharedBytes {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        self.as_slice()
    }
}
impl AsRef<[u8]> for SharedBytes {
    fn as_ref(&self) -> &[u8] {
        self.as_slice()
    }
}
impl Borrow<[u8]> for SharedBytes {
    fn borrow(&self) -> &[u8] {
        self.as_slice()
    }
}
impl fmt::Debug for SharedBytes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.as_slice().fmt(f)
    }
}
impl PartialEq for SharedBytes {
    fn eq(&self, other: &Self) -> bool {
        self.as_slice() == other.as_slice()
    }
}
impl Eq for SharedBytes {}
impl PartialOrd for SharedBytes {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for SharedBytes {
    fn cmp(&self, other: &Self) -> Ordering {
        self.as_slice().cmp(other.as_slice())
    }
}
impl Hash for SharedBytes {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_slice().hash(state)
    }
}
impl Serialize for SharedBytes {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.as_slice().serialize(serializer)
    }
}

/// A bounded append-only packet builder for synchronous admission.
///
/// It allocates and zero-initializes one retained capacity buffer. Each append
/// fills only the unused tail and returns an immutable span that can be queued
/// immediately. Existing spans never overlap a later destination. The builder
/// exposes neither the complete owner nor mutable bytes, cannot be persisted as
/// `NyxusData`, and dropping it leaves all published spans valid.
///
/// ```compile_fail
/// use cdk_rsx_collections::nyxus::{NyxusData, SharedBytesBuilder};
/// #[derive(NyxusData)]
/// struct Saved { builder: SharedBytesBuilder }
/// ```
pub struct SharedBytesBuilder {
    owner: SharedSlice<u8>,
    tail: NonNull<u8>,
    used: usize,
}

struct UnpublishedBytes {
    pointer: NonNull<u8>,
    len: usize,
    reset: bool,
}
impl Drop for UnpublishedBytes {
    fn drop(&mut self) {
        if self.reset {
            // SAFETY: this capability covers only the current unpublished
            // append destination. Its callback borrow has ended, no immutable
            // span covers it, and the builder still pins the allocation.
            unsafe { core::ptr::write_bytes(self.pointer.as_ptr(), 0, self.len) };
        }
    }
}

impl SharedBytesBuilder {
    /// Allocate a fixed capacity. Panics if it exceeds `u32::MAX` or allocation
    /// fails. Capacity is initialized once; appends copy only supplied bytes.
    pub fn new(capacity: usize) -> Self {
        u32::try_from(capacity).expect("shared byte span capacity exceeds u32");
        let (owner, tail) = SharedSlice::zeroed_for_spans(capacity);
        Self {
            owner,
            tail,
            used: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.used
    }

    pub fn is_empty(&self) -> bool {
        self.used == 0
    }

    pub fn capacity(&self) -> usize {
        self.owner.len()
    }

    pub fn remaining(&self) -> usize {
        self.capacity() - self.used
    }

    /// Fill the next unused span directly in its final allocation. Insufficient
    /// capacity returns `None` without invoking `fill` or changing the builder.
    /// Empty appends do not invoke `fill`. A foreign or short initialized span
    /// panics before publication; previously published spans remain unchanged.
    /// The callback may replace bytes with uninitialized `MaybeUninit` values;
    /// on failure, cleanup reinitializes only that unpublished destination.
    pub fn append_from_reader(
        &mut self,
        len: usize,
        fill: impl for<'buffer> FnOnce(&'buffer mut [MaybeUninit<u8>]) -> &'buffer mut [u8],
    ) -> Option<SharedBytes> {
        let end = self.used.checked_add(len)?;
        if end > self.capacity() {
            return None;
        }
        if len != 0 {
            // SAFETY: used..end is checked within this allocation, including
            // the nonempty tail pointer's arithmetic.
            let pointer = unsafe { self.tail.add(self.used) };
            let mut unpublished = UnpublishedBytes {
                pointer,
                len,
                reset: true,
            };
            // SAFETY: tail was obtained before any span existed. Exclusive
            // access to this builder serializes append destinations, and every
            // published range ends at or before used. This exact new range is
            // disjoint from all live immutable published references.
            let destination = unsafe {
                core::slice::from_raw_parts_mut(pointer.as_ptr().cast::<MaybeUninit<u8>>(), len)
            };
            let expected_pointer = destination.as_mut_ptr().cast::<u8>();
            let initialized = fill(destination);
            assert!(
                initialized.as_mut_ptr() == expected_pointer && initialized.len() == len,
                "shared byte appender returned a different initialized span"
            );
            // The exact valid u8 slice proves complete initialization again.
            // Its borrow ends before the unpublished capability is disarmed.
            unpublished.reset = false;
        }
        // The checked append end lies within the constructor's u32 capacity,
        // proving both range words fit before this new owner is published.
        let bytes = SharedBytes {
            owner: self.owner.clone(),
            start: self.used as u32,
            len: len as u32,
        };
        self.used = end;
        Some(bytes)
    }

    pub fn append_copy(&mut self, bytes: &[u8]) -> Option<SharedBytes> {
        self.append_from_reader(bytes.len(), |destination| {
            destination.write_copy_of_slice(bytes)
        })
    }
}

/// Validated UTF-8 within an immutable retained byte span.
#[repr(transparent)]
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct SharedText {
    bytes: SharedBytes,
}

impl SharedText {
    /// Validate only this span and adopt it without allocating or copying bytes.
    /// Invalid input drops the supplied owner and returns its UTF-8 error.
    pub fn from_utf8(bytes: SharedBytes) -> Result<Self, core::str::Utf8Error> {
        core::str::from_utf8(bytes.as_slice())?;
        Ok(Self { bytes })
    }

    pub fn as_str(&self) -> &str {
        // SAFETY: construction validated this private immutable byte span, and
        // slicing below preserves UTF-8 boundaries.
        unsafe { core::str::from_utf8_unchecked(self.bytes.as_slice()) }
    }

    pub fn len(&self) -> usize {
        self.bytes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }

    /// Retain a relative UTF-8 subrange. Invalid byte ranges or split code
    /// points return `None` without retaining another owner.
    pub fn slice(&self, range: Range<usize>) -> Option<Self> {
        self.as_str().get(range.clone())?;
        Some(Self {
            bytes: self.bytes.slice(range)?,
        })
    }

    pub fn ptr_eq(left: &Self, right: &Self) -> bool {
        SharedBytes::ptr_eq(&left.bytes, &right.bytes)
    }

    pub fn shares_owner(left: &Self, right: &Self) -> bool {
        SharedBytes::shares_owner(&left.bytes, &right.bytes)
    }
}

// SAFETY: owns only an admitted immutable byte span, validated as UTF-8. The
// physical graph includes its complete byte-span and shared-allocation recipes.
unsafe impl NyxusData for SharedText {
    const __NYXUS_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("span.rs");
}
impl From<&str> for SharedText {
    fn from(text: &str) -> Self {
        Self {
            bytes: SharedBytes::copy_from_slice(text.as_bytes()),
        }
    }
}
impl Deref for SharedText {
    type Target = str;
    fn deref(&self) -> &str {
        self.as_str()
    }
}
impl AsRef<str> for SharedText {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}
impl Borrow<str> for SharedText {
    fn borrow(&self) -> &str {
        self.as_str()
    }
}
impl fmt::Debug for SharedText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.as_str().fmt(f)
    }
}
impl fmt::Display for SharedText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.as_str().fmt(f)
    }
}
impl Hash for SharedText {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_str().hash(state)
    }
}
impl Serialize for SharedText {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

const _: () = {
    assert!(size_of::<SharedBytes>() == size_of::<SharedSlice<u8>>() + 2 * size_of::<u32>());
    assert!(size_of::<SharedText>() == size_of::<SharedBytes>());
};
