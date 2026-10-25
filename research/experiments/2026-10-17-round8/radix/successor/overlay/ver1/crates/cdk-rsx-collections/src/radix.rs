//! A path-compressed byte radix map with adaptive private nodes.
//!
//! Keys use unsigned byte lexicographic order. `text.as_bytes()` keeps UTF-8
//! order; use unsigned `number.to_be_bytes()` when numeric order is wanted. Empty keys,
//! embedded zero bytes and keys that prefix other keys are ordinary keys.
use cdk_rsx_store::codec::{combine_schema, reference_depth_next};
use cdk_rsx_store::storage::{
    PrivateWrite, mutation, read_entire_block_with, read_private_block_with,
};
use cdk_rsx_store::{
    BlockId, Codec, Error, FixedCodec, ResourceId, ResourceMeta, Result, StoreId, StoreRead,
    StoreWrite,
};
use core::{marker::PhantomData, ops::Bound};

const KIND: u32 = 41;
const FORMAT: u64 = 0x5241_4449_5800_0004;
const HEADER: usize = 64;
const INLINE_PREFIX: usize = 16;
const MAX_VALUE: usize = 16_384;
const POOLED_VALUE_MAX: usize = 1024;
const _: () = {
    assert!(cdk_rsx_store::storage::PRIVATE_SLOT_ALIGNMENT.is_multiple_of(8));
    assert!(cdk_rsx_store::storage::ALLOCATION_ALIGNMENT.is_multiple_of(2));
    assert!((HEADER + 256 * 8) as u64 <= cdk_rsx_store::storage::MAX_PRIVATE_SLOT);
    assert!(POOLED_VALUE_MAX as u64 <= cdk_rsx_store::storage::MAX_PRIVATE_SLOT);
};

/// A persistent byte-keyed map. The key bound participates in its schema.
/// Values may contain ordinary Store handles, which retain their targets.
/// Fixed, reference-free object representations of at most sixteen bytes live
/// directly in their terminal nodes; other values use separate wire payloads.
///
/// The key bound also bounds traversal depth and temporary path storage. All
/// traversals are iterative, including a chain of terminal prefix keys.
///
/// Invalid bounds fail compilation even when a handle is encoded directly:
/// ```compile_fail
/// use cdk_rsx_collections::RadixMap;
/// use cdk_rsx_store::{Codec, ResourceId};
/// let map = RadixMap::<u64, 4097>::from_id(ResourceId::default());
/// map.encode_fixed(&mut [0; ResourceId::ENCODED_SIZE]).unwrap();
/// ```
/// ```compile_fail
/// use cdk_rsx_collections::RadixMap;
/// use cdk_rsx_store::{Codec, ResourceId, codec::BoundedBytes};
/// let map = RadixMap::<BoundedBytes<16385>>::from_id(ResourceId::default());
/// map.encode_object(&mut [0; ResourceId::ENCODED_SIZE]).unwrap();
/// ```
/// ```compile_fail
/// use cdk_rsx_collections::RadixMap;
/// use cdk_rsx_store::{Codec, ResourceId, Result};
/// struct BadWidth;
/// impl Codec for BadWidth {
///     const SCHEMA: u64 = 1;
///     const MAX_SIZE: usize = 8;
///     const FIXED_SIZE: Option<usize> = Some(16);
///     const REFERENCE_DEPTH: Option<u32> = Some(0);
///     fn encode(&self, _: &mut Vec<u8>) -> Result<()> { Ok(()) }
///     fn decode(_: &[u8]) -> Result<Self> { Ok(Self) }
/// }
/// let map = RadixMap::<BadWidth>::from_id(ResourceId::default());
/// map.encode_fixed(&mut [0; ResourceId::ENCODED_SIZE]).unwrap();
/// ```
pub struct RadixMap<V, const MAX_KEY: usize = 1024> {
    id: ResourceId,
    marker: PhantomData<fn() -> V>,
}
impl<V, const N: usize> Copy for RadixMap<V, N> {}
impl<V, const N: usize> Clone for RadixMap<V, N> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<V, const N: usize> core::fmt::Debug for RadixMap<V, N> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("RadixMap").field(&self.id).finish()
    }
}
impl<V, const N: usize> RadixMap<V, N> {
    pub const fn from_id(id: ResourceId) -> Self {
        Self {
            id,
            marker: PhantomData,
        }
    }
    pub const fn id(&self) -> ResourceId {
        self.id
    }
}
impl<V: Codec, const N: usize> Codec for RadixMap<V, N> {
    const SCHEMA: u64 = combine_schema(
        combine_schema(FORMAT, N as u64),
        combine_schema(
            combine_schema(ResourceId::SCHEMA, Self::VALUE_SCHEMA),
            Self::VALUE_LAYOUT,
        ),
    );
    const MAX_SIZE: usize = ResourceId::MAX_SIZE;
    const FIXED_SIZE: Option<usize> = Some(ResourceId::ENCODED_SIZE);
    const OBJECT_ALIGN: usize = ResourceId::OBJECT_ALIGN;
    const REFERENCE_DEPTH: Option<u32> = reference_depth_next(V::REFERENCE_DEPTH);
    const CONTRACT: cdk_rsx_store::codec::ContractId = {
        let hash = cdk_rsx_store::codec::ContractHash::codec(
            "radix-map",
            Self::SCHEMA,
            Self::MAX_SIZE,
            Self::REFERENCE_DEPTH,
        )
        .u64(FORMAT)
        .u64(N as u64)
        .child(ResourceId::CONTRACT)
        .child(V::CONTRACT);
        match Self::INLINE_VALUE_SIZE {
            Some(_) => hash.child(V::OBJECT_CONTRACT).finish(),
            None => hash.finish(),
        }
    };
    const OBJECT_CONTRACT: cdk_rsx_store::codec::ContractId = cdk_rsx_store::codec::object::hash(
        "radix-map-handle",
        Self::OBJECT_SIZE,
        Self::OBJECT_ALIGN,
    )
    .child(Self::CONTRACT)
    .child(ResourceId::OBJECT_CONTRACT)
    .finish();
    const VALIDATE: () = {
        cdk_rsx_store::codec::validate_codec::<V>();
        if let Some(size) = V::FIXED_SIZE {
            assert!(
                size <= V::MAX_SIZE,
                "RadixMap fixed value width exceeds its bound"
            );
        }
        assert!(N <= 4096, "RadixMap key bound exceeds 4096 bytes");
        assert!(
            V::MAX_SIZE <= MAX_VALUE,
            "RadixMap value bound exceeds 16384 bytes"
        );
    };
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        let () = Self::VALIDATE;
        self.id.encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        let () = Self::VALIDATE;
        Ok(Self::from_id(ResourceId::decode(bytes)?))
    }
    fn encode_fixed(&self, out: &mut [u8]) -> Result<()> {
        let () = Self::VALIDATE;
        self.id.encode_fixed(out)
    }
    fn encode_object(&self, out: &mut [u8]) -> Result<()> {
        self.encode_fixed(out)
    }
    fn decode_object(bytes: &[u8]) -> Result<Self> {
        Self::decode(bytes)
    }
    fn visit_references(&self, visitor: &mut dyn FnMut(ResourceId)) {
        visitor(self.id);
    }
}
impl<V: Codec, const N: usize> FixedCodec for RadixMap<V, N> {
    const SIZE: usize = ResourceId::ENCODED_SIZE;
}

