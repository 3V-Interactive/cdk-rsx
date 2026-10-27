//! Hylix carriers for the RRts experiment.
//!
//! The byte block is authoritative. Lazy decoded values belong to a temporary
//! row, payload, or outgoing call, and are discarded with it. Snapshot aliases
//! never own an additional persisted edge. Only `share` creates another edge;
//! owners explicitly retire displaced fields and collection entries.
use cdk_rsx_engine_hylix::{Block, Codec, Storage};
use std::{cell::OnceCell, ops::Deref};

#[cfg(feature = "hylix-profile")]
pub mod profile;

pub use cdk_rsx_collections::hylix::{Map, Queue, Set, Vec, replace, retire};
pub use cdk_rsx_engine_hylix::HylixValue;
pub const CARRIER_POLICY: [u8; 32] = carrier_policy(cdk_rsx::wire::WIRE_POLICY);

const fn carrier_policy(wire_policy: [u8; 32]) -> [u8; 32] {
    cdk_rsx_memory_abi::semantic_contract(
        "rrts/hylix-carriers/v1",
        &[include_str!("hylix.rs")],
        &[wire_policy],
    )
}

/// # Safety
/// A decoded snapshot has no additional owning edges. Callers must keep it
/// transient, transfer an existing edge, or explicitly share each new edge.
pub unsafe fn snapshot<T: Codec>(value: &T) -> T {
    checked(T::decode(&cdk_rsx_engine_hylix::encode(value)))
}

/// RRts attaches one byte arena to the existing Store module tree. The native
/// directory and child slots remain fixed kernel descriptors; all domain
/// records and growing collections use this arena.
pub fn initialize(
    store: cdk_rsx_store::Store,
    contract: [u8; 32],
) -> cdk_rsx_store::Result<cdk_rsx_store::Store> {
    #[cfg(target_family = "wasm")]
    let memory = unsafe { cdk_rsx_platform::StableMemory::acquire() };
    #[cfg(not(target_family = "wasm"))]
    let memory = cdk_rsx_platform::memory::VecMemory::new();
    #[cfg(feature = "hylix-profile")]
    let memory = profile::CountedMemory(memory);
    let arena = cdk_rsx_engine_hylix::Arena::format(memory, contract)
        .map_err(|_| cdk_rsx_store::Error::Hylix)?;
    #[cfg(feature = "hylix-profile")]
    let arena = profile::CountedStorage(arena);
    store.with_hylix(arena)
}

#[cfg(target_family = "wasm")]
pub unsafe fn reopen(
    store: cdk_rsx_store::Store,
    contract: [u8; 32],
) -> cdk_rsx_store::Result<cdk_rsx_store::Store> {
    let memory = unsafe { cdk_rsx_platform::StableMemory::acquire() };
    #[cfg(feature = "hylix-profile")]
    let memory = profile::CountedMemory(memory);
    let arena = cdk_rsx_engine_hylix::Arena::open(memory, contract)
        .map_err(|_| cdk_rsx_store::Error::Hylix)?;
    #[cfg(feature = "hylix-profile")]
    let arena = profile::CountedStorage(arena);
    store.with_hylix(arena)
}

fn checked<T>(value: cdk_rsx_engine_hylix::Result<T>) -> T {
    value.unwrap_or_else(|error| panic!("RRts Hylix: {error:?}"))
}

/// Allocation identity for comparing existing owning edges without reading or
/// encoding their contents. This token neither keeps the allocation alive nor
/// grants access to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Identity(Block);