// Pool slots are eight-byte aligned. The low three bits encode their complete
// initialized layout, so a child needs neither a public allocation header nor a
// preliminary fixed-header read. Zero is the absent link, never a live slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Link(u64);
impl Link {
    fn capacity(self) -> Result<usize> {
        match self.0 & 7 {
            0 => Ok(0),
            1 => Ok(4),
            2 => Ok(16),
            3 => Ok(64),
            4 => Ok(256),
            _ => Err(Error::Corrupt("radix node shape")),
        }
    }
    fn address(self) -> u64 {
        self.0 & !7
    }
    fn bytes(self) -> Result<usize> {
        Ok(node_bytes(self.capacity()?))
    }
}

// A child slot located in an admitted ancestor during this write traversal.
// Descendant edits cannot move the ancestor or change its child positions.
#[derive(Clone, Copy)]
struct Parent {
    link: Link,
    // Sparse slot index, or edge byte for a dense node. Dense descent need not
    // count earlier children just to remember their eventual decoded index.
    position: usize,
    offset: u64,
    child: Link,
}
impl Parent {
    fn new(link: Link, index: usize, edge: u8, child: Link) -> Result<Self> {
        let cap = link.capacity()?;
        let offset = HEADER
            + if cap == 256 {
                edge as usize * 8
            } else {
                cap + index * 8
            };
        Ok(Self {
            link,
            position: if cap == 256 { edge as usize } else { index },
            offset: offset as u64,
            child,
        })
    }
    fn index(self, node: &Node) -> usize {
        if self.link.0 & 7 == tag(256) {
            // The saved edge still occupies this admitted ancestor. Its sorted
            // vector position is needed only when an actual child is removed.
            node.children
                .partition_point(|(edge, _)| *edge < self.position as u8)
        } else {
            self.position
        }
    }
}
fn capacity(count: usize) -> usize {
    match count {
        0 => 0,
        1..=4 => 4,
        5..=16 => 16,
        17..=64 => 64,
        _ => 256,
    }
}
fn tag(cap: usize) -> u64 {
    match cap {
        0 => 0,
        4 => 1,
        16 => 2,
        64 => 3,
        256 => 4,
        _ => unreachable!(),
    }
}
fn node_bytes(cap: usize) -> usize {
    HEADER
        + if cap == 256 {
            cap * 8
        } else {
            (cap * 9 + 7) & !7
        }
}
fn u16_at(bytes: &[u8], at: usize) -> usize {
    u16::from_le_bytes(bytes[at..at + 2].try_into().unwrap()) as usize
}
fn u32_at(bytes: &[u8], at: usize) -> usize {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize
}
fn u64_at(bytes: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(bytes[at..at + 8].try_into().unwrap())
}
fn block_at(bytes: &[u8], at: usize) -> Option<BlockId> {
    let offset = u64_at(bytes, at);
    (offset != 0).then(|| BlockId {
        offset,
        incarnation: u64_at(bytes, at + 8),
    })
}
fn put_block(bytes: &mut [u8], at: usize, block: Option<BlockId>) {
    if let Some(block) = block {
        bytes[at..at + 8].copy_from_slice(&block.offset.to_le_bytes());
        bytes[at + 8..at + 16].copy_from_slice(&block.incarnation.to_le_bytes());
    }
}

// This field stays sixteen bytes. Its meaning is selected by the compiled value
// profile and included in the resource schema: small fixed reference-free values
// hold compiled object bytes here; all others hold an external descriptor.
// Ordinary allocations retain their generational BlockId; private slots use the low
// alignment bit and keep their initialized length in the second word. The
// separate terminal flag distinguishes absence from zero-width/all-zero values.
#[derive(Clone, Copy, Debug)]
struct ValueRef {
    location: u64,
    detail: u64,
}
impl ValueRef {
    fn from_inline(bytes: &[u8; 16]) -> Self {
        Self {
            location: u64_at(bytes, 0),
            detail: u64_at(bytes, 8),
        }
    }
    fn inline_bytes(self) -> [u8; 16] {
        let mut bytes = [0; 16];
        bytes[..8].copy_from_slice(&self.location.to_le_bytes());
        bytes[8..].copy_from_slice(&self.detail.to_le_bytes());
        bytes
    }
    fn pooled(self) -> bool {
        self.location & 1 != 0
    }
    fn address(self) -> u64 {
        self.location & !1
    }
    fn block(self) -> BlockId {
        BlockId {
            offset: self.location,
            incarnation: self.detail,
        }
    }
}
fn value_at(bytes: &[u8]) -> Option<ValueRef> {
    (bytes[4] != 0).then(|| ValueRef {
        location: u64_at(bytes, 8),
        detail: u64_at(bytes, 16),
    })
}
fn put_value(bytes: &mut [u8], value: Option<ValueRef>) {
    if let Some(value) = value {
        bytes[4] = 1;
        bytes[8..16].copy_from_slice(&value.location.to_le_bytes());
        bytes[16..24].copy_from_slice(&value.detail.to_le_bytes());
    }
}

enum EncodedValue {
    Inline(ValueRef),
    External {
        bytes: Vec<u8>,
        references: Vec<ResourceId>,
    },
}