/// An immutable allocation descriptor. Its length is fixed when the bytes are
/// initialized and persisted with each owning edge. Actual reads still validate
/// the live generation and requested extent through Storage.
#[derive(Clone, Copy)]
struct ByteBlock {
    block: Block,
    len: usize,
}
impl ByteBlock {
    fn new(bytes: &[u8]) -> Self {
        let block = checked(cdk_rsx_engine_hylix::with_storage(|storage| {
            let len =
                u64::try_from(bytes.len()).map_err(|_| cdk_rsx_engine_hylix::Error::Capacity)?;
            let block = storage.allocate(
                8u64.checked_add(len)
                    .ok_or(cdk_rsx_engine_hylix::Error::Overflow)?,
            )?;
            storage.write(block, 0, &1u64.to_le_bytes())?;
            storage.write(block, 8, bytes)?;
            Ok(block)
        }));
        Self {
            block,
            len: bytes.len(),
        }
    }
    fn read_with<R>(&self, read: impl FnOnce(&[u8]) -> cdk_rsx_engine_hylix::Result<R>) -> R {
        checked(cdk_rsx_engine_hylix::with_storage_read(|storage| {
            let mut read = Some(read);
            let mut result = None;
            storage.read_with(self.block, 8, self.len, &mut |bytes| {
                result = Some(read.take().expect("stable byte visitor called once")(
                    bytes,
                )?);
                Ok(())
            })?;
            Ok(result.expect("stable byte visitor must run"))
        }))
    }
    fn share(&self) -> Self {
        checked(cdk_rsx_engine_hylix::with_storage(|storage| {
            retain_bytes(storage, self.block)
        }));
        *self
    }
    fn identity(&self) -> Identity {
        Identity(self.block)
    }
}
impl Codec for ByteBlock {
    const __CODEC_POLICY: [u8; 32] = CARRIER_POLICY;
    const SIZE: usize = Block::SIZE + u64::SIZE;
    fn encode(&self, out: &mut [u8]) {
        self.block.encode(&mut out[..Block::SIZE]);
        (self.len as u64).encode(&mut out[Block::SIZE..]);
    }
    fn decode(bytes: &[u8]) -> cdk_rsx_engine_hylix::Result<Self> {
        if bytes.len() != Self::SIZE {
            return Err(cdk_rsx_engine_hylix::Error::Bounds);
        }
        Ok(Self {
            block: Block::decode(&bytes[..Block::SIZE])?,
            len: usize::try_from(u64::decode(&bytes[Block::SIZE..])?)
                .map_err(|_| cdk_rsx_engine_hylix::Error::Capacity)?,
        })
    }
}
fn retain_bytes(storage: &mut dyn Storage, block: Block) -> cdk_rsx_engine_hylix::Result<()> {
    let refs = cdk_rsx_engine_hylix::read_value::<u64>(storage, block, 0)?;
    let refs = refs
        .checked_add(1)
        .ok_or(cdk_rsx_engine_hylix::Error::Overflow)?;
    storage.write(block, 0, &refs.to_le_bytes())
}
fn retire_bytes(storage: &mut dyn Storage, block: Block) -> cdk_rsx_engine_hylix::Result<()> {
    let refs = cdk_rsx_engine_hylix::read_value::<u64>(storage, block, 0)?;
    match refs {
        0 => Err(cdk_rsx_engine_hylix::Error::Corrupt(
            "shared bytes refcount",
        )),
        1 => storage.deallocate(block),
        refs => storage.write(block, 0, &(refs - 1).to_le_bytes()),
    }
}

/// A reference-counted immutable stable byte allocation. Refcounts represent
/// persisted ownership, not temporary decoded aliases.
pub struct Bytes {
    bytes: ByteBlock,
    cache: OnceCell<std::vec::Vec<u8>>,
}
impl Bytes {
    pub fn new(bytes: &[u8]) -> Self {
        Self {
            bytes: ByteBlock::new(bytes),
            cache: OnceCell::new(),
        }
    }
    pub fn as_slice(&self) -> &[u8] {
        self.cache
            .get_or_init(|| self.bytes.read_with(|bytes| Ok(bytes.to_vec())))
    }
    pub fn len(&self) -> usize {
        self.bytes.len
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// # Safety
    /// The result is a temporary nonowning alias. It cannot be inserted as a
    /// second durable edge; use `share` for that purpose.
    pub unsafe fn snapshot_handle(&self) -> Self {
        Self {
            bytes: self.bytes,
            cache: OnceCell::new(),
        }
    }
    pub fn share(&self) -> Self {
        Self {
            bytes: self.bytes.share(),
            cache: OnceCell::new(),
        }
    }
    pub fn same(&self, other: &Self) -> bool {
        self.bytes.block == other.bytes.block
    }
    pub fn identity(&self) -> Identity {
        self.bytes.identity()
    }
}
impl Codec for Bytes {
    const __CODEC_POLICY: [u8; 32] = CARRIER_POLICY;
    const SIZE: usize = ByteBlock::SIZE;
    fn encode(&self, out: &mut [u8]) {
        self.bytes.encode(out)
    }
    fn decode(bytes: &[u8]) -> cdk_rsx_engine_hylix::Result<Self> {
        Ok(Self {
            bytes: ByteBlock::decode(bytes)?,
            cache: OnceCell::new(),
        })
    }
}
// SAFETY: one Bytes owning edge contributes exactly one persisted refcount.
unsafe impl HylixValue for Bytes {
    fn retain(&self, storage: &mut dyn Storage) -> cdk_rsx_engine_hylix::Result<()> {
        retain_bytes(storage, self.bytes.block)
    }
    fn retire(self, storage: &mut dyn Storage) -> cdk_rsx_engine_hylix::Result<()> {
        retire_bytes(storage, self.bytes.block)
    }
}

/// Immutable fixed-record sharing. The record size is compiled, so its compact
/// descriptor needs only the Block. `Deref` lends a transient decode, never a
/// native pointer into stable memory. The cold cache is one pointer regardless
/// of T's native size; only actual materialization allocates the decoded value.
pub struct Rc<T: HylixValue> {
    block: Block,
    cache: OnceCell<Box<T>>,
}
impl<T: HylixValue> Rc<T> {
    pub fn new(value: T) -> Self {
        cdk_rsx_engine_hylix::with_encoded(&value, |bytes| Self {
            block: ByteBlock::new(bytes).block,
            cache: OnceCell::new(),
        })
    }
    /// # Safety
    /// This is a nonowning temporary snapshot, not a second persisted owner.
    pub unsafe fn snapshot_handle(&self) -> Self {
        Self {
            block: self.block,
            cache: OnceCell::new(),
        }
    }
    pub fn share(&self) -> Self {
        checked(cdk_rsx_engine_hylix::with_storage(|storage| {
            self.retain(storage)
        }));
        // SAFETY: the additional owning edge was retained above.
        unsafe { self.snapshot_handle() }
    }
    pub fn ptr_eq(a: &Self, b: &Self) -> bool {
        a.block == b.block
    }
    pub fn identity(&self) -> Identity {
        Identity(self.block)
    }
}
impl<T: HylixValue> Deref for Rc<T> {
    type Target = T;
    fn deref(&self) -> &T {
        self.cache
            .get_or_init(|| {
                Box::new(checked(cdk_rsx_engine_hylix::with_storage_read(
                    |storage| cdk_rsx_engine_hylix::read_value::<T>(storage, self.block, 8),
                )))
            })
            .as_ref()
    }
}
impl<T: HylixValue> Codec for Rc<T> {
    const __CODEC_POLICY: [u8; 32] = CARRIER_POLICY;
    const SIZE: usize = Block::SIZE;
    fn encode(&self, out: &mut [u8]) {
        self.block.encode(out)
    }
    fn decode(bytes: &[u8]) -> cdk_rsx_engine_hylix::Result<Self> {
        Ok(Self {
            block: Block::decode(bytes)?,
            cache: OnceCell::new(),
        })
    }
}
// SAFETY: the final edge retires the fixed record's nested owning edges once.
unsafe impl<T: HylixValue> HylixValue for Rc<T> {
    fn retain(&self, storage: &mut dyn Storage) -> cdk_rsx_engine_hylix::Result<()> {
        retain_bytes(storage, self.block)
    }
    fn retire(self, storage: &mut dyn Storage) -> cdk_rsx_engine_hylix::Result<()> {
        if cdk_rsx_engine_hylix::read_value::<u64>(storage, self.block, 0)? == 1 {
            cdk_rsx_engine_hylix::read_value::<T>(storage, self.block, 8)?.retire(storage)?;
        }
        retire_bytes(storage, self.block)
    }
}

/// A frozen workflow payload encoded with the same controlled IC Wire 0.5
/// codec used by RRts routes. Its owned decode is transient and may be cloned
/// or transformed without writing stable memory. A cold descriptor stores only
/// a cache pointer, so rows do not embed every potential decoded payload.
pub struct Payload<T> {
    bytes: ByteBlock,
    cache: OnceCell<Box<T>>,
}
const PAYLOAD_LIMITS: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    bytes: 2_000_000,
    allocation: 66_000_000,
    nodes: 2_000_000,
    depth: 128,
};
impl<T: serde::Serialize + serde::de::DeserializeOwned> Payload<T> {
    pub fn new(value: T) -> Self {
        let bytes = cdk_rsx::wire::encode(&value, PAYLOAD_LIMITS)
            .expect("admitted frozen workflow payload");
        Self {
            bytes: ByteBlock::new(&bytes),
            cache: OnceCell::new(),
        }
    }
    /// # Safety
    /// The result cannot be persisted as a second owning edge without sharing.
    pub unsafe fn snapshot_handle(&self) -> Self {
        Self {
            bytes: self.bytes,
            cache: OnceCell::new(),
        }
    }
    pub fn share(&self) -> Self {
        Self {
            bytes: self.bytes.share(),
            cache: OnceCell::new(),
        }
    }
    pub fn ptr_eq(a: &Self, b: &Self) -> bool {
        a.bytes.block == b.bytes.block
    }
}
impl<T: serde::de::DeserializeOwned> Deref for Payload<T> {
    type Target = T;
    fn deref(&self) -> &T {
        self.cache
            .get_or_init(|| {
                Box::new(self.bytes.read_with(|bytes| {
                    Ok(cdk_rsx::wire::decode(bytes, PAYLOAD_LIMITS)
                        .expect("frozen workflow payload"))
                }))
            })
            .as_ref()
    }
}
impl<T> Codec for Payload<T> {
    const __CODEC_POLICY: [u8; 32] = CARRIER_POLICY;
    const SIZE: usize = ByteBlock::SIZE;
    fn encode(&self, out: &mut [u8]) {
        self.bytes.encode(out)
    }
    fn decode(bytes: &[u8]) -> cdk_rsx_engine_hylix::Result<Self> {
        Ok(Self {
            bytes: ByteBlock::decode(bytes)?,
            cache: OnceCell::new(),
        })
    }
}
impl<T> Payload<T> {
    pub fn identity(&self) -> Identity {
        self.bytes.identity()
    }
}
// SAFETY: nested dynamic payload values are wire bytes in this one allocation.
unsafe impl<T: 'static> HylixValue for Payload<T> {
    fn retain(&self, storage: &mut dyn Storage) -> cdk_rsx_engine_hylix::Result<()> {
        retain_bytes(storage, self.bytes.block)
    }
    fn retire(self, storage: &mut dyn Storage) -> cdk_rsx_engine_hylix::Result<()> {
        retire_bytes(storage, self.bytes.block)
    }
}