#[derive(Debug)]
struct Node {
    prefix: Vec<u8>,
    overflow: Option<BlockId>,
    value: Option<ValueRef>,
    children: Vec<(u8, Link)>,
}
impl Node {
    fn leaf(prefix: &[u8], value: ValueRef) -> Self {
        Self {
            prefix: prefix.to_vec(),
            overflow: None,
            value: Some(value),
            children: Vec::new(),
        }
    }
}
struct Route {
    matched: usize,
    prefix_len: usize,
    value: Option<ValueRef>,
    child: Option<Link>,
}
enum MutationStep {
    Descend { parent: Parent, consumed: usize },
    Terminal(Option<ValueRef>),
    Structural { node: Node, matched: usize },
    Absent,
}

/// An owned transient traversal. It cannot be decoded from application bytes.
/// Every public step checks the Store identity, live resource and revision.
/// Save the last key and open a new cursor after mutation or an await.
pub struct RadixCursor<V: Codec, const N: usize = 1024> {
    map: RadixMap<V, N>,
    store: StoreId,
    revision: u64,
    stack: Vec<Frame>,
    key: Vec<u8>,
    lower: Bound<Vec<u8>>,
    upper: Bound<Vec<u8>>,
    done: bool,
}
struct Frame {
    node: Node,
    next_child: usize,
    value_done: bool,
    parent_len: usize,
}
fn copy_bound(bound: Bound<&[u8]>) -> Bound<Vec<u8>> {
    match bound {
        Bound::Included(k) => Bound::Included(k.to_vec()),
        Bound::Excluded(k) => Bound::Excluded(k.to_vec()),
        Bound::Unbounded => Bound::Unbounded,
    }
}
fn below(key: &[u8], bound: Bound<&[u8]>) -> bool {
    match bound {
        Bound::Included(k) => key < k,
        Bound::Excluded(k) => key <= k,
        Bound::Unbounded => false,
    }
}
fn above(key: &[u8], bound: Bound<&[u8]>) -> bool {
    match bound {
        Bound::Included(k) => key > k,
        Bound::Excluded(k) => key >= k,
        Bound::Unbounded => false,
    }
}
fn borrowed(bound: &Bound<Vec<u8>>) -> Bound<&[u8]> {
    match bound {
        Bound::Included(k) => Bound::Included(k),
        Bound::Excluded(k) => Bound::Excluded(k),
        Bound::Unbounded => Bound::Unbounded,
    }
}
fn prefix_end(prefix: &[u8]) -> Bound<Vec<u8>> {
    let mut end = prefix.to_vec();
    while let Some(last) = end.pop() {
        if last != 255 {
            end.push(last + 1);
            return Bound::Excluded(end);
        }
    }
    Bound::Unbounded
}

impl<V: Codec, const N: usize> RadixMap<V, N> {
    // Width zero is eligible: presence lives in the node header, not the bytes.
    const INLINE_VALUE_SIZE: Option<usize> = match (V::OBJECT_SIZE, V::REFERENCE_DEPTH) {
        (Some(size), Some(0)) if size <= 16 => Some(size),
        _ => None,
    };
    const VALUE_LAYOUT: u64 = match Self::INLINE_VALUE_SIZE {
        Some(size) => size as u64 + 1,
        None => 0,
    };
    const VALUE_SCHEMA: u64 = match Self::INLINE_VALUE_SIZE {
        Some(_) => cdk_rsx_store::codec::object::schema::<V>(),
        None => V::SCHEMA,
    };