pub struct SharedSlice<T: Codec + Copy> {
    bytes: ByteBlock,
    cache: OnceCell<std::vec::Vec<T>>,
}
impl<T: Codec + Copy> SharedSlice<T> {
    pub fn copy_from_slice(values: &[T]) -> Self {
        assert!(
            T::SIZE > 0,
            "stable slices require nonzero-sized scalar elements"
        );
        T::with_encoded_slice(values, |bytes| Self {
            bytes: ByteBlock::new(bytes),
            cache: OnceCell::new(),
        })
    }
    pub fn as_slice(&self) -> &[T] {
        self.cache
            .get_or_init(|| self.bytes.read_with(T::decode_slice))
    }
    pub fn len(&self) -> usize {
        self.bytes.len / T::SIZE
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// # Safety
    /// The result is an alias only, not a new owning edge.
    pub unsafe fn snapshot_handle(&self) -> Self {
        Self {
            bytes: self.bytes,
            cache: OnceCell::new(),
        }
    }
    pub fn share(&self) -> Self {
        Self {
            bytes: self.bytes.share(),
            cache: OnceCell::new(),
        }
    }
    pub fn same(&self, other: &Self) -> bool {
        self.bytes.block == other.bytes.block
    }
    pub fn identity(&self) -> Identity {
        self.bytes.identity()
    }
}
impl SharedSlice<u8> {
    /// Materialize one owned call buffer directly from the checked provider
    /// workspace, without filling this temporary descriptor's slice cache.
    pub fn to_transient(&self) -> std::rc::Rc<[u8]> {
        self.bytes.read_with(|bytes| Ok(std::rc::Rc::from(bytes)))
    }
}
impl<T: Codec + Copy> Deref for SharedSlice<T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        self.as_slice()
    }
}
impl<T: Codec + Copy> AsRef<[T]> for SharedSlice<T> {
    fn as_ref(&self) -> &[T] {
        self.as_slice()
    }
}
impl<T: Codec + Copy> std::borrow::Borrow<[T]> for SharedSlice<T> {
    fn borrow(&self) -> &[T] {
        self.as_slice()
    }
}
impl<T: Codec + Copy> Codec for SharedSlice<T> {
    const __CODEC_POLICY: [u8; 32] = CARRIER_POLICY;
    const SIZE: usize = ByteBlock::SIZE;
    fn encode(&self, out: &mut [u8]) {
        self.bytes.encode(out)
    }
    fn decode(bytes: &[u8]) -> cdk_rsx_engine_hylix::Result<Self> {
        let bytes = ByteBlock::decode(bytes)?;
        if T::SIZE == 0 || !bytes.len.is_multiple_of(T::SIZE) {
            return Err(cdk_rsx_engine_hylix::Error::Corrupt("stable slice length"));
        }
        Ok(Self {
            bytes,
            cache: OnceCell::new(),
        })
    }
}
// SAFETY: slice elements are encoded inline, and RRts uses only nonowning
// primitive elements (bytes and node IDs) in this immutable carrier.
unsafe impl<T: Codec + Copy + 'static> HylixValue for SharedSlice<T> {
    fn retain(&self, storage: &mut dyn Storage) -> cdk_rsx_engine_hylix::Result<()> {
        retain_bytes(storage, self.bytes.block)
    }
    fn retire(self, storage: &mut dyn Storage) -> cdk_rsx_engine_hylix::Result<()> {
        retire_bytes(storage, self.bytes.block)
    }
}
impl<T: Codec + Copy + std::fmt::Debug> std::fmt::Debug for SharedSlice<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.as_slice().fmt(f)
    }
}
impl<T: Codec + Copy + PartialEq> PartialEq for SharedSlice<T> {
    fn eq(&self, other: &Self) -> bool {
        self.as_slice() == other.as_slice()
    }
}
impl<T: Codec + Copy + Eq> Eq for SharedSlice<T> {}
impl<T: Codec + Copy + serde::Serialize> serde::Serialize for SharedSlice<T> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.as_slice().serialize(serializer)
    }
}

pub struct SharedString(SharedSlice<u8>);
pub type String = SharedString;
impl SharedString {
    pub fn as_str(&self) -> &str {
        std::str::from_utf8(self.0.as_slice()).expect("frozen UTF-8 string")
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    /// # Safety
    /// The result is a temporary alias and must not be attached as another owner.
    pub unsafe fn snapshot_handle(&self) -> Self {
        Self(unsafe { self.0.snapshot_handle() })
    }
    pub fn share(&self) -> Self {
        Self(self.0.share())
    }
    pub fn same(&self, other: &Self) -> bool {
        self.0.same(&other.0)
    }
    pub fn identity(&self) -> Identity {
        self.0.identity()
    }
}
impl From<&str> for SharedString {
    fn from(value: &str) -> Self {
        Self(SharedSlice::copy_from_slice(value.as_bytes()))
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
impl std::fmt::Display for SharedString {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.as_str().fmt(f)
    }
}
impl std::fmt::Debug for SharedString {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.as_str().fmt(f)
    }
}
impl PartialEq for SharedString {
    fn eq(&self, other: &Self) -> bool {
        self.as_str() == other.as_str()
    }
}
impl Eq for SharedString {}
impl serde::Serialize for SharedString {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl Codec for SharedString {
    const __CODEC_POLICY: [u8; 32] = CARRIER_POLICY;
    const SIZE: usize = SharedSlice::<u8>::SIZE;
    fn encode(&self, out: &mut [u8]) {
        self.0.encode(out)
    }
    fn decode(bytes: &[u8]) -> cdk_rsx_engine_hylix::Result<Self> {
        Ok(Self(SharedSlice::decode(bytes)?))
    }
}
// SAFETY: exactly the byte carrier's owning edge.
unsafe impl HylixValue for SharedString {
    fn retain(&self, storage: &mut dyn Storage) -> cdk_rsx_engine_hylix::Result<()> {
        self.0.retain(storage)
    }
    fn retire(self, storage: &mut dyn Storage) -> cdk_rsx_engine_hylix::Result<()> {
        self.0.retire(storage)
    }
}

impl<T: HylixValue + std::fmt::Debug> std::fmt::Debug for Rc<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        (**self).fmt(f)
    }
}
impl<T: HylixValue + PartialEq> PartialEq for Rc<T> {
    fn eq(&self, other: &Self) -> bool {
        **self == **other
    }
}
impl<T: HylixValue + Eq> Eq for Rc<T> {}
impl<T: HylixValue + serde::Serialize> serde::Serialize for Rc<T> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        (**self).serialize(serializer)
    }
}
impl<T: serde::de::DeserializeOwned + std::fmt::Debug> std::fmt::Debug for Payload<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        (**self).fmt(f)
    }
}

impl<T: Codec + Copy> From<std::vec::Vec<T>> for SharedSlice<T> {
    fn from(values: std::vec::Vec<T>) -> Self {
        Self::copy_from_slice(&values)
    }
}
impl<T: Codec + Copy> FromIterator<T> for SharedSlice<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        Self::copy_from_slice(&iter.into_iter().collect::<std::vec::Vec<_>>())
    }
}
impl<T: Codec + Copy> Default for SharedSlice<T> {
    fn default() -> Self {
        Self::copy_from_slice(&[])
    }
}
impl Default for SharedString {
    fn default() -> Self {
        Self::from("")
    }
}
impl cdk_rsx_collections::hylix::Key<[u8]> for SharedSlice<u8> {
    fn compare(&self, other: &[u8], storage: &dyn Storage) -> std::cmp::Ordering {
        let mut ordering = std::cmp::Ordering::Equal;
        checked(
            storage.read_with(self.bytes.block, 8, self.bytes.len, &mut |bytes| {
                ordering = bytes.cmp(other);
                Ok(())
            }),
        );
        ordering
    }
}
impl cdk_rsx_collections::hylix::Key<Self> for SharedSlice<u8> {
    fn compare(&self, other: &Self, storage: &dyn Storage) -> std::cmp::Ordering {
        let mut ordering = std::cmp::Ordering::Equal;
        checked(
            storage.read_with(other.bytes.block, 8, other.bytes.len, &mut |bytes| {
                ordering =
                    <Self as cdk_rsx_collections::hylix::Key<[u8]>>::compare(self, bytes, storage);
                Ok(())
            }),
        );
        ordering
    }
}
/// Helpers copy borrowed fixed scalar rows without exposing their snapshots as
/// mutable or owning stable carriers.
pub trait ReadOptionExt<T> {
    fn copied(self) -> Option<T>
    where
        T: Copy;
    fn cloned(self) -> Option<T>
    where
        T: Clone;
}
impl<T> ReadOptionExt<T> for Option<cdk_rsx_collections::hylix::Read<'_, T>> {
    fn copied(self) -> Option<T>
    where
        T: Copy,
    {
        self.map(|value| *value)
    }
    fn cloned(self) -> Option<T>
    where
        T: Clone,
    {
        self.map(|value| (*value).clone())
    }
}

#[cfg(test)]
mod carrier_tests {
    use super::*;
    use cdk_rsx_engine_hylix::{Arena, Result, using};
    use cdk_rsx_platform::memory::VecMemory;
    use std::cell::Cell;