    pub fn new<S: StoreWrite + ?Sized>(store: &mut S) -> Result<Self> {
        mutation(store, |store| {
            let () = Self::VALIDATE;
            let id = match Self::REFERENCE_DEPTH {
                Some(depth) => store.create_ranked(KIND, Self::SCHEMA, depth)?,
                None => store.create(KIND, Self::SCHEMA)?,
            };
            Ok(Self::from_id(id))
        })
    }
    pub fn open<S: StoreRead + ?Sized>(store: &S, id: ResourceId) -> Result<Self> {
        let map = Self::from_id(id);
        map.meta(store)?;
        Ok(map)
    }
    fn meta<S: StoreRead + ?Sized>(&self, store: &S) -> Result<ResourceMeta> {
        let () = Self::VALIDATE;
        let meta = store.meta(self.id)?;
        if meta.kind != KIND {
            return Err(Error::WrongKind);
        }
        if meta.schema != Self::SCHEMA {
            return Err(Error::SchemaMismatch);
        }
        if meta.root.is_some() || (meta.len == 0) != (meta.aux[0] == 0) {
            return Err(Error::Corrupt("radix descriptor"));
        }
        Ok(meta)
    }
    fn check_key(key: &[u8]) -> Result<()> {
        if key.len() > N {
            Err(Error::InvalidInput("radix key exceeds its declared bound"))
        } else {
            Ok(())
        }
    }
    pub fn len<S: StoreRead + ?Sized>(&self, store: &S) -> Result<u64> {
        Ok(self.meta(store)?.len)
    }
    pub fn is_empty<S: StoreRead + ?Sized>(&self, store: &S) -> Result<bool> {
        Ok(self.len(store)? == 0)
    }
    pub fn dispose<S: StoreWrite + ?Sized>(&self, store: &mut S) -> Result<()> {
        mutation(store, |store| {
            self.meta(store)?;
            store.dispose(self.id)
        })
    }
    /// Overlong exact queries are absent; they do not violate the stored-key bound.
    pub fn contains_key<S: StoreRead + ?Sized>(&self, store: &S, key: &[u8]) -> Result<bool> {
        Ok(self.find(store, key)?.is_some())
    }
    pub fn get<S: StoreRead + ?Sized>(&self, store: &S, key: &[u8]) -> Result<Option<V>> {
        self.find(store, key)?
            .map(|value| self.value(store, value))
            .transpose()
    }
    fn with_node<S: StoreRead + ?Sized, T>(
        &self,
        store: &S,
        link: Link,
        f: impl FnOnce(&[u8], usize) -> Result<T>,
    ) -> Result<T> {
        let cap = link.capacity()?;
        // SAFETY: callers first admit this typed resource. Links originate only
        // from its metadata or initialized nodes, remain private, and are used
        // within that read or after cursor revision validation. Their tag gives
        // the exact initialized slot length allocated by alloc_node.
        unsafe {
            read_private_block_with(store, self.id, link.address(), 0, link.bytes()?, |bytes| {
                if u16_at(bytes, 0) > N || u16_at(bytes, 2) > cap {
                    return Err(Error::Corrupt("radix node bounds"));
                }
                f(bytes, cap)
            })
        }
    }
    fn read_prefix<S: StoreRead + ?Sized>(&self, store: &S, bytes: &[u8]) -> Result<Vec<u8>> {
        let len = u16_at(bytes, 0);
        let inline = len.min(INLINE_PREFIX);
        let mut prefix = bytes[40..40 + inline].to_vec();
        if len > INLINE_PREFIX {
            let block = block_at(bytes, 24).ok_or(Error::Corrupt("radix prefix missing"))?;
            read_entire_block_with(store, self.id, block, |suffix| {
                if suffix.len() != len - INLINE_PREFIX {
                    return Err(Error::Corrupt("radix prefix length"));
                }
                prefix.extend_from_slice(suffix);
                Ok(())
            })?;
        }
        Ok(prefix)
    }
    fn route<S: StoreRead + ?Sized>(&self, store: &S, link: Link, rest: &[u8]) -> Result<Route> {
        self.with_node(store, link, |bytes, cap| {
            let len = u16_at(bytes, 0);
            let inline = len.min(INLINE_PREFIX);
            let mut matched = rest
                .iter()
                .zip(&bytes[40..40 + inline])
                .take_while(|(a, b)| a == b)
                .count();
            if matched == inline && len > inline && rest.len() > inline {
                let block = block_at(bytes, 24).ok_or(Error::Corrupt("radix prefix missing"))?;
                matched += read_entire_block_with(store, self.id, block, |suffix| {
                    if suffix.len() != len - inline {
                        return Err(Error::Corrupt("radix prefix length"));
                    }
                    Ok(rest[inline..]
                        .iter()
                        .zip(suffix)
                        .take_while(|(a, b)| a == b)
                        .count())
                })?;
            }
            let child = if matched == len && rest.len() > len {
                let byte = rest[len];
                if cap == 256 {
                    let raw = u64_at(bytes, HEADER + byte as usize * 8);
                    (raw != 0).then_some(Link(raw))
                } else {
                    let count = u16_at(bytes, 2);
                    bytes[HEADER..HEADER + count]
                        .binary_search(&byte)
                        .ok()
                        .map(|i| Link(u64_at(bytes, HEADER + cap + i * 8)))
                }
            } else {
                None
            };
            Ok(Route {
                matched,
                prefix_len: len,
                value: value_at(bytes),
                child,
            })
        })
    }
    fn find<S: StoreRead + ?Sized>(&self, store: &S, key: &[u8]) -> Result<Option<ValueRef>> {
        let meta = self.meta(store)?;
        if key.len() > N || meta.len == 0 {
            return Ok(None);
        }
        let mut link = Link(meta.aux[0]);
        let mut position = 0;
        loop {
            let node = self.route(store, link, &key[position..])?;
            if node.matched != node.prefix_len {
                return Ok(None);
            }
            position += node.prefix_len;
            if position == key.len() {
                return Ok(node.value);
            }
            match node.child {
                Some(child) => {
                    position += 1;
                    link = child;
                }
                None => return Ok(None),
            }
        }
    }
    pub fn longest_prefix<S: StoreRead + ?Sized>(
        &self,
        store: &S,
        key: &[u8],
    ) -> Result<Option<(Vec<u8>, V)>> {
        // Queries may exceed MAX_KEY: only stored keys obey the declared bound.
        let meta = self.meta(store)?;
        if meta.len == 0 {
            return Ok(None);
        }
        let mut link = Link(meta.aux[0]);
        let mut position = 0;
        let mut found = None;
        loop {
            let node = self.route(store, link, &key[position..])?;
            if node.matched != node.prefix_len {
                break;
            }
            position += node.prefix_len;
            if let Some(value) = node.value {
                found = Some((position, value));
            }
            if position == key.len() {
                break;
            }
            match node.child {
                Some(child) => {
                    position += 1;
                    link = child;
                }
                None => break,
            }
        }
        found
            .map(|(len, value)| Ok((key[..len].to_vec(), self.value(store, value)?)))
            .transpose()
    }
    fn own_node(
        bytes: &[u8],
        cap: usize,
        prefix: impl FnOnce() -> Result<Vec<u8>>,
    ) -> Result<Node> {
        let count = u16_at(bytes, 2);
        let mut children = Vec::with_capacity(count);
        if cap == 256 {
            for byte in 0..256 {
                let raw = u64_at(bytes, HEADER + byte * 8);
                if raw != 0 {
                    children.push((byte as u8, Link(raw)));
                }
            }
            if children.len() != count {
                return Err(Error::Corrupt("radix dense count"));
            }
        } else {
            for i in 0..count {
                children.push((bytes[HEADER + i], Link(u64_at(bytes, HEADER + cap + i * 8))));
            }
        }
        Ok(Node {
            prefix: prefix()?,
            overflow: block_at(bytes, 24),
            value: value_at(bytes),
            children,
        })
    }
    fn load<S: StoreRead + ?Sized>(&self, store: &S, link: Link) -> Result<Node> {
        self.with_node(store, link, |bytes, cap| {
            Self::own_node(bytes, cap, || self.read_prefix(store, bytes))
        })
    }
    // One node request returns only owned routing scalars unless this mutation
    // changes its structure. Even an overflow prefix is compared while lent.
    fn mutation_step<const INSERT: bool, S: StoreRead + ?Sized>(
        &self,
        store: &S,
        link: Link,
        rest: &[u8],
    ) -> Result<MutationStep> {
        self.with_node(store, link, |bytes, cap| {
            let len = u16_at(bytes, 0);
            let inline = &bytes[40..40 + len.min(INLINE_PREFIX)];
            let inspect = |suffix: &[u8]| {
                let matched = rest
                    .iter()
                    .zip(inline.iter().chain(suffix))
                    .take_while(|(a, b)| a == b)
                    .count();
                let value = value_at(bytes);
                let structural = || {
                    Ok(MutationStep::Structural {
                        node: Self::own_node(bytes, cap, || {
                            let mut prefix = Vec::with_capacity(len);
                            prefix.extend_from_slice(inline);
                            prefix.extend_from_slice(suffix);
                            Ok(prefix)
                        })?,
                        matched,
                    })
                };
                if matched != len {
                    return if INSERT {
                        structural()
                    } else {
                        Ok(MutationStep::Absent)
                    };
                }
                if rest.len() == len {
                    return if INSERT || u16_at(bytes, 2) >= 2 {
                        Ok(MutationStep::Terminal(value))
                    } else if value.is_none() {
                        Ok(MutationStep::Absent)
                    } else {
                        structural()
                    };
                }
                let edge = rest[len];
                let child = if cap == 256 {
                    let raw = u64_at(bytes, HEADER + edge as usize * 8);
                    (raw != 0).then_some((0, Link(raw)))
                } else {
                    bytes[HEADER..HEADER + u16_at(bytes, 2)]
                        .binary_search(&edge)
                        .ok()
                        .map(|index| (index, Link(u64_at(bytes, HEADER + cap + index * 8))))
                };
                match child {
                    Some((index, child)) => Ok(MutationStep::Descend {
                        parent: Parent::new(link, index, edge, child)?,
                        consumed: len + 1,
                    }),
                    None if INSERT => structural(),
                    None => Ok(MutationStep::Absent),
                }
            };
            if len > INLINE_PREFIX {
                let block = block_at(bytes, 24).ok_or(Error::Corrupt("radix prefix missing"))?;
                read_entire_block_with(store, self.id, block, |suffix| {
                    if suffix.len() != len - INLINE_PREFIX {
                        return Err(Error::Corrupt("radix prefix length"));
                    }
                    inspect(suffix)
                })
            } else {
                inspect(&[])
            }
        })
    }
    fn write_value<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        link: Link,
        value: Option<ValueRef>,
    ) -> Result<()> {
        let mut bytes = [0; 24];
        put_value(&mut bytes, value);
        // SAFETY: the terminal came from this admitted write traversal; its
        // live slot and initialized header cannot move before this write.
        // All lent bytes ended before retaining/releasing values or mutation.
        unsafe {
            store.write_private_blocks(
                self.id,
                &[PrivateWrite {
                    address: link.address(),
                    offset: 4,
                    data: &bytes[4..],
                }],
                None,
            )
        }
    }
    fn encode_node(node: &Node, cap: usize) -> Vec<u8> {
        let mut bytes = vec![0; node_bytes(cap)];
        bytes[..2].copy_from_slice(&(node.prefix.len() as u16).to_le_bytes());
        bytes[2..4].copy_from_slice(&(node.children.len() as u16).to_le_bytes());
        put_value(&mut bytes, node.value);
        put_block(&mut bytes, 24, node.overflow);
        let n = node.prefix.len().min(INLINE_PREFIX);
        bytes[40..40 + n].copy_from_slice(&node.prefix[..n]);
        for (i, (key, link)) in node.children.iter().enumerate() {
            let at = if cap == 256 {
                HEADER + *key as usize * 8
            } else {
                bytes[HEADER + i] = *key;
                HEADER + cap + i * 8
            };
            bytes[at..at + 8].copy_from_slice(&link.0.to_le_bytes());
        }
        bytes
    }
    fn alloc_node<S: StoreWrite + ?Sized>(&self, store: &mut S, node: &mut Node) -> Result<Link> {
        if node.prefix.len() > INLINE_PREFIX && node.overflow.is_none() {
            node.overflow = Some(store.alloc_initialized(
                self.id,
                (node.prefix.len() - INLINE_PREFIX) as u64,
                &node.prefix[INLINE_PREFIX..],
            )?);
        }
        let cap = capacity(node.children.len());
        let bytes = Self::encode_node(node, cap);
        let address = store.alloc_private(self.id, bytes.len() as u64, &bytes)?;
        Ok(Link(address | tag(cap)))
    }
    fn free_node<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        link: Link,
        node: &Node,
    ) -> Result<()> {
        if let Some(prefix) = node.overflow {
            store.free(self.id, prefix)?;
        } // SAFETY: current private link is removed or replaced before publication.
        unsafe { store.free_private_slot(self.id, link.address()) }
    }
    fn save<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        link: Link,
        node: &mut Node,
    ) -> Result<Link> {
        if node.prefix.len() > INLINE_PREFIX && node.overflow.is_none() {
            node.overflow = Some(store.alloc_initialized(
                self.id,
                (node.prefix.len() - INLINE_PREFIX) as u64,
                &node.prefix[INLINE_PREFIX..],
            )?);
        }
        let old_cap = link.capacity()?; // Keep spare child capacity on ordinary removal; compression still removes unary nodes.
        if node.children.len() <= old_cap {
            let bytes = Self::encode_node(node, old_cap); // SAFETY: caller owns this live slot and no borrowed payload survives.
            unsafe {
                store.write_private_blocks(
                    self.id,
                    &[PrivateWrite {
                        address: link.address(),
                        offset: 0,
                        data: &bytes,
                    }],
                    None,
                )?;
            }
            Ok(link)
        } else {
            let next = self.alloc_node(store, node)?; // Prefix/value allocations transfer; only the old structural slot is released.
            unsafe {
                store.free_private_slot(self.id, link.address())?;
            }
            Ok(next)
        }
    }
    fn set_prefix<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        node: &mut Node,
        prefix: Vec<u8>,
    ) -> Result<()> {
        if let Some(old) = node.overflow.take() {
            store.free(self.id, old)?;
        }
        node.prefix = prefix;
        Ok(())
    }
    fn alloc_value<S: StoreWrite + ?Sized>(&self, store: &mut S, bytes: &[u8]) -> Result<ValueRef> {
        if bytes.len() <= POOLED_VALUE_MAX {
            let capacity = bytes.len().next_power_of_two().max(64);
            let address = store.alloc_private(self.id, capacity as u64, bytes)?;
            Ok(ValueRef {
                location: address | 1,
                detail: bytes.len() as u64,
            })
        } else {
            let block = store.alloc_initialized(self.id, bytes.len() as u64, bytes)?;
            Ok(ValueRef {
                location: block.offset,
                detail: block.incarnation,
            })
        }
    }
    fn with_value<S: StoreRead + ?Sized, T>(
        &self,
        store: &S,
        value: ValueRef,
        decode: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        if value.pooled() {
            if !(8..=POOLED_VALUE_MAX as u64).contains(&value.detail) {
                return Err(Error::Corrupt("radix private value length"));
            }
            let len = value.detail as usize;
            // SAFETY: this descriptor came from an initialized node of the
            // admitted resource. Its private value slot is live until mutation,
            // and cursor callers revalidate revision before using saved nodes.
            // alloc_value initializes its complete size class; detail records
            // the actual encoded prefix within it. Borrowed bytes cannot escape.
            unsafe { read_private_block_with(store, self.id, value.address(), 0, len, decode) }
        } else {
            read_entire_block_with(store, self.id, value.block(), decode)
        }
    }
    fn value<S: StoreRead + ?Sized>(&self, store: &S, value: ValueRef) -> Result<V> {
        if let Some(size) = Self::INLINE_VALUE_SIZE {
            let bytes = value.inline_bytes();
            return V::decode_object(&bytes[..size]);
        }
        self.with_value(store, value, |bytes| {
            let (len, count) = value_header::<V>(bytes)?;
            V::decode(
                &bytes[8 + count * ResourceId::ENCODED_SIZE
                    ..8 + count * ResourceId::ENCODED_SIZE + len],
            )
        })
    }
    fn release_value<S: StoreWrite + ?Sized>(&self, store: &mut S, value: ValueRef) -> Result<()> {
        if Self::INLINE_VALUE_SIZE.is_some() {
            return Ok(());
        }
        let references = self.with_value(store, value, |bytes| {
            let (_, count) = value_header::<V>(bytes)?;
            (0..count)
                .map(|i| {
                    ResourceId::decode(
                        &bytes[8 + i * ResourceId::ENCODED_SIZE
                            ..8 + (i + 1) * ResourceId::ENCODED_SIZE],
                    )
                })
                .collect::<Result<Vec<_>>>()
        })?;
        for reference in references {
            store.release(self.id, reference)?;
        }
        if value.pooled() {
            // SAFETY: this private descriptor belongs to the admitted resource;
            // the caller removes/replaces its node reference before publication.
            // The payload callback above has ended and no bytes remain borrowed.
            unsafe { store.free_private_slot(self.id, value.address()) }
        } else {
            store.free(self.id, value.block())
        }
    }
    fn encode_value(value: &V) -> Result<EncodedValue> {
        let () = Self::VALIDATE;
        if let Some(size) = Self::INLINE_VALUE_SIZE {
            let mut bytes = [0; 16];
            value.encode_object(&mut bytes[..size])?;
            return Ok(EncodedValue::Inline(ValueRef::from_inline(&bytes)));
        }
        let mut payload = Vec::new();
        value.encode(&mut payload)?;
        if payload.len() > V::MAX_SIZE {
            return Err(Error::Codec("radix value exceeds codec bound"));
        }
        let mut references = Vec::new();
        value.visit_references(&mut |id| references.push(id));
        if references.len() > V::MAX_SIZE / ResourceId::ENCODED_SIZE {
            return Err(Error::Codec(
                "radix reference identities exceed codec bound",
            ));
        }
        let mut bytes =
            Vec::with_capacity(8 + references.len() * ResourceId::ENCODED_SIZE + payload.len());
        bytes.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        bytes.extend_from_slice(&(references.len() as u32).to_le_bytes());
        for reference in &references {
            reference.encode(&mut bytes)?;
        }
        bytes.extend_from_slice(&payload);
        Ok(EncodedValue::External { bytes, references })
    }
    pub fn put<S: StoreWrite + ?Sized>(&self, store: &mut S, key: &[u8], value: V) -> Result<()> {
        self.insert(store, key, value).map(|_| ())
    }
    /// Overwrite without decoding the old value; return true for a new key.
    pub fn insert<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        key: &[u8],
        value: V,
    ) -> Result<bool> {
        Self::check_key(key)?;
        let encoded = Self::encode_value(&value)?;
        mutation(store, |store| {
            let mut meta = self.meta(store)?;
            let value = match encoded {
                EncodedValue::Inline(value) => value,
                EncodedValue::External { bytes, references } => {
                    for reference in references {
                        store.retain(self.id, reference)?;
                    }
                    self.alloc_value(store, &bytes)?
                }
            };
            if meta.len == 0 {
                let mut node = Node::leaf(key, value);
                meta.aux[0] = self.alloc_node(store, &mut node)?.0;
                meta.len = 1;
                store.set_meta(self.id, meta)?;
                return Ok(true);
            }
            let mut link = Link(meta.aux[0]);
            let mut position = 0;
            let mut parent = None;
            loop {
                let (mut node, common) =
                    match self.mutation_step::<true, _>(store, link, &key[position..])? {
                        MutationStep::Descend {
                            parent: next,
                            consumed,
                        } => {
                            position += consumed;
                            parent = Some(next);
                            link = next.child;
                            continue;
                        }
                        MutationStep::Terminal(old) => {
                            let inserted = old.is_none();
                            if let Some(old) = old {
                                self.release_value(store, old)?;
                            }
                            self.write_value(store, link, Some(value))?;
                            if inserted {
                                meta.len += 1;
                            }
                            store.set_meta(self.id, meta)?;
                            return Ok(inserted);
                        }
                        MutationStep::Structural { node, matched } => (node, matched),
                        MutationStep::Absent => unreachable!("insertion always locates a position"),
                    };
                if common != node.prefix.len() {
                    let old_edge = node.prefix[common];
                    let old_prefix = node.prefix[..common].to_vec();
                    let tail = node.prefix[common + 1..].to_vec();
                    self.set_prefix(store, &mut node, tail)?;
                    let child = self.save(store, link, &mut node)?;
                    let mut branch = Node {
                        prefix: old_prefix,
                        overflow: None,
                        value: None,
                        children: vec![(old_edge, child)],
                    };
                    position += common;
                    if position == key.len() {
                        branch.value = Some(value);
                    } else {
                        let mut leaf = Node::leaf(&key[position + 1..], value);
                        let new = self.alloc_node(store, &mut leaf)?;
                        branch.children.push((key[position], new));
                        branch.children.sort_unstable_by_key(|(byte, _)| *byte);
                    }
                    let replacement = self.alloc_node(store, &mut branch)?;
                    self.replace_link(store, &mut meta, parent, replacement)?;
                    meta.len += 1;
                    store.set_meta(self.id, meta)?;
                    return Ok(true);
                }
                position += common;
                let edge = key[position];
                position += 1;
                // The borrowed step proved this edge absent. Only this
                // structural insertion needs the complete child vector.
                let index = node.children.partition_point(|(byte, _)| *byte < edge);
                let mut leaf = Node::leaf(&key[position..], value);
                let child = self.alloc_node(store, &mut leaf)?;
                node.children.insert(index, (edge, child));
                let replacement = self.save(store, link, &mut node)?;
                self.replace_link(store, &mut meta, parent, replacement)?;
                meta.len += 1;
                store.set_meta(self.id, meta)?;
                return Ok(true);
            }
        })
    }
    fn replace_link<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        meta: &mut ResourceMeta,
        parent: Option<Parent>,
        replacement: Link,
    ) -> Result<()> {
        match parent {
            None => meta.aux[0] = replacement.0,
            Some(parent) if parent.child == replacement => {}
            Some(parent) => {
                // SAFETY: traversal captured this initialized slot and old
                // child from a live ancestor. Only descendants have changed;
                // no callback or borrowed bytes survive those changes. A
                // structural link is private, not a ResourceId ownership edge.
                unsafe {
                    store.write_private_blocks(
                        self.id,
                        &[PrivateWrite {
                            address: parent.link.address(),
                            offset: parent.offset,
                            data: &replacement.0.to_le_bytes(),
                        }],
                        None,
                    )?;
                }
            }
        }
        Ok(())
    }
    pub fn swap<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        key: &[u8],
        value: V,
    ) -> Result<Option<V>> {
        let previous = self.get(store, key)?;
        self.put(store, key, value)?;
        Ok(previous)
    }
    pub fn edit<S: StoreWrite + ?Sized, T>(
        &self,
        store: &mut S,
        key: &[u8],
        edit: impl FnOnce(&mut V) -> Result<T>,
    ) -> Result<T> {
        let mut value = self.get(store, key)?.ok_or(Error::NotFound)?;
        let result = edit(&mut value)?;
        self.put(store, key, value)?;
        Ok(result)
    }
    pub fn take<S: StoreWrite + ?Sized>(&self, store: &mut S, key: &[u8]) -> Result<Option<V>> {
        let previous = self.get(store, key)?;
        if previous.is_some() {
            self.remove(store, key)?;
        }
        Ok(previous)
    }
    pub fn remove<S: StoreWrite + ?Sized>(&self, store: &mut S, key: &[u8]) -> Result<bool> {
        mutation(store, |store| {
            let mut meta = self.meta(store)?;
            if key.len() > N || meta.len == 0 {
                return Ok(false);
            }
            let mut link = Link(meta.aux[0]);
            let mut position = 0;
            let mut parents = Vec::new();
            let mut node = loop {
                match self.mutation_step::<false, _>(store, link, &key[position..])? {
                    MutationStep::Descend { parent, consumed } => {
                        position += consumed;
                        parents.push(parent);
                        link = parent.child;
                    }
                    MutationStep::Terminal(Some(value)) => {
                        // Two or more children remain: only terminal presence
                        // changes, so no prefix or child array needs repair.
                        self.release_value(store, value)?;
                        self.write_value(store, link, None)?;
                        meta.len -= 1;
                        store.set_meta(self.id, meta)?;
                        return Ok(true);
                    }
                    MutationStep::Structural { node, .. } => break node,
                    MutationStep::Terminal(None) | MutationStep::Absent => return Ok(false),
                }
            };
            let Some(value) = node.value.take() else {
                return Ok(false);
            };
            self.release_value(store, value)?;
            meta.len -= 1;
            loop {
                let replacement = if node.value.is_none() && node.children.is_empty() {
                    self.free_node(store, link, &node)?;
                    None
                } else if node.value.is_none() && node.children.len() == 1 {
                    let (edge, child_link) = node.children[0];
                    let mut child = self.load(store, child_link)?;
                    let mut prefix = node.prefix.clone();
                    prefix.push(edge);
                    prefix.extend_from_slice(&child.prefix);
                    self.set_prefix(store, &mut child, prefix)?;
                    let replacement = self.save(store, child_link, &mut child)?;
                    self.free_node(store, link, &node)?;
                    Some(replacement)
                } else {
                    Some(self.save(store, link, &mut node)?)
                };
                match parents.pop() {
                    None => {
                        meta.aux[0] = replacement.map_or(0, |link| link.0);
                        break;
                    }
                    Some(parent) => match replacement {
                        Some(replacement) => {
                            self.replace_link(store, &mut meta, Some(parent), replacement)?;
                            break;
                        }
                        None => {
                            let mut parent_node = self.load(store, parent.link)?;
                            let index = parent.index(&parent_node);
                            parent_node.children.remove(index);
                            link = parent.link;
                            node = parent_node;
                        }
                    },
                }
            }
            store.set_meta(self.id, meta)?;
            Ok(true)
        })
    }
    /// Remove at most `budget` entries. Work is bounded by this count and MAX_KEY;
    /// callers repeat across messages when clearing a large map.
    pub fn clear<S: StoreWrite + ?Sized>(&self, store: &mut S, budget: usize) -> Result<usize> {
        mutation(store, |store| {
            let mut removed = 0;
            while removed < budget {
                let key = {
                    let mut cursor = self.cursor(store, Bound::Unbounded, Bound::Unbounded)?;
                    let Some(key) = cursor.next_key(store)? else {
                        break;
                    };
                    key
                };
                self.remove(store, &key)?;
                removed += 1;
            }
            Ok(removed)
        })
    }
    pub fn first<S: StoreRead + ?Sized>(&self, store: &S) -> Result<Option<(Vec<u8>, V)>> {
        self.cursor(store, Bound::Unbounded, Bound::Unbounded)?
            .next(store)
    }
    pub fn last<S: StoreRead + ?Sized>(&self, store: &S) -> Result<Option<(Vec<u8>, V)>> {
        let meta = self.meta(store)?;
        if meta.len == 0 {
            return Ok(None);
        }
        let mut link = Link(meta.aux[0]);
        let mut key = Vec::new();
        loop {
            let node = self.load(store, link)?;
            key.extend_from_slice(&node.prefix);
            match node.children.last() {
                Some((edge, child)) => {
                    key.push(*edge);
                    link = *child;
                }
                None => {
                    return Ok(Some((
                        key,
                        self.value(store, node.value.ok_or(Error::Corrupt("radix empty leaf"))?)?,
                    )));
                }
            }
        }
    }
    pub fn cursor<S: StoreRead + ?Sized>(
        &self,
        store: &S,
        lower: Bound<&[u8]>,
        upper: Bound<&[u8]>,
    ) -> Result<RadixCursor<V, N>> {
        let meta = self.meta(store)?;
        let mut cursor = RadixCursor {
            map: *self,
            store: store.store_id(),
            revision: meta.revision,
            stack: Vec::new(),
            key: Vec::new(),
            lower: copy_bound(lower),
            upper: copy_bound(upper),
            done: false,
        };
        if meta.len != 0 {
            cursor.push(store, Link(meta.aux[0]), 0)?;
        }
        Ok(cursor)
    }
    pub fn prefix_cursor<S: StoreRead + ?Sized>(
        &self,
        store: &S,
        prefix: &[u8],
    ) -> Result<RadixCursor<V, N>> {
        let upper = prefix_end(prefix);
        self.cursor(store, Bound::Included(prefix), borrowed(&upper))
    }
    pub fn range<S: StoreRead + ?Sized>(
        &self,
        store: &S,
        lower: Bound<&[u8]>,
        upper: Bound<&[u8]>,
        limit: usize,
    ) -> Result<Vec<(Vec<u8>, V)>> {
        let mut cursor = self.cursor(store, lower, upper)?;
        let mut out = Vec::new();
        while out.len() < limit {
            match cursor.next_admitted(store)? {
                Some(value) => out.push(value),
                None => break,
            }
        }
        Ok(out)
    }
    pub fn page<S: StoreRead + ?Sized>(
        &self,
        store: &S,
        after: Option<&[u8]>,
        limit: usize,
    ) -> Result<Vec<(Vec<u8>, V)>> {
        self.range(
            store,
            after.map_or(Bound::Unbounded, Bound::Excluded),
            Bound::Unbounded,
            limit,
        )
    }
    pub fn prefix<S: StoreRead + ?Sized>(
        &self,
        store: &S,
        prefix: &[u8],
        after: Option<&[u8]>,
        limit: usize,
    ) -> Result<Vec<(Vec<u8>, V)>> {
        let lower = match after {
            Some(after) if after >= prefix => Bound::Excluded(after),
            _ => Bound::Included(prefix),
        };
        let upper = prefix_end(prefix);
        self.range(store, lower, borrowed(&upper), limit)
    }
}
fn value_header<V: Codec>(bytes: &[u8]) -> Result<(usize, usize)> {
    if bytes.len() < 8 {
        return Err(Error::Corrupt("radix value header"));
    }
    let len = u32_at(bytes, 0);
    let count = u32_at(bytes, 4);
    if len > V::MAX_SIZE
        || count > V::MAX_SIZE / ResourceId::ENCODED_SIZE
        || 8 + count * ResourceId::ENCODED_SIZE + len != bytes.len()
    {
        return Err(Error::Corrupt("radix value bounds"));
    }
    Ok((len, count))
}
impl<V: Codec, const N: usize> RadixCursor<V, N> {
    fn check<S: StoreRead + ?Sized>(&self, store: &S) -> Result<()> {
        if self.store != store.store_id() {
            return Err(Error::WrongStore);
        }
        if self.map.meta(store)?.revision != self.revision {
            return Err(Error::StaleCursor);
        }
        Ok(())
    }
    fn push<S: StoreRead + ?Sized>(
        &mut self,
        store: &S,
        link: Link,
        parent_len: usize,
    ) -> Result<()> {
        if self.stack.len() > N {
            return Err(Error::Corrupt("radix depth"));
        }
        let node = self.map.load(store, link)?;
        if self.key.len() + node.prefix.len() > N {
            return Err(Error::Corrupt("radix key depth"));
        }
        self.key.extend_from_slice(&node.prefix);
        self.stack.push(Frame {
            node,
            next_child: 0,
            value_done: false,
            parent_len,
        });
        Ok(())
    }
    fn next_payload<S: StoreRead + ?Sized, const WITH_KEY: bool>(
        &mut self,
        store: &S,
    ) -> Result<Option<(Vec<u8>, ValueRef)>> {
        if self.done {
            return Ok(None);
        }
        loop {
            let Some(frame) = self.stack.last_mut() else {
                self.done = true;
                return Ok(None);
            };
            if above(&self.key, borrowed(&self.upper)) {
                self.done = true;
                return Ok(None);
            }
            if !frame.value_done {
                frame.value_done = true;
                if let Some(value) = frame.node.value {
                    if !below(&self.key, borrowed(&self.lower)) {
                        let key = if WITH_KEY {
                            self.key.clone()
                        } else {
                            Vec::new()
                        };
                        return Ok(Some((key, value)));
                    }
                }
            }
            if frame.next_child < frame.node.children.len() {
                let (edge, child) = frame.node.children[frame.next_child];
                frame.next_child += 1;
                let parent_len = self.key.len();
                self.key.push(edge);
                let skip = match borrowed(&self.lower) {
                    Bound::Included(lower) | Bound::Excluded(lower) => {
                        self.key.as_slice() < lower && !lower.starts_with(&self.key)
                    }
                    Bound::Unbounded => false,
                };
                if skip {
                    self.key.truncate(parent_len);
                    continue;
                }
                self.push(store, child, parent_len)?;
            } else {
                let frame = self.stack.pop().unwrap();
                self.key.truncate(frame.parent_len);
            }
        }
    }
    pub fn next<S: StoreRead + ?Sized>(&mut self, store: &S) -> Result<Option<(Vec<u8>, V)>> {
        if self.done {
            return Ok(None);
        }
        let result = self.check(store).and_then(|()| self.next_admitted(store));
        if result.is_err() {
            self.done = true;
        }
        result
    }
    pub fn next_key<S: StoreRead + ?Sized>(&mut self, store: &S) -> Result<Option<Vec<u8>>> {
        if self.done {
            return Ok(None);
        }
        let result = self.check(store).and_then(|()| {
            self.next_payload::<S, true>(store)
                .map(|next| next.map(|(key, _)| key))
        });
        if result.is_err() {
            self.done = true;
        }
        result
    }
    pub(crate) fn next_value<S: StoreRead + ?Sized>(&mut self, store: &S) -> Result<Option<V>> {
        if self.done {
            return Ok(None);
        }
        let result = self
            .check(store)
            .and_then(|()| self.next_value_admitted(store));
        if result.is_err() {
            self.done = true;
        }
        result
    }
    pub(crate) fn next_value_admitted<S: StoreRead + ?Sized>(
        &mut self,
        store: &S,
    ) -> Result<Option<V>> {
        // Compile-time projection keeps the working key for traversal/bounds
        // while values receive an empty, allocation-free result key.
        self.next_payload::<S, false>(store)?
            .map(|(_, value)| self.map.value(store, value))
            .transpose()
    }
    pub(crate) fn next_admitted<S: StoreRead + ?Sized>(
        &mut self,
        store: &S,
    ) -> Result<Option<(Vec<u8>, V)>> {
        self.next_payload::<S, true>(store)?
            .map(|(key, value)| Ok((key, self.map.value(store, value)?)))
            .transpose()
    }
    pub(crate) fn next_key_admitted<S: StoreRead + ?Sized>(
        &mut self,
        store: &S,
    ) -> Result<Option<Vec<u8>>> {
        Ok(self.next_payload::<S, true>(store)?.map(|(key, _)| key))
    }
}