    #[derive(Default)]
    struct Counts {
        allocations: Cell<usize>,
        frees: Cell<usize>,
        lengths: Cell<usize>,
        reads: Cell<usize>,
        writes: Cell<usize>,
    }
    struct Counted {
        arena: Arena<VecMemory>,
        counts: std::rc::Rc<Counts>,
    }
    impl Storage for Counted {
        fn frame_begin(&self, writable: bool) -> cdk_rsx_engine_hylix::Result<()> {
            self.arena.frame_begin(writable)
        }
        fn frame_finish(&mut self) -> cdk_rsx_engine_hylix::Result<()> {
            self.arena.frame_finish()
        }
        fn frame_discard(&self) {
            self.arena.frame_discard();
        }

        fn allocate(&mut self, len: u64) -> Result<Block> {
            self.counts
                .allocations
                .set(self.counts.allocations.get() + 1);
            self.arena.allocate(len)
        }
        fn deallocate(&mut self, block: Block) -> Result<()> {
            self.counts.frees.set(self.counts.frees.get() + 1);
            self.arena.deallocate(block)
        }
        fn resize(&mut self, block: Block, len: u64) -> Result<Block> {
            self.arena.resize(block, len)
        }
        fn len(&self, block: Block) -> Result<u64> {
            self.counts.lengths.set(self.counts.lengths.get() + 1);
            self.arena.len(block)
        }
        fn read(&self, block: Block, at: u64, out: &mut [u8]) -> Result<()> {
            self.counts.reads.set(self.counts.reads.get() + 1);
            self.arena.read(block, at, out)
        }
        fn read_with(
            &self,
            block: Block,
            at: u64,
            len: usize,
            visit: &mut dyn FnMut(&[u8]) -> Result<()>,
        ) -> Result<()> {
            self.counts.reads.set(self.counts.reads.get() + 1);
            self.arena.read_with(block, at, len, visit)
        }
        fn write(&mut self, block: Block, at: u64, bytes: &[u8]) -> Result<()> {
            self.counts.writes.set(self.counts.writes.get() + 1);
            self.arena.write(block, at, bytes)
        }
    }

    fn storage() -> (Counted, std::rc::Rc<Counts>) {
        let counts = std::rc::Rc::new(Counts::default());
        (
            Counted {
                arena: Arena::format(VecMemory::new(), [7; 32]).unwrap(),
                counts: counts.clone(),
            },
            counts,
        )
    }

    #[test]
    fn cold_cache_headers_do_not_embed_the_decoded_type() {
        assert_eq!(size_of::<Payload<[u64; 4096]>>(), size_of::<Payload<u8>>());
        assert_eq!(size_of::<Rc<[u64; 4096]>>(), size_of::<Rc<u8>>());
        assert_eq!(Payload::<[u64; 4096]>::SIZE, ByteBlock::SIZE);
        assert_eq!(Rc::<[u64; 4096]>::SIZE, Block::SIZE);
    }

    #[test]
    fn typed_caches_materialize_once_per_transient_alias_without_adding_owners() -> Result<()> {
        let (mut storage, counts) = storage();
        using(&mut storage, || {
            let record = Rc::new(SharedSlice::copy_from_slice(&[11u8, 22]));
            let payload = Payload::new(vec![5u64, 10, 15]);
            let record_bytes = cdk_rsx_engine_hylix::encode(&record);
            let payload_bytes = cdk_rsx_engine_hylix::encode(&payload);
            let record_alias = unsafe { record.snapshot_handle() };
            let payload_alias = unsafe { payload.snapshot_handle() };
            assert!(record.cache.get().is_none());
            assert!(payload.cache.get().is_none());
            assert!(record_alias.cache.get().is_none());
            assert!(payload_alias.cache.get().is_none());
            let before = (
                counts.reads.get(),
                counts.writes.get(),
                counts.allocations.get(),
            );
            let first_record = std::ptr::from_ref(&*record);
            assert_eq!(counts.reads.get(), before.0 + 1);
            assert_eq!(std::ptr::from_ref(&*record), first_record);
            assert_eq!(counts.reads.get(), before.0 + 1);
            assert_eq!(&**payload, &[5, 10, 15]);
            let first_payload = std::ptr::from_ref(&*payload);
            assert_eq!(std::ptr::from_ref(&*payload), first_payload);
            assert_eq!(counts.reads.get(), before.0 + 2);
            assert_ne!(std::ptr::from_ref(&*record_alias), first_record);
            assert_ne!(std::ptr::from_ref(&*payload_alias), first_payload);
            assert_eq!(counts.reads.get(), before.0 + 4);
            assert_eq!(counts.writes.get(), before.1);
            assert_eq!(
                counts.allocations.get(),
                before.2,
                "decoded caches allocate no stable owners"
            );
            assert_eq!(cdk_rsx_engine_hylix::encode(&record), record_bytes);
            assert_eq!(cdk_rsx_engine_hylix::encode(&payload), payload_bytes);
            drop((record_alias, payload_alias));
            assert_eq!(
                counts.frees.get(),
                0,
                "dropping a materialized alias cannot retire an edge"
            );
            assert_eq!(record.as_slice(), &[11, 22]);
            retire(record);
            retire(payload);
            assert_eq!(counts.frees.get(), counts.allocations.get());
            Ok(())
        })
    }

    #[test]
    fn immutable_lengths_and_identities_do_not_read_stable_memory() -> Result<()> {
        let (mut storage, counts) = storage();
        using(&mut storage, || {
            let bytes = Bytes::new(&[1, 2, 3]);
            let slice = SharedSlice::copy_from_slice(&[9u32, 17, u32::MAX]);
            let string = SharedString::from("persisted");
            let byte_snapshot = Bytes::decode(&cdk_rsx_engine_hylix::encode(&bytes))?;
            let slice_snapshot = SharedSlice::<u32>::decode(&cdk_rsx_engine_hylix::encode(&slice))?;
            let string_snapshot = SharedString::decode(&cdk_rsx_engine_hylix::encode(&string))?;
            let before = (counts.reads.get(), counts.writes.get());
            for _ in 0..4 {
                assert_eq!(bytes.len(), 3);
                assert_eq!(slice_snapshot.len(), 3);
                assert_eq!(string_snapshot.len(), 9);
                assert_eq!(bytes.identity(), byte_snapshot.identity());
                assert_eq!(slice.identity(), slice_snapshot.identity());
                assert_eq!(string.identity(), string_snapshot.identity());
            }
            assert_eq!((counts.reads.get(), counts.writes.get()), before);
            assert_eq!(counts.lengths.get(), 0);
            retire(bytes);
            retire(slice);
            retire(string);
            Ok(())
        })
    }

    #[test]
    fn scoped_materialization_uses_one_typed_cache_and_an_owned_call_buffer() -> Result<()> {
        let (mut storage, counts) = storage();
        let call_bytes = using(&mut storage, || {
            let value = SharedSlice::copy_from_slice(&[1u8, 0, 7, 255]);
            let reads = counts.reads.get();
            let call_bytes = value.to_transient();
            assert!(
                value.cache.get().is_none(),
                "owned DTO does not fill a second slice cache"
            );
            assert_eq!(counts.reads.get() - reads, 1);
            assert_eq!(value.as_slice(), &[1, 0, 7, 255]);
            assert_eq!(counts.reads.get() - reads, 2);
            assert_eq!(value.as_slice(), &[1, 0, 7, 255]);
            assert_eq!(counts.reads.get() - reads, 2, "temporary cache is reused");
            retire(value);
            Ok(call_bytes)
        })?;
        assert_eq!(
            call_bytes.as_ref(),
            &[1, 0, 7, 255],
            "native DTO survives the stable frame and owner retirement"
        );
        Ok(())
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct Inverted(u8);
    impl Codec for Inverted {
        const __CODEC_POLICY: [u8; 32] = CARRIER_POLICY;
        const SIZE: usize = 1;
        fn encode(&self, out: &mut [u8]) {
            out[0] = !self.0;
        }
        fn decode(bytes: &[u8]) -> Result<Self> {
            Ok(Self(!u8::decode(bytes)?))
        }
    }

    #[test]
    fn custom_bulk_codec_cannot_bypass_nonzero_slice_elements() {
        #[derive(Clone, Copy)]
        struct Zero;
        impl Codec for Zero {
            const __CODEC_POLICY: [u8; 32] = CARRIER_POLICY;
            const SIZE: usize = 0;
            fn encode(&self, _: &mut [u8]) {}
            fn decode(_: &[u8]) -> Result<Self> {
                Ok(Self)
            }
            fn with_encoded_slice<R>(_: &[Self], visit: impl FnOnce(&[u8]) -> R) -> R {
                visit(&[1])
            }
        }
        let (mut storage, counts) = storage();
        let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            using(&mut storage, || {
                SharedSlice::copy_from_slice(&[Zero]);
                Ok(())
            })
        }));
        assert!(failure.is_err());
        assert_eq!(
            counts.allocations.get(),
            0,
            "slice invariants reject before persistent allocation"
        );
    }

    #[test]
    fn typed_slice_uses_the_actual_codec_even_for_one_byte_elements() -> Result<()> {
        let (mut storage, _) = storage();
        using(&mut storage, || {
            let values = [Inverted(0), Inverted(17), Inverted(255)];
            let slice = SharedSlice::copy_from_slice(&values);
            let encoded = slice.bytes.read_with(|bytes| Ok(bytes.to_vec()));
            assert_eq!(encoded, [255, 238, 0]);
            assert_eq!(slice.as_slice(), values);
            // This custom Copy scalar owns no nested stable values.
            checked(cdk_rsx_engine_hylix::with_storage(|storage| {
                retire_bytes(storage, slice.bytes.block)
            }));
            Ok(())
        })
    }

    #[test]
    fn shared_bytes_reopen_and_retire_each_real_edge_once() -> Result<()> {
        let (mut storage, counts) = storage();
        let (body, peer, stale, block) = using(&mut storage, || {
            let body = SharedSlice::copy_from_slice(&[3u8, 1, 4, 1, 5]);
            let peer = body.share();
            assert_eq!(body.identity(), peer.identity());
            let stale = unsafe { body.snapshot_handle() };
            let block = body.bytes.block;
            Ok((body, peer, stale, block))
        })?;
        assert_eq!(counts.allocations.get(), 1);
        let image = storage.arena.into_memory();
        let mut storage = Counted {
            arena: Arena::open(image, [7; 32])?,
            counts: counts.clone(),
        };
        using(&mut storage, || {
            retire(body);
            assert_eq!(peer.as_slice(), &[3, 1, 4, 1, 5]);
            assert_eq!(counts.frees.get(), 0);
            retire(peer);
            Ok(())
        })?;
        assert_eq!(counts.frees.get(), 1);
        assert!(storage.arena.len(block).is_err());
        let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            using(&mut storage, || {
                stale.as_slice();
                Ok(())
            })
        }));
        assert!(
            failure.is_err(),
            "fresh materialization still validates stale generations"
        );
        Ok(())
    }

    #[test]
    fn payload_and_fixed_record_retire_nested_edges_only_after_the_final_share() -> Result<()> {
        let (mut storage, counts) = storage();
        using(&mut storage, || {
            let value = Rc::new(SharedSlice::copy_from_slice(&[11u8, 22]));
            let shared = value.share();
            assert_eq!(value.identity(), shared.identity());
            assert_eq!(
                Rc::<SharedSlice<u8>>::SIZE,
                Block::SIZE,
                "fixed records do not store a redundant length"
            );
            let payload = Payload::new(vec![5u64, 10, 15]);
            let payload_shared = payload.share();
            assert_eq!(payload.identity(), payload_shared.identity());
            retire(value);
            retire(payload);
            assert_eq!(counts.frees.get(), 0);
            assert_eq!(shared.as_slice(), &[11, 22]);
            assert_eq!(**payload_shared, [5, 10, 15]);
            retire(shared);
            assert_eq!(
                counts.frees.get(),
                2,
                "outer and nested fixed record owners retire once"
            );
            retire(payload_shared);
            assert_eq!(counts.frees.get(), counts.allocations.get());
            Ok(())
        })
    }
}

#[cfg(test)]
mod policy_tests {
    use super::{CARRIER_POLICY, carrier_policy};
    use cdk_rsx_engine_hylix::Codec;
    use cdk_rsx_memory_abi::CatalogSpec;
    use cdk_rsx_store::{Catalog, ChildSlot, ModuleMemory, catalog};

    const fn selected_carrier_policy(changed: bool) -> [u8; 32] {
        if changed {
            let mut wire = cdk_rsx::wire::WIRE_POLICY;
            wire[0] ^= 1;
            carrier_policy(wire)
        } else {
            CARRIER_POLICY
        }
    }

    #[cdk_rsx_store::memory(
        owner = crate::hylix::policy_tests,
        data = super::Payload<u64>,
        hylix,
        dependencies = [selected_carrier_policy(CHANGED)]
    )]
    struct Memory<const CHANGED: bool>;

    #[cdk_rsx_store::memory(
        owner = crate::hylix::policy_tests,
        data = (),
        children = ChildSlot<Memory<CHANGED>>,
        dependencies = [[0; 32]]
    )]
    struct Root<const CHANGED: bool>;

    #[test]
    fn changed_wire_interpretation_rejects_equal_size_carriers_through_the_root() {
        const CURRENT: Catalog = catalog::<Root<false>>();
        const CHANGED: Catalog = catalog::<Root<true>>();
        assert_eq!(CARRIER_POLICY, carrier_policy(cdk_rsx::wire::WIRE_POLICY));
        assert_ne!(CARRIER_POLICY, selected_carrier_policy(true));
        assert_eq!(
            Memory::<false>::HYLIX_SIZE,
            Some(super::Payload::<u64>::SIZE as u64)
        );
        assert_eq!(Memory::<false>::HYLIX_SIZE, Memory::<true>::HYLIX_SIZE);
        assert_eq!(
            Memory::<false>::physical_contract(),
            Memory::<true>::physical_contract()
        );
        assert_ne!(Memory::<false>::CONTRACT, Memory::<true>::CONTRACT);
        // The root's own declaration and bytes are identical. Only its child's
        // Wire dependency changes, and closed traversal must carry that change.
        assert_eq!(
            Root::<false>::physical_contract(),
            Root::<true>::physical_contract()
        );
        assert_eq!(Root::<false>::CONTRACT, Root::<true>::CONTRACT);
        assert_eq!(CURRENT.module_count(), 2);
        assert_eq!(CHANGED.module_count(), 2);
        assert_ne!(CURRENT.digest(&[]), CHANGED.digest(&[]));
    }
}
