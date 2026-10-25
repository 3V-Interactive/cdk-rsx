//! Persistent hash tries with bounded local growth.
//!
//! Hashes route through sixteen-way nodes. Leaves hold bounded distinct hashes;
//! exact-hash collisions use equality-tested chains. Small fixed reference-free
//! singleton pairs live in the leaf. Splitting moves bounded groups without
//! rebuilding the table. Iteration order is
//! unspecified. Keys obey [`StableHash`]'s equality and persisted-hash contract.
use crate::hashing::StableHash;
use cdk_rsx_store::codec::{combine_schema, object, reference_depth_max, reference_depth_next};
use cdk_rsx_store::storage::{
    BlockWrite, PrivatePoolRefill, PrivateWrite, mutation, read_bounded_block_with,
    read_private_block_with,
};
use cdk_rsx_store::{
    BlockId, Codec, Error, ResourceId, ResourceMeta, Result, StoreId, StoreRead, StoreWrite,
};
use core::marker::PhantomData;

const KIND: u32 = 40;
const BRANCH_FANOUT: usize = 16;
const LEAF_CAPACITY: usize = 32;
const NODE_HEADER: usize = 8;
const INLINE_MASK_OFFSET: usize = 4;
const INLINE_MASK_BYTES: usize = 4;
const NODE_BYTES: usize = NODE_HEADER + LEAF_CAPACITY * 24;
const FORMAT: u64 = combine_schema(
    0x5253_5848_4153_0003,
    combine_schema(
        BRANCH_FANOUT as u64,
        combine_schema(LEAF_CAPACITY as u64, NODE_HEADER as u64),
    ),
);
const _: () = {
    assert!(LEAF_CAPACITY <= 32 && BRANCH_FANOUT == 16);
    assert!(INLINE_MASK_BYTES == 4);
    assert!(INLINE_MASK_OFFSET + INLINE_MASK_BYTES <= NODE_HEADER);
    assert!(NODE_BYTES as u64 <= cdk_rsx_store::storage::MAX_PRIVATE_SLOT);
};
const ENTRY_HEADER: usize = 32;
const MAX_KEY: usize = 512;
const MAX_VALUE: usize = 4096;

// Clearing retains only these bounded addresses while traversing the directory.
// References are released first; no callback or private-slot allocation occurs
// before flush. This buffer owns no persistent state and never crosses a call.
struct SlotReleases {
    addresses: [u64; 64],
    len: usize,
}
impl SlotReleases {
    fn new() -> Self {
        Self {
            addresses: [0; 64],
            len: 0,
        }
    }
    fn push<S: StoreWrite + ?Sized>(
        &mut self,
        store: &mut S,
        resource: ResourceId,
        address: u64,
    ) -> Result<()> {
        self.addresses[self.len] = address;
        self.len += 1;
        if self.len == self.addresses.len() {
            self.flush(store, resource)?;
        }
        Ok(())
    }
    fn flush<S: StoreWrite + ?Sized>(&mut self, store: &mut S, resource: ResourceId) -> Result<()> {
        if self.len != 0 {
            // SAFETY: traversal queues each live slot once, after releasing its
            // reference ledger. Ancestors remove obsolete links before return.
            unsafe { store.free_private_slots(resource, &self.addresses[..self.len])? };
            self.len = 0;
        }
        Ok(())
    }
}

/// An owning, unordered map. A handle is a resource identity, never a pointer.
pub struct HashMap<K, V> {
    id: ResourceId,
    marker: PhantomData<fn() -> (K, V)>,
}
impl<K, V> Copy for HashMap<K, V> {}
impl<K, V> Clone for HashMap<K, V> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<K, V> core::fmt::Debug for HashMap<K, V> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("HashMap").field(&self.id).finish()
    }
}
impl<K, V> HashMap<K, V> {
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
impl<K: StableHash + Eq, V: Codec> Codec for HashMap<K, V> {
    const SCHEMA: u64 = combine_schema(
        combine_schema(combine_schema(FORMAT, Self::INLINE_PROFILE), K::HASH_SCHEMA),
        Self::ENTRY_SCHEMA,
    );
    const CONTRACT: cdk_rsx_store::codec::ContractId = {
        let hash = cdk_rsx_store::codec::ContractHash::codec(
            "hash-map",
            Self::SCHEMA,
            Self::MAX_SIZE,
            Self::REFERENCE_DEPTH,
        )
        .u64(FORMAT)
        .u64(Self::INLINE_PROFILE)
        .u64(K::HASH_SCHEMA)
        .child(ResourceId::CONTRACT)
        .child(K::CONTRACT)
        .child(V::CONTRACT);
        match Self::INLINE_WIDTHS {
            Some(_) => hash
                .child(K::OBJECT_CONTRACT)
                .child(V::OBJECT_CONTRACT)
                .finish(),
            None => hash.finish(),
        }
    };
    const MAX_SIZE: usize = ResourceId::MAX_SIZE;
    const FIXED_SIZE: Option<usize> = Some(Self::MAX_SIZE);
    const OBJECT_ALIGN: usize = ResourceId::OBJECT_ALIGN;
    const OBJECT_CONTRACT: cdk_rsx_store::codec::ContractId = cdk_rsx_store::codec::object::hash(
        "hash-map-handle",
        Self::OBJECT_SIZE,
        Self::OBJECT_ALIGN,
    )
    .child(Self::CONTRACT)
    .child(ResourceId::OBJECT_CONTRACT)
    .finish();
    const REFERENCE_DEPTH: Option<u32> =
        reference_depth_next(reference_depth_max(K::REFERENCE_DEPTH, V::REFERENCE_DEPTH));
    const VALIDATE: () = {
        let () = K::VALIDATE;
        let () = V::VALIDATE;
        object::validate::<K>();
        object::validate::<V>();
        if let Some(width) = K::FIXED_SIZE {
            assert!(
                width <= K::MAX_SIZE,
                "HashMap fixed key exceeds its codec bound"
            );
        }
        if let Some(width) = V::FIXED_SIZE {
            assert!(
                width <= V::MAX_SIZE,
                "HashMap fixed value exceeds its codec bound"
            );
        }
        assert!(K::MAX_SIZE <= MAX_KEY, "HashMap key exceeds 512 bytes");
        assert!(
            V::MAX_SIZE <= MAX_VALUE,
            "HashMap value exceeds 4096 bytes; use a resource handle"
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
        visitor(self.id)
    }
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
struct EntryId {
    address: u64,
    incarnation: u64,
}
impl EntryId {
    fn is_none(self) -> bool {
        self.address == 0
    }
    fn payload(self) -> Result<u64> {
        if self.incarnation == 0 {
            Ok(self.address)
        } else {
            self.block().payload_address()
        }
    }
    fn block(self) -> BlockId {
        BlockId {
            offset: self.address,
            incarnation: self.incarnation,
        }
    }
    fn encode(self, out: &mut [u8]) {
        put64(out, 0, self.address);
        put64(out, 8, self.incarnation)
    }
    fn decode(bytes: &[u8]) -> Self {
        Self {
            address: get64(bytes, 0),
            incarnation: get64(bytes, 8),
        }
    }
}
#[derive(Clone, Copy)]
enum GroupData {
    Inline([u8; 16]),
    Chain(EntryId),
}
impl GroupData {
    fn chain(self) -> EntryId {
        match self {
            Self::Inline(_) => EntryId::default(),
            Self::Chain(head) => head,
        }
    }
    fn decode(bytes: &[u8], inline: bool) -> Self {
        if inline {
            Self::Inline(bytes.try_into().unwrap())
        } else {
            Self::Chain(EntryId::decode(bytes))
        }
    }
}
#[derive(Clone, Copy)]
struct Group {
    hash: u64,
    data: GroupData,
}
#[derive(Clone)]
enum Node {
    Leaf(Vec<Group>),
    Branch([u64; BRANCH_FANOUT]),
}
#[derive(Clone, Copy)]
enum Link {
    Root(BlockId),
    Child(u64),
}
// One compiled representation is used by an inline singleton and every
// external entry in its promoted collision chain. Object and wire bounds are
// independent: explicit object padding may exceed the canonical maximum.
const fn inline_widths<K: Codec, V: Codec>() -> Option<(usize, usize)> {
    match (
        K::OBJECT_SIZE,
        V::OBJECT_SIZE,
        K::REFERENCE_DEPTH,
        V::REFERENCE_DEPTH,
    ) {
        (Some(key), Some(value), Some(0), Some(0)) if key <= 16 && value <= 16 - key => {
            Some((key, value))
        }
        _ => None,
    }
}

#[derive(Clone, Copy)]
struct EntryHeader {
    next: EntryId,
    key: usize,
    value: usize,
    refs: usize,
    capacity: usize,
}
impl EntryHeader {
    fn decode<K: Codec, V: Codec>(bytes: &[u8]) -> Result<Self> {
        let header = Self {
            next: EntryId::decode(bytes),
            key: get32(bytes, 16) as usize,
            value: get32(bytes, 20) as usize,
            refs: get32(bytes, 24) as usize,
            capacity: get32(bytes, 28) as usize,
        };
        let (key_bound, value_bound, refs_bound) = match inline_widths::<K, V>() {
            Some((key, value)) => (key, value, 0),
            None => (
                K::MAX_SIZE,
                V::MAX_SIZE,
                (K::MAX_SIZE + V::MAX_SIZE) / ResourceId::MAX_SIZE,
            ),
        };
        if header.key > key_bound
            || header.value > value_bound
            || header.refs > refs_bound
            || header.capacity
                < ENTRY_HEADER + header.key + header.value + header.refs * ResourceId::MAX_SIZE
        {
            return Err(Error::Corrupt("hash entry bounds"));
        }
        Ok(header)
    }
}
#[derive(Clone, Copy)]
enum EntryValue {
    Inline([u8; 16]),
    External { entry: EntryId, header: EntryHeader },
}
impl EntryValue {
    fn next(self) -> EntryId {
        match self {
            Self::Inline(_) => EntryId::default(),
            Self::External { header, .. } => header.next,
        }
    }
}
struct Found<K> {
    key: K,
    leaf: Link,
    groups: Vec<Group>,
    group: usize,
    previous: EntryId,
    value: EntryValue,
}
enum Vacant {
    Root,
    Leaf {
        link: Link,
        groups: Vec<Group>,
        depth: usize,
    },
    Branch {
        link: Link,
        children: [u64; BRANCH_FANOUT],
        index: usize,
    },
}
enum Location<K> {
    Found(Found<K>),
    Vacant(Vacant),
}
impl<K> Location<K> {
    fn found(&self) -> Option<&Found<K>> {
        match self {
            Self::Found(found) => Some(found),
            Self::Vacant(_) => None,
        }
    }
    fn next(&self, hash: u64) -> EntryId {
        match self {
            Self::Found(found) => found.value.next(),
            Self::Vacant(Vacant::Leaf { groups, .. }) => groups
                .iter()
                .find(|group| group.hash == hash)
                .map_or(EntryId::default(), |group| group.data.chain()),
            _ => EntryId::default(),
        }
    }
}
// A fitting inline mutation retains only its selected pair or append position.
// General entries and splits keep their existing owned-node mutation path.
enum UpdateLocation<K> {
    Inline {
        key: K,
        leaf: Link,
        index: usize,
        pair: [u8; 16],
    },
    Append {
        leaf: Link,
        count: usize,
        mask: u32,
    },
    Full(Location<K>),
}
impl<K> UpdateLocation<K> {
    fn key(&self) -> Option<&K> {
        match self {
            Self::Inline { key, .. } => Some(key),
            Self::Append { .. } => None,
            Self::Full(location) => location.found().map(|found| &found.key),
        }
    }
    fn next(&self, hash: u64) -> EntryId {
        match self {
            Self::Full(location) => location.next(hash),
            _ => EntryId::default(),
        }
    }
}
struct EncodedEntry {
    bytes: Vec<u8>,
    refs: Vec<ResourceId>,
}
enum Prepared {
    Inline([u8; 16]),
    External(EncodedEntry),
}
fn get64(bytes: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(bytes[at..at + 8].try_into().unwrap())
}
fn get32(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
}
fn put64(bytes: &mut [u8], at: usize, value: u64) {
    bytes[at..at + 8].copy_from_slice(&value.to_le_bytes())
}
fn nibble(hash: u64, depth: usize) -> usize {
    ((hash >> (depth * 4)) & 15) as usize
}
fn node_bytes(node: &Node) -> [u8; NODE_BYTES] {
    let mut bytes = [0; NODE_BYTES];
    match node {
        Node::Leaf(groups) => {
            bytes[1] = groups.len() as u8;
            let mut mask = 0u64;
            for (i, group) in groups.iter().enumerate() {
                let at = NODE_HEADER + i * 24;
                put64(&mut bytes, at, group.hash);
                match group.data {
                    GroupData::Inline(pair) => {
                        mask |= 1u64 << i;
                        bytes[at + 8..at + 24].copy_from_slice(&pair);
                    }
                    GroupData::Chain(head) => head.encode(&mut bytes[at + 8..at + 24]),
                }
            }
            bytes[INLINE_MASK_OFFSET..INLINE_MASK_OFFSET + INLINE_MASK_BYTES]
                .copy_from_slice(&mask.to_le_bytes()[..INLINE_MASK_BYTES]);
        }
        Node::Branch(children) => {
            bytes[0] = 1;
            for (i, address) in children.iter().enumerate() {
                put64(&mut bytes, NODE_HEADER + i * 8, *address)
            }
        }
    }
    bytes
}
fn inline_mask(bytes: &[u8], count: usize, allowed: bool) -> Result<u64> {
    let mask = u64::from(get32(bytes, INLINE_MASK_OFFSET));
    if (mask >> count) != 0 || (!allowed && mask != 0) {
        return Err(Error::Corrupt("hash inline mask"));
    }
    Ok(mask)
}
fn decode_node(bytes: &[u8], inline_allowed: bool) -> Result<Node> {
    match bytes[0] {
        0 => {
            let count = usize::from(bytes[1]);
            if count > LEAF_CAPACITY {
                return Err(Error::Corrupt("hash bucket count"));
            }
            let mask = inline_mask(bytes, count, inline_allowed)?;
            let mut groups = Vec::with_capacity(count);
            for i in 0..count {
                let at = NODE_HEADER + i * 24;
                groups.push(Group {
                    hash: get64(bytes, at),
                    data: GroupData::decode(&bytes[at + 8..at + 24], mask & (1 << i) != 0),
                });
            }
            Ok(Node::Leaf(groups))
        }
        1 => {
            let mut children = [0; BRANCH_FANOUT];
            for (i, address) in children.iter_mut().enumerate() {
                *address = get64(bytes, NODE_HEADER + i * 8)
            }
            Ok(Node::Branch(children))
        }
        _ => Err(Error::Corrupt("hash node kind")),
    }
}

impl<K: StableHash + Eq, V: Codec> HashMap<K, V> {
    const INLINE_WIDTHS: Option<(usize, usize)> = inline_widths::<K, V>();
    const ENTRY_SCHEMA: u64 = match Self::INLINE_WIDTHS {
        Some(_) => combine_schema(object::schema::<K>(), object::schema::<V>()),
        None => combine_schema(K::SCHEMA, V::SCHEMA),
    };
    const KEY_WIDTH: Option<usize> = match Self::INLINE_WIDTHS {
        Some((key, _)) => Some(key),
        None => K::FIXED_SIZE,
    };
    const VALUE_WIDTH: Option<usize> = match Self::INLINE_WIDTHS {
        Some((_, value)) => Some(value),
        None => V::FIXED_SIZE,
    };
    fn decode_key(bytes: &[u8]) -> Result<K> {
        if Self::INLINE_WIDTHS.is_some() {
            K::decode_object(bytes)
        } else {
            K::decode(bytes)
        }
    }
    fn decode_value(bytes: &[u8]) -> Result<V> {
        if Self::INLINE_WIDTHS.is_some() {
            V::decode_object(bytes)
        } else {
            V::decode(bytes)
        }
    }
    const INLINE_PROFILE: u64 = match Self::INLINE_WIDTHS {
        Some((key, value)) => 1 | ((key as u64) << 8) | ((value as u64) << 16),
        None => 0,
    };
    fn inline_key(bytes: &[u8; 16]) -> Result<K> {
        let (width, _) = Self::INLINE_WIDTHS.expect("compiled inline profile");
        Self::decode_key(&bytes[..width])
    }
    fn inline_value(bytes: &[u8; 16]) -> Result<V> {
        let (key, value) = Self::INLINE_WIDTHS.expect("compiled inline profile");
        Self::decode_value(&bytes[key..key + value])
    }
    fn found_value<S: StoreRead + ?Sized>(&self, store: &S, found: &Found<K>) -> Result<V> {
        match found.value {
            EntryValue::Inline(bytes) => Self::inline_value(&bytes),
            EntryValue::External { entry, header } => self.read_value(store, entry, header),
        }
    }
    pub fn new<S: StoreWrite + ?Sized>(store: &mut S) -> Result<Self> {
        Self::with_expected_len(store, 0)
    }
    /// Create an empty map with an estimate for future growth. No entry space
    /// is reserved until needed; zero selects ordinary single-slab allocation.
    pub fn with_expected_len<S: StoreWrite + ?Sized>(
        store: &mut S,
        expected_len: u64,
    ) -> Result<Self> {
        mutation(store, |store| {
            let () = Self::VALIDATE;
            let id = match Self::REFERENCE_DEPTH {
                Some(depth) => store.create_ranked(KIND, Self::SCHEMA, depth)?,
                None => store.create(KIND, Self::SCHEMA)?,
            };
            if expected_len != 0 {
                let mut meta = store.meta(id)?;
                meta.aux[0] = expected_len;
                store.set_meta(id, meta)?;
            }
            Ok(Self::from_id(id))
        })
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
        if (meta.len == 0) != meta.root.is_none() {
            return Err(Error::Corrupt("hash map root"));
        }
        Ok(meta)
    }
    pub fn len<S: StoreRead + ?Sized>(&self, store: &S) -> Result<u64> {
        Ok(self.meta(store)?.len)
    }
    /// The saved growth estimate, independent of the current entry count.
    pub fn expected_len<S: StoreRead + ?Sized>(&self, store: &S) -> Result<u64> {
        Ok(self.meta(store)?.aux[0])
    }
    /// Change future allocation policy without reserving or moving entries.
    /// A changed estimate publishes a revision and invalidates existing cursors.
    pub fn set_expected_len<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        expected_len: u64,
    ) -> Result<()> {
        mutation(store, |store| {
            let mut meta = self.meta(store)?;
            if meta.aux[0] == expected_len {
                return Ok(());
            }
            meta.aux[0] = expected_len;
            store.set_meta(self.id, meta)
        })
    }
    fn refill(meta: &ResourceMeta) -> Option<PrivatePoolRefill> {
        let expected = meta.aux[0];
        if expected == 0 {
            return None;
        }
        let actual = meta.len;
        let horizon = expected.max(actual);
        Some(if actual >= 4_096 && horizon >= 65_536 {
            PrivatePoolRefill::SixteenSlabs
        } else if actual >= 256 && horizon >= 4_096 {
            PrivatePoolRefill::FourSlabs
        } else {
            PrivatePoolRefill::Slab
        })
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
    fn with_node<T, S: StoreRead + ?Sized>(
        &self,
        store: &S,
        link: Link,
        decode: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        match link {
            Link::Root(block) => read_bounded_block_with(
                store,
                self.id,
                block,
                NODE_BYTES as u64,
                NODE_BYTES as u64,
                decode,
            ),
            // SAFETY: links come from this admitted resource's initialized
            // live nodes. The callback returns owned data, never borrowed bytes.
            Link::Child(address) => unsafe {
                read_private_block_with(store, self.id, address, 0, NODE_BYTES, decode)
            },
        }
    }
    fn read_node<S: StoreRead + ?Sized>(&self, store: &S, link: Link) -> Result<Node> {
        self.with_node(store, link, |bytes| {
            decode_node(bytes, Self::INLINE_WIDTHS.is_some())
        })
    }
    fn write_node<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        link: Link,
        node: &Node,
    ) -> Result<()> {
        let bytes = node_bytes(node);
        match link {
            Link::Root(block) => store.write_block(self.id, block, 0, &bytes),
            Link::Child(address) => unsafe {
                store.write_private_blocks(
                    self.id,
                    &[PrivateWrite {
                        address,
                        offset: 0,
                        data: &bytes,
                    }],
                    None,
                )
            },
        }
    }
    fn alloc_private<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        len: u64,
        bytes: &[u8],
        refill: Option<PrivatePoolRefill>,
    ) -> Result<u64> {
        match refill {
            Some(refill) => store.alloc_private_with_refill(self.id, len, bytes, refill),
            None => store.alloc_private(self.id, len, bytes),
        }
    }
    fn alloc_node<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        node: &Node,
        refill: Option<PrivatePoolRefill>,
    ) -> Result<u64> {
        self.alloc_private(store, NODE_BYTES as u64, &node_bytes(node), refill)
    }
    fn read_header<S: StoreRead + ?Sized>(&self, store: &S, entry: EntryId) -> Result<EntryHeader> {
        // SAFETY: entry links are private to admitted nodes/chains. All entry
        // allocations initialize their complete header and encoded payload.
        unsafe {
            read_private_block_with(
                store,
                self.id,
                entry.payload()?,
                0,
                ENTRY_HEADER,
                EntryHeader::decode::<K, V>,
            )
        }
    }
    fn read_header_key<S: StoreRead + ?Sized>(
        &self,
        store: &S,
        entry: EntryId,
    ) -> Result<(EntryHeader, K)> {
        if let Some(width) = Self::KEY_WIDTH {
            // SAFETY: prepare writes the compiled key representation width. Every
            // live entry initializes this range, excluding value capacity.
            unsafe {
                read_private_block_with(
                    store,
                    self.id,
                    entry.payload()?,
                    0,
                    ENTRY_HEADER + width,
                    |bytes| {
                        let header = EntryHeader::decode::<K, V>(bytes)?;
                        Ok((header, Self::decode_key(&bytes[ENTRY_HEADER..])?))
                    },
                )
            }
        } else {
            let header = self.read_header(store, entry)?;
            Ok((header, self.read_key(store, entry, header)?))
        }
    }
    fn read_key<S: StoreRead + ?Sized>(
        &self,
        store: &S,
        entry: EntryId,
        header: EntryHeader,
    ) -> Result<K> {
        unsafe {
            read_private_block_with(
                store,
                self.id,
                entry.payload()?,
                ENTRY_HEADER as u64,
                header.key,
                Self::decode_key,
            )
        }
    }
    fn read_value<S: StoreRead + ?Sized>(
        &self,
        store: &S,
        entry: EntryId,
        header: EntryHeader,
    ) -> Result<V> {
        unsafe {
            read_private_block_with(
                store,
                self.id,
                entry.payload()?,
                (ENTRY_HEADER + header.key) as u64,
                header.value,
                Self::decode_value,
            )
        }
    }
    fn location<S: StoreRead + ?Sized>(
        &self,
        store: &S,
        root: Option<BlockId>,
        hash: u64,
        key: &K,
    ) -> Result<Location<K>> {
        let Some(root) = root else {
            return Ok(Location::Vacant(Vacant::Root));
        };
        let mut link = Link::Root(root);
        for depth in 0..=16 {
            match self.read_node(store, link)? {
                Node::Branch(children) => {
                    if depth == 16 {
                        return Err(Error::Corrupt("hash directory height"));
                    }
                    let index = nibble(hash, depth);
                    if children[index] == 0 {
                        return Ok(Location::Vacant(Vacant::Branch {
                            link,
                            children,
                            index,
                        }));
                    }
                    link = Link::Child(children[index]);
                }
                Node::Leaf(groups) => {
                    return self.location_in_leaf(store, link, groups, depth, hash, key);
                }
            }
        }
        Err(Error::Corrupt("hash directory height"))
    }
    fn location_in_leaf<S: StoreRead + ?Sized>(
        &self,
        store: &S,
        link: Link,
        groups: Vec<Group>,
        depth: usize,
        hash: u64,
        key: &K,
    ) -> Result<Location<K>> {
        if let Some(group) = groups.iter().position(|group| group.hash == hash) {
            if let GroupData::Inline(bytes) = groups[group].data {
                let stored_key = Self::inline_key(&bytes)?;
                if stored_key == *key {
                    return Ok(Location::Found(Found {
                        key: stored_key,
                        leaf: link,
                        groups,
                        group,
                        previous: EntryId::default(),
                        value: EntryValue::Inline(bytes),
                    }));
                }
            } else {
                let mut previous = EntryId::default();
                let mut entry = groups[group].data.chain();
                while !entry.is_none() {
                    let (header, stored_key) = self.read_header_key(store, entry)?;
                    if stored_key == *key {
                        return Ok(Location::Found(Found {
                            key: stored_key,
                            leaf: link,
                            groups,
                            group,
                            previous,
                            value: EntryValue::External { entry, header },
                        }));
                    }
                    previous = entry;
                    entry = header.next;
                }
            }
        }
        Ok(Location::Vacant(Vacant::Leaf {
            link,
            groups,
            depth,
        }))
    }
    fn update_location<S: StoreRead + ?Sized>(
        &self,
        store: &S,
        root: Option<BlockId>,
        hash: u64,
        key: &K,
    ) -> Result<UpdateLocation<K>> {
        if Self::INLINE_WIDTHS.is_none() {
            return self
                .location(store, root, hash, key)
                .map(UpdateLocation::Full);
        }
        let Some(root) = root else {
            return Ok(UpdateLocation::Full(Location::Vacant(Vacant::Root)));
        };
        enum Route<K> {
            Child(u64),
            MissingBranch(Box<[u64; BRANCH_FANOUT]>, usize),
            Inline(K, usize, [u8; 16]),
            Append(usize, u32),
            Leaf(Vec<Group>),
        }
        let mut link = Link::Root(root);
        for depth in 0..=16 {
            let route = self.with_node(store, link, |bytes| match bytes[0] {
                0 => {
                    let count = usize::from(bytes[1]);
                    if count > LEAF_CAPACITY {
                        return Err(Error::Corrupt("hash bucket count"));
                    }
                    let mask = inline_mask(bytes, count, true)?;
                    let mut matched = false;
                    for index in 0..count {
                        let at = NODE_HEADER + index * 24;
                        if get64(bytes, at) == hash {
                            matched = true;
                            if mask & (1 << index) != 0 {
                                let pair: [u8; 16] = bytes[at + 8..at + 24].try_into().unwrap();
                                let stored = Self::inline_key(&pair)?;
                                if stored == *key {
                                    return Ok(Route::Inline(stored, index, pair));
                                }
                            }
                            break;
                        }
                    }
                    if !matched && count < LEAF_CAPACITY {
                        return Ok(Route::Append(count, mask as u32));
                    }
                    // Collision promotion, existing chains and splits need the
                    // complete leaf. Decode it from this same admitted read.
                    match decode_node(bytes, true)? {
                        Node::Leaf(groups) => Ok(Route::Leaf(groups)),
                        Node::Branch(_) => unreachable!(),
                    }
                }
                1 => {
                    if depth == 16 {
                        return Err(Error::Corrupt("hash directory height"));
                    }
                    let index = nibble(hash, depth);
                    let child = get64(bytes, NODE_HEADER + index * 8);
                    if child != 0 {
                        Ok(Route::Child(child))
                    } else {
                        // Box only the rare missing-child case so ordinary
                        // routing never returns a copied 128-byte branch array.
                        let mut children = Box::new([0; BRANCH_FANOUT]);
                        for (i, child) in children.iter_mut().enumerate() {
                            *child = get64(bytes, NODE_HEADER + i * 8);
                        }
                        Ok(Route::MissingBranch(children, index))
                    }
                }
                _ => Err(Error::Corrupt("hash node kind")),
            })?;
            match route {
                Route::Child(address) => link = Link::Child(address),
                Route::MissingBranch(children, index) => {
                    return Ok(UpdateLocation::Full(Location::Vacant(Vacant::Branch {
                        link,
                        children: *children,
                        index,
                    })));
                }
                Route::Inline(key, index, pair) => {
                    return Ok(UpdateLocation::Inline {
                        key,
                        leaf: link,
                        index,
                        pair,
                    });
                }
                Route::Append(count, mask) => {
                    return Ok(UpdateLocation::Append {
                        leaf: link,
                        count,
                        mask,
                    });
                }
                Route::Leaf(groups) => {
                    return self
                        .location_in_leaf(store, link, groups, depth, hash, key)
                        .map(UpdateLocation::Full);
                }
            }
        }
        Err(Error::Corrupt("hash directory height"))
    }
    fn update_value<S: StoreRead + ?Sized>(
        &self,
        store: &S,
        location: &UpdateLocation<K>,
    ) -> Result<Option<V>> {
        match location {
            UpdateLocation::Inline { pair, .. } => Self::inline_value(pair).map(Some),
            UpdateLocation::Append { .. } => Ok(None),
            UpdateLocation::Full(location) => location
                .found()
                .map(|found| self.found_value(store, found))
                .transpose(),
        }
    }
    fn locate<S: StoreRead + ?Sized>(
        &self,
        store: &S,
        root: Option<BlockId>,
        hash: u64,
        key: &K,
    ) -> Result<Option<Found<K>>> {
        Ok(match self.location(store, root, hash, key)? {
            Location::Found(found) => Some(found),
            Location::Vacant(_) => None,
        })
    }
    // Point reads return only a chain head or sixteen owned inline bytes; they
    // never allocate a decoded leaf vector or a copied branch array.
    fn point_group<S: StoreRead + ?Sized>(&self, store: &S, key: &K) -> Result<Option<GroupData>> {
        enum Route {
            Head(Option<GroupData>),
            Child(u64),
        }
        let meta = self.meta(store)?;
        let hash = key.stable_hash()?;
        let Some(root) = meta.root else {
            return Ok(None);
        };
        let mut link = Link::Root(root);
        for depth in 0..=16 {
            let route = self.with_node(store, link, |bytes| match bytes[0] {
                0 => {
                    let count = usize::from(bytes[1]);
                    if count > LEAF_CAPACITY {
                        return Err(Error::Corrupt("hash bucket count"));
                    }
                    let mask = inline_mask(bytes, count, Self::INLINE_WIDTHS.is_some())?;
                    for index in 0..count {
                        let offset = NODE_HEADER + index * 24;
                        if get64(bytes, offset) == hash {
                            return Ok(Route::Head(Some(GroupData::decode(
                                &bytes[offset + 8..offset + 24],
                                mask & (1 << index) != 0,
                            ))));
                        }
                    }
                    Ok(Route::Head(None))
                }
                1 => {
                    if depth == 16 {
                        return Err(Error::Corrupt("hash directory height"));
                    }
                    Ok(Route::Child(get64(
                        bytes,
                        NODE_HEADER + nibble(hash, depth) * 8,
                    )))
                }
                _ => Err(Error::Corrupt("hash node kind")),
            })?;
            match route {
                Route::Head(head) => return Ok(head),
                Route::Child(0) => return Ok(None),
                Route::Child(address) => link = Link::Child(address),
            }
        }
        Err(Error::Corrupt("hash directory height"))
    }
    pub fn contains_key<S: StoreRead + ?Sized>(&self, store: &S, key: &K) -> Result<bool> {
        let mut entry = match self.point_group(store, key)? {
            Some(GroupData::Inline(bytes)) => return Ok(Self::inline_key(&bytes)? == *key),
            Some(GroupData::Chain(head)) => head,
            None => return Ok(false),
        };
        while !entry.is_none() {
            let (header, stored) = self.read_header_key(store, entry)?;
            if stored == *key {
                return Ok(true);
            }
            entry = header.next;
        }
        Ok(false)
    }
    pub fn get<S: StoreRead + ?Sized>(&self, store: &S, key: &K) -> Result<Option<V>> {
        Ok(self.get_key_value(store, key)?.map(|(_, value)| value))
    }
    pub fn get_key_value<S: StoreRead + ?Sized>(
        &self,
        store: &S,
        key: &K,
    ) -> Result<Option<(K, V)>> {
        let mut entry = match self.point_group(store, key)? {
            Some(GroupData::Inline(bytes)) => {
                let stored = Self::inline_key(&bytes)?;
                return if stored == *key {
                    Ok(Some((stored, Self::inline_value(&bytes)?)))
                } else {
                    Ok(None)
                };
            }
            Some(GroupData::Chain(head)) => head,
            None => return Ok(None),
        };
        // Compile-time fixed geometry bounds speculative copying on a full-hash
        // collision. Large/variable values retain their selected-value read.
        let fused = match (Self::KEY_WIDTH, Self::VALUE_WIDTH) {
            (Some(key), Some(value)) if ENTRY_HEADER + key + value <= 256 => Some((key, value)),
            _ => None,
        };
        while !entry.is_none() {
            if let Some((key_width, value_width)) = fused {
                // SAFETY: prepare verifies both fixed encoded widths. This
                // exact initialized prefix excludes unused capacity and ledger.
                let (next, found) = unsafe {
                    read_private_block_with(
                        store,
                        self.id,
                        entry.payload()?,
                        0,
                        ENTRY_HEADER + key_width + value_width,
                        |bytes| {
                            let header = EntryHeader::decode::<K, V>(bytes)?;
                            let value_at = ENTRY_HEADER + key_width;
                            let stored = Self::decode_key(&bytes[ENTRY_HEADER..value_at])?;
                            // Do not run a value decoder for an unequal key.
                            let found = if stored == *key {
                                Some((stored, Self::decode_value(&bytes[value_at..])?))
                            } else {
                                None
                            };
                            Ok((header.next, found))
                        },
                    )
                }?;
                if found.is_some() {
                    return Ok(found);
                }
                entry = next;
            } else {
                let (header, stored) = self.read_header_key(store, entry)?;
                if stored == *key {
                    return Ok(Some((stored, self.read_value(store, entry, header)?)));
                }
                entry = header.next;
            }
        }
        Ok(None)
    }
    fn prepare(key: &K, value: &V, next: EntryId) -> Result<Prepared> {
        if let Some((key_width, value_width)) = Self::INLINE_WIDTHS {
            let mut bytes = [0; 16];
            key.encode_object(&mut bytes[..key_width])?;
            value.encode_object(&mut bytes[key_width..key_width + value_width])?;
            return Ok(Prepared::Inline(bytes));
        }
        let mut bytes = vec![0; ENTRY_HEADER];
        key.encode(&mut bytes)?;
        let key_len = bytes.len() - ENTRY_HEADER;
        value.encode(&mut bytes)?;
        let value_len = bytes.len() - ENTRY_HEADER - key_len;
        if key_len > K::MAX_SIZE
            || value_len > V::MAX_SIZE
            || K::FIXED_SIZE.is_some_and(|width| width != key_len)
            || V::FIXED_SIZE.is_some_and(|width| width != value_len)
        {
            return Err(Error::Codec("hash entry exceeds codec bound"));
        }
        let mut refs = Vec::new();
        key.visit_references(&mut |id| refs.push(id));
        value.visit_references(&mut |id| refs.push(id));
        if refs.len() > (K::MAX_SIZE + V::MAX_SIZE) / ResourceId::MAX_SIZE {
            return Err(Error::Codec("hash reference ledger exceeds codec bound"));
        }
        next.encode(&mut bytes[..16]);
        bytes[16..20].copy_from_slice(&(key_len as u32).to_le_bytes());
        bytes[20..24].copy_from_slice(&(value_len as u32).to_le_bytes());
        bytes[24..28].copy_from_slice(&(refs.len() as u32).to_le_bytes());
        for id in &refs {
            id.encode(&mut bytes)?
        }
        let rounded = bytes.len().max(64).next_power_of_two();
        let capacity = if rounded as u64 <= cdk_rsx_store::storage::MAX_PRIVATE_SLOT {
            rounded
        } else {
            bytes.len()
        };
        bytes[28..32].copy_from_slice(&(capacity as u32).to_le_bytes());
        Ok(Prepared::External(EncodedEntry { bytes, refs }))
    }
    // Collision promotion copies already encoded bytes; no old value decoder
    // runs merely because a singleton gains a second equal-hash key.
    fn external(prepared: Prepared, next: EntryId) -> EncodedEntry {
        let mut encoded = match prepared {
            Prepared::External(encoded) => encoded,
            Prepared::Inline(pair) => {
                let (key, value) = Self::INLINE_WIDTHS.expect("compiled inline profile");
                let mut bytes = vec![0; ENTRY_HEADER + key + value];
                bytes[ENTRY_HEADER..].copy_from_slice(&pair[..key + value]);
                bytes[16..20].copy_from_slice(&(key as u32).to_le_bytes());
                bytes[20..24].copy_from_slice(&(value as u32).to_le_bytes());
                bytes[28..32].copy_from_slice(&64u32.to_le_bytes());
                EncodedEntry {
                    bytes,
                    refs: Vec::new(),
                }
            }
        };
        next.encode(&mut encoded.bytes[..16]);
        encoded
    }
    fn allocate_group<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        prepared: Prepared,
        refill: Option<PrivatePoolRefill>,
    ) -> Result<GroupData> {
        match prepared {
            Prepared::Inline(pair) => Ok(GroupData::Inline(pair)),
            Prepared::External(encoded) => Ok(GroupData::Chain(
                self.allocate_entry(store, &encoded, refill)?,
            )),
        }
    }
    fn allocate_entry<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        prepared: &EncodedEntry,
        refill: Option<PrivatePoolRefill>,
    ) -> Result<EntryId> {
        for id in &prepared.refs {
            store.retain(self.id, *id)?;
        }
        let capacity = prepared.bytes.len().max(64).next_power_of_two();
        if capacity as u64 <= cdk_rsx_store::storage::MAX_PRIVATE_SLOT {
            Ok(EntryId {
                address: self.alloc_private(store, capacity as u64, &prepared.bytes, refill)?,
                incarnation: 0,
            })
        } else {
            let block =
                store.alloc_initialized(self.id, prepared.bytes.len() as u64, &prepared.bytes)?;
            Ok(EntryId {
                address: block.offset,
                incarnation: block.incarnation,
            })
        }
    }
    fn entry_refs<S: StoreRead + ?Sized>(
        &self,
        store: &S,
        entry: EntryId,
        header: EntryHeader,
    ) -> Result<Vec<ResourceId>> {
        if header.refs == 0 {
            return Ok(Vec::new());
        }
        // SAFETY: the ledger is part of this live entry's initialized encoding.
        unsafe {
            read_private_block_with(
                store,
                self.id,
                entry.payload()?,
                (ENTRY_HEADER + header.key + header.value) as u64,
                header.refs * ResourceId::MAX_SIZE,
                |bytes| {
                    bytes
                        .chunks_exact(ResourceId::MAX_SIZE)
                        .map(ResourceId::decode)
                        .collect::<Result<Vec<_>>>()
                },
            )
        }
    }
    fn release_entry<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        entry: EntryId,
        header: EntryHeader,
    ) -> Result<()> {
        for id in self.entry_refs(store, entry, header)? {
            store.release(self.id, id)?;
        }
        if entry.incarnation == 0 {
            unsafe { store.free_private_slot(self.id, entry.address) }
        } else {
            store.free(self.id, entry.block())
        }
    }
    fn write_next<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        entry: EntryId,
        next: EntryId,
    ) -> Result<()> {
        let mut bytes = [0; 16];
        next.encode(&mut bytes);
        unsafe {
            store.write_private_blocks(
                self.id,
                &[PrivateWrite {
                    address: entry.payload()?,
                    offset: 0,
                    data: &bytes,
                }],
                None,
            )
        }
    }
    fn replace_found<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        mut found: Found<K>,
        prepared: Prepared,
        refill: Option<PrivatePoolRefill>,
    ) -> Result<()> {
        let (entry, header) = match found.value {
            EntryValue::Inline(_) => {
                let Prepared::Inline(pair) = prepared else {
                    unreachable!("compiled inline profile")
                };
                found.groups[found.group].data = GroupData::Inline(pair);
                return self.write_node(store, found.leaf, &Node::Leaf(found.groups));
            }
            EntryValue::External { entry, header } => (entry, header),
        };
        let mut prepared = Self::external(prepared, header.next);
        if prepared.bytes.len() <= header.capacity {
            let old_refs = self.entry_refs(store, entry, header)?;
            for id in &prepared.refs {
                store.retain(self.id, *id)?;
            }
            prepared.bytes[28..32].copy_from_slice(&(header.capacity as u32).to_le_bytes());
            // SAFETY: capacity was recorded from this entry's initialized
            // allocation. Shrinking preserves that capacity and its identity.
            unsafe {
                store.write_private_blocks(
                    self.id,
                    &[PrivateWrite {
                        address: entry.payload()?,
                        offset: 0,
                        data: &prepared.bytes,
                    }],
                    None,
                )?;
            }
            for id in old_refs {
                store.release(self.id, id)?;
            }
            return Ok(());
        }
        let replacement = self.allocate_entry(store, &prepared, refill)?;
        if found.previous.is_none() {
            found.groups[found.group].data = GroupData::Chain(replacement);
            self.write_node(store, found.leaf, &Node::Leaf(found.groups))?
        } else {
            self.write_next(store, found.previous, replacement)?
        }
        self.release_entry(store, entry, header)
    }
    fn split<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        groups: Vec<Group>,
        depth: usize,
        refill: Option<PrivatePoolRefill>,
    ) -> Result<Node> {
        if groups.len() <= LEAF_CAPACITY {
            return Ok(Node::Leaf(groups));
        }
        if depth == 16 {
            return Err(Error::Corrupt("duplicate hash groups"));
        }
        let mut children = [0; BRANCH_FANOUT];
        for (index, address) in children.iter_mut().enumerate() {
            let subset: Vec<_> = groups
                .iter()
                .copied()
                .filter(|group| nibble(group.hash, depth) == index)
                .collect();
            if !subset.is_empty() {
                let node = self.split(store, subset, depth + 1, refill)?;
                *address = self.alloc_node(store, &node, refill)?
            }
        }
        Ok(Node::Branch(children))
    }
    fn publish<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        mut meta: ResourceMeta,
        hash: u64,
        location: Location<K>,
        prepared: Prepared,
    ) -> Result<bool> {
        let refill = Self::refill(&meta);
        let inserted = match location {
            Location::Found(found) => {
                self.replace_found(store, found, prepared, refill)?;
                false
            }
            Location::Vacant(vacant) => {
                match vacant {
                    Vacant::Root => {
                        let data = self.allocate_group(store, prepared, refill)?;
                        meta.root = Some(store.alloc_initialized(
                            self.id,
                            NODE_BYTES as u64,
                            &node_bytes(&Node::Leaf(vec![Group { hash, data }])),
                        )?);
                    }
                    Vacant::Leaf {
                        link,
                        mut groups,
                        depth,
                    } => {
                        if let Some(group) = groups.iter_mut().find(|group| group.hash == hash) {
                            let old = match group.data {
                                GroupData::Inline(pair) => {
                                    Some(Self::external(Prepared::Inline(pair), EntryId::default()))
                                }
                                GroupData::Chain(_) => None,
                            };
                            // All encoding is complete before the first allocation.
                            let mut incoming = Self::external(prepared, group.data.chain());
                            if let Some(old) = old {
                                let old_entry = self.allocate_entry(store, &old, refill)?;
                                old_entry.encode(&mut incoming.bytes[..16]);
                            }
                            group.data =
                                GroupData::Chain(self.allocate_entry(store, &incoming, refill)?);
                        } else {
                            let data = self.allocate_group(store, prepared, refill)?;
                            groups.push(Group { hash, data });
                        }
                        let node = self.split(store, groups, depth, refill)?;
                        self.write_node(store, link, &node)?;
                    }
                    Vacant::Branch {
                        link,
                        mut children,
                        index,
                    } => {
                        let data = self.allocate_group(store, prepared, refill)?;
                        children[index] = self.alloc_node(
                            store,
                            &Node::Leaf(vec![Group { hash, data }]),
                            refill,
                        )?;
                        self.write_node(store, link, &Node::Branch(children))?;
                    }
                }
                meta.len = meta.len.checked_add(1).ok_or(Error::Overflow)?;
                true
            }
        };
        store.set_meta(self.id, meta)?;
        Ok(inserted)
    }
    fn publish_update<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        mut meta: ResourceMeta,
        hash: u64,
        location: UpdateLocation<K>,
        prepared: Prepared,
    ) -> Result<bool> {
        let (leaf, offset, pair, append) = match location {
            UpdateLocation::Full(location) => {
                return self.publish(store, meta, hash, location, prepared);
            }
            UpdateLocation::Inline { leaf, index, .. } => {
                let Prepared::Inline(pair) = prepared else {
                    unreachable!("compiled inline profile")
                };
                (leaf, NODE_HEADER + index * 24 + 8, pair, None)
            }
            UpdateLocation::Append { leaf, count, mask } => {
                let Prepared::Inline(pair) = prepared else {
                    unreachable!("compiled inline profile")
                };
                (leaf, NODE_HEADER + count * 24, pair, Some((count, mask)))
            }
        };
        let mut group = [0; 24];
        let mut header = [0; NODE_HEADER];
        let bytes = if let Some((count, mask)) = append {
            // update_location proved count < 32; the new slot lies inside the
            // fully initialized node. Existing groups and unused bytes stay put.
            meta.len = meta.len.checked_add(1).ok_or(Error::Overflow)?;
            put64(&mut group, 0, hash);
            group[8..].copy_from_slice(&pair);
            header[1] = (count + 1) as u8;
            header[INLINE_MASK_OFFSET..].copy_from_slice(&(mask | (1u32 << count)).to_le_bytes());
            &group[..]
        } else {
            &pair[..]
        };
        let writes_len = 1 + usize::from(append.is_some());
        match leaf {
            Link::Root(block) => {
                let writes = [
                    BlockWrite {
                        block,
                        offset: offset as u64,
                        data: bytes,
                    },
                    BlockWrite {
                        block,
                        offset: 0,
                        data: &header,
                    },
                ];
                store.write_blocks(self.id, &writes[..writes_len], Some(meta))?;
            }
            Link::Child(address) => {
                let writes = [
                    PrivateWrite {
                        address,
                        offset: offset as u64,
                        data: bytes,
                    },
                    PrivateWrite {
                        address,
                        offset: 0,
                        data: &header,
                    },
                ];
                // SAFETY: update_location admitted this live initialized node;
                // user callbacks and encoding finish before these writes and cannot
                // mutate the borrowed Store or invalidate the selected position.
                unsafe {
                    store.write_private_blocks(self.id, &writes[..writes_len], Some(meta))?;
                }
            }
        }
        Ok(append.is_some())
    }
    fn put_inner<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        key: K,
        value: V,
        return_old: bool,
        overwrite: bool,
    ) -> Result<(bool, Option<V>)> {
        let meta = self.meta(store)?;
        let hash = key.stable_hash()?;
        let location = self.update_location(store, meta.root, hash, &key)?;
        let old = if return_old {
            self.update_value(store, &location)?
        } else {
            None
        };
        if location.key().is_some() && !overwrite {
            return Ok((false, old));
        }
        let stored_key = location.key().unwrap_or(&key);
        let prepared = Self::prepare(stored_key, &value, location.next(hash))?;
        let inserted = self.publish_update(store, meta, hash, location, prepared)?;
        Ok((inserted, old))
    }
    pub fn put<S: StoreWrite + ?Sized>(&self, store: &mut S, key: K, value: V) -> Result<()> {
        mutation(store, |store| {
            self.put_inner(store, key, value, false, true).map(|_| ())
        })
    }
    /// Insert or replace without decoding the old value. True means a new key.
    pub fn insert<S: StoreWrite + ?Sized>(&self, store: &mut S, key: K, value: V) -> Result<bool> {
        mutation(store, |store| {
            self.put_inner(store, key, value, false, true)
                .map(|(inserted, _)| inserted)
        })
    }
    /// Insert or replace and return the previous value from the same lookup.
    pub fn swap<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        key: K,
        value: V,
    ) -> Result<Option<V>> {
        mutation(store, |store| {
            self.put_inner(store, key, value, true, true)
                .map(|(_, old)| old)
        })
    }
    pub fn replace<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        key: K,
        value: V,
    ) -> Result<Option<V>> {
        let meta = self.meta(store)?;
        let hash = key.stable_hash()?;
        let location = self.update_location(store, meta.root, hash, &key)?;
        let Some(stored_key) = location.key() else {
            return Ok(None);
        };
        let old = self.update_value(store, &location)?.unwrap();
        let prepared = Self::prepare(stored_key, &value, location.next(hash))?;
        mutation(store, |store| {
            self.publish_update(store, meta, hash, location, prepared)?;
            Ok(Some(old))
        })
    }
    /// The callback is pure and runs before writes. Missing keys do not call it.
    pub fn edit<S: StoreWrite + ?Sized, R>(
        &self,
        store: &mut S,
        key: &K,
        edit: impl FnOnce(&mut V) -> Result<R>,
    ) -> Result<Option<R>> {
        let meta = self.meta(store)?;
        let hash = key.stable_hash()?;
        let location = self.update_location(store, meta.root, hash, key)?;
        let Some(stored_key) = location.key() else {
            return Ok(None);
        };
        let mut value = self.update_value(store, &location)?.unwrap();
        let result = edit(&mut value)?;
        let prepared = Self::prepare(stored_key, &value, location.next(hash))?;
        mutation(store, |store| {
            self.publish_update(store, meta, hash, location, prepared)?;
            Ok(Some(result))
        })
    }
    /// Compute one replacement from an optional old value. Returns true on insertion.
    /// The callback runs before writes; its result reuses the located position.
    pub fn upsert<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        key: K,
        update: impl FnOnce(Option<V>) -> Result<V>,
    ) -> Result<bool> {
        let meta = self.meta(store)?;
        let hash = key.stable_hash()?;
        let location = self.update_location(store, meta.root, hash, &key)?;
        let old = self.update_value(store, &location)?;
        let value = update(old)?;
        let stored_key = location.key().unwrap_or(&key);
        let prepared = Self::prepare(stored_key, &value, location.next(hash))?;
        mutation(store, |store| {
            self.publish_update(store, meta, hash, location, prepared)
        })
    }
    fn prune<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        root: BlockId,
        hash: u64,
    ) -> Result<bool> {
        let mut path = Vec::with_capacity(16);
        let mut link = Link::Root(root);
        for depth in 0..=16 {
            match self.read_node(store, link)? {
                Node::Branch(children) => {
                    if depth == 16 {
                        return Err(Error::Corrupt("hash directory height"));
                    }
                    let index = nibble(hash, depth);
                    path.push((link, children, index));
                    link = Link::Child(children[index]);
                }
                Node::Leaf(groups) => {
                    if !groups.is_empty() {
                        return Ok(false);
                    }
                    break;
                }
            }
        }
        loop {
            match link {
                Link::Root(block) => {
                    store.free(self.id, block)?;
                    return Ok(true);
                }
                Link::Child(address) => unsafe { store.free_private_slot(self.id, address)? },
            }
            let Some((parent, mut children, index)) = path.pop() else {
                return Err(Error::Corrupt("hash prune path"));
            };
            children[index] = 0;
            if children.iter().any(|address| *address != 0) {
                self.write_node(store, parent, &Node::Branch(children))?;
                return Ok(false);
            }
            link = parent;
        }
    }
    fn remove_inner<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        key: &K,
        return_value: bool,
    ) -> Result<(bool, Option<V>)> {
        let mut meta = self.meta(store)?;
        let hash = key.stable_hash()?;
        let Some(mut found) = self.locate(store, meta.root, hash, key)? else {
            return Ok((false, None));
        };
        let value = if return_value {
            Some(self.found_value(store, &found)?)
        } else {
            None
        };
        let next = found.value.next();
        if found.previous.is_none() {
            if next.is_none() {
                found.groups.swap_remove(found.group);
            } else {
                found.groups[found.group].data = GroupData::Chain(next);
            }
            let empty = found.groups.is_empty();
            self.write_node(store, found.leaf, &Node::Leaf(found.groups))?;
            if empty && self.prune(store, meta.root.unwrap(), hash)? {
                meta.root = None;
            }
        } else {
            self.write_next(store, found.previous, next)?
        }
        if let EntryValue::External { entry, header } = found.value {
            self.release_entry(store, entry, header)?;
        }
        meta.len -= 1;
        store.set_meta(self.id, meta)?;
        Ok((true, value))
    }
    pub fn remove<S: StoreWrite + ?Sized>(&self, store: &mut S, key: &K) -> Result<bool> {
        mutation(store, |store| {
            self.remove_inner(store, key, false)
                .map(|(removed, _)| removed)
        })
    }
    pub fn take<S: StoreWrite + ?Sized>(&self, store: &mut S, key: &K) -> Result<Option<V>> {
        mutation(store, |store| {
            self.remove_inner(store, key, true).map(|(_, value)| value)
        })
    }
    // Drain the same prefix as the public cursor without decoding/re-hashing
    // keys or starting a new root descent per entry. The directory has at most
    // sixteen nibble levels; recursion holds only bounded node data per level.
    // No application callbacks run while removed links await parent publication.
    fn clear_node<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        link: Link,
        depth: usize,
        remaining: &mut usize,
        releases: &mut SlotReleases,
    ) -> Result<bool> {
        let empty = match self.read_node(store, link)? {
            Node::Leaf(mut groups) => {
                while *remaining != 0 {
                    let Some(group) = groups.last_mut() else {
                        break;
                    };
                    match group.data {
                        GroupData::Inline(_) => {
                            groups.pop();
                        }
                        GroupData::Chain(entry) => {
                            let header = self.read_header(store, entry)?;
                            for id in self.entry_refs(store, entry, header)? {
                                store.release(self.id, id)?;
                            }
                            if entry.incarnation == 0 {
                                releases.push(store, self.id, entry.address)?;
                            } else {
                                store.free(self.id, entry.block())?;
                            }
                            if header.next.is_none() {
                                groups.pop();
                            } else {
                                group.data = GroupData::Chain(header.next);
                            }
                        }
                    }
                    *remaining -= 1;
                }
                if groups.is_empty() {
                    true
                } else {
                    self.write_node(store, link, &Node::Leaf(groups))?;
                    false
                }
            }
            Node::Branch(mut children) => {
                if depth == 16 {
                    return Err(Error::Corrupt("hash directory height"));
                }
                let mut changed = false;
                for child in &mut children {
                    if *remaining == 0 {
                        break;
                    }
                    if *child != 0
                        && self.clear_node(
                            store,
                            Link::Child(*child),
                            depth + 1,
                            remaining,
                            releases,
                        )?
                    {
                        *child = 0;
                        changed = true;
                    }
                }
                if children.iter().all(|child| *child == 0) {
                    true
                } else {
                    if changed {
                        self.write_node(store, link, &Node::Branch(children))?;
                    }
                    false
                }
            }
        };
        if empty {
            match link {
                Link::Root(block) => store.free(self.id, block)?,
                // This live child is drained; its caller removes the parent link.
                Link::Child(address) => releases.push(store, self.id, address)?,
            }
        }
        Ok(empty)
    }
    /// Remove at most `budget` entries, releasing their references and payloads.
    /// Drain a cursor-order prefix without decoding keys or values. Work is
    /// proportional to entries removed plus bounded directory depth; repeat
    /// across messages to clear a large map while keeping its identity usable.
    pub fn clear_step<S: StoreWrite + ?Sized>(&self, store: &mut S, budget: usize) -> Result<u64> {
        mutation(store, |store| {
            if budget == 0 {
                return Ok(0);
            }
            let mut meta = self.meta(store)?;
            let Some(root) = meta.root else {
                return Ok(0);
            };
            let mut remaining = budget;
            let mut releases = SlotReleases::new();
            if self.clear_node(store, Link::Root(root), 0, &mut remaining, &mut releases)? {
                meta.root = None;
            }
            releases.flush(store, self.id)?;
            let removed = (budget - remaining) as u64;
            meta.len -= removed;
            store.set_meta(self.id, meta)?;
            Ok(removed)
        })
    }
    // Upgrade continuations save an owned logical key, never a private address.
    // Their source remains unchanged until conversion finishes.
    pub(crate) fn cursor_after<S: StoreRead + ?Sized>(
        &self,
        store: &S,
        after: &K,
    ) -> Result<HashMapCursor<K, V>> {
        let meta = self.meta(store)?;
        let Some(root) = meta.root else {
            return Err(Error::Corrupt("upgrade source entry disappeared"));
        };
        let hash = after.stable_hash()?;
        let mut link = Link::Root(root);
        let mut pending = Vec::new();
        for depth in 0..=16 {
            match self.read_node(store, link)? {
                Node::Branch(children) => {
                    if depth == 16 {
                        return Err(Error::Corrupt("hash directory height"));
                    }
                    let selected = nibble(hash, depth);
                    for address in children[selected + 1..]
                        .iter()
                        .rev()
                        .copied()
                        .filter(|address| *address != 0)
                    {
                        pending.push(Link::Child(address));
                    }
                    if children[selected] == 0 {
                        break;
                    }
                    link = Link::Child(children[selected]);
                }
                Node::Leaf(mut groups) => {
                    let Some(group) = groups.iter().position(|group| group.hash == hash) else {
                        break;
                    };
                    let mut entry = match groups[group].data {
                        GroupData::Inline(bytes) => {
                            if Self::inline_key(&bytes)? == *after {
                                groups.truncate(group);
                                return Ok(HashMapCursor {
                                    map: *self,
                                    store: store.store_id(),
                                    revision: meta.revision,
                                    pending,
                                    groups,
                                    entry: EntryId::default(),
                                    done: false,
                                });
                            }
                            break;
                        }
                        GroupData::Chain(head) => head,
                    };
                    while !entry.is_none() {
                        let (header, key) = self.read_header_key(store, entry)?;
                        if key == *after {
                            groups.truncate(group);
                            return Ok(HashMapCursor {
                                map: *self,
                                store: store.store_id(),
                                revision: meta.revision,
                                pending,
                                groups,
                                entry: header.next,
                                done: false,
                            });
                        }
                        entry = header.next;
                    }
                    break;
                }
            }
        }
        Err(Error::Corrupt("upgrade source entry disappeared"))
    }
    pub fn cursor<S: StoreRead + ?Sized>(&self, store: &S) -> Result<HashMapCursor<K, V>> {
        let meta = self.meta(store)?;
        Ok(HashMapCursor {
            map: *self,
            store: store.store_id(),
            revision: meta.revision,
            pending: meta.root.map(Link::Root).into_iter().collect(),
            groups: Vec::new(),
            entry: EntryId::default(),
            done: false,
        })
    }
}

/// An owned, transient cursor. Any map mutation invalidates it. It cannot be
/// decoded from arbitrary bytes or used with another Store identity.
pub struct HashMapCursor<K, V> {
    map: HashMap<K, V>,
    store: StoreId,
    revision: u64,
    pending: Vec<Link>,
    groups: Vec<Group>,
    entry: EntryId,
    done: bool,
}
impl<K: StableHash + Eq, V: Codec> HashMapCursor<K, V> {
    fn advance<S: StoreRead + ?Sized>(&mut self, store: &S) -> Result<Option<EntryValue>> {
        if self.done {
            return Ok(None);
        }
        if store.store_id() != self.store {
            return Err(Error::WrongStore);
        }
        let meta = self.map.meta(store)?;
        if meta.revision != self.revision {
            return Err(Error::StaleCursor);
        }
        loop {
            if !self.entry.is_none() {
                let entry = self.entry;
                let header = self.map.read_header(store, entry)?;
                self.entry = header.next;
                return Ok(Some(EntryValue::External { entry, header }));
            }
            if let Some(group) = self.groups.pop() {
                match group.data {
                    GroupData::Inline(pair) => return Ok(Some(EntryValue::Inline(pair))),
                    GroupData::Chain(head) => self.entry = head,
                }
                continue;
            }
            let Some(link) = self.pending.pop() else {
                self.done = true;
                return Ok(None);
            };
            match self.map.read_node(store, link)? {
                Node::Leaf(groups) => self.groups = groups,
                Node::Branch(children) => {
                    for address in children.into_iter().rev().filter(|address| *address != 0) {
                        self.pending.push(Link::Child(address))
                    }
                }
            }
        }
    }
    pub fn next<S: StoreRead + ?Sized>(&mut self, store: &S) -> Result<Option<(K, V)>> {
        let result = self.advance(store).and_then(|entry| {
            entry
                .map(|entry| match entry {
                    EntryValue::Inline(pair) => Ok((
                        HashMap::<K, V>::inline_key(&pair)?,
                        HashMap::<K, V>::inline_value(&pair)?,
                    )),
                    EntryValue::External { entry, header } => Ok((
                        self.map.read_key(store, entry, header)?,
                        self.map.read_value(store, entry, header)?,
                    )),
                })
                .transpose()
        });
        if !matches!(result, Ok(Some(_))) {
            self.done = true
        }
        result
    }
    pub fn next_key<S: StoreRead + ?Sized>(&mut self, store: &S) -> Result<Option<K>> {
        let result = self.advance(store).and_then(|entry| {
            entry
                .map(|entry| match entry {
                    EntryValue::Inline(pair) => HashMap::<K, V>::inline_key(&pair),
                    EntryValue::External { entry, header } => {
                        self.map.read_key(store, entry, header)
                    }
                })
                .transpose()
        });
        if !matches!(result, Ok(Some(_))) {
            self.done = true
        }
        result
    }
}

/// A hash set sharing the map's layout, hash contract and bounded growth.
pub struct HashSet<K>(HashMap<K, ()>);
impl<K> Copy for HashSet<K> {}
impl<K> Clone for HashSet<K> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<K> core::fmt::Debug for HashSet<K> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("HashSet").field(&self.0).finish()
    }
}
impl<K> HashSet<K> {
    pub const fn from_id(id: ResourceId) -> Self {
        Self(HashMap::from_id(id))
    }
    pub const fn id(&self) -> ResourceId {
        self.0.id()
    }
}
impl<K: StableHash + Eq> Codec for HashSet<K> {
    const SCHEMA: u64 = HashMap::<K, ()>::SCHEMA;
    const CONTRACT: cdk_rsx_store::codec::ContractId = HashMap::<K, ()>::CONTRACT;
    const MAX_SIZE: usize = HashMap::<K, ()>::MAX_SIZE;
    const FIXED_SIZE: Option<usize> = Some(Self::MAX_SIZE);
    const OBJECT_ALIGN: usize = ResourceId::OBJECT_ALIGN;
    const OBJECT_CONTRACT: cdk_rsx_store::codec::ContractId = HashMap::<K, ()>::OBJECT_CONTRACT;
    const REFERENCE_DEPTH: Option<u32> = HashMap::<K, ()>::REFERENCE_DEPTH;
    const VALIDATE: () = HashMap::<K, ()>::VALIDATE;
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.0.encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        Ok(Self(HashMap::decode(bytes)?))
    }
    fn encode_fixed(&self, out: &mut [u8]) -> Result<()> {
        self.0.encode_fixed(out)
    }
    fn encode_object(&self, out: &mut [u8]) -> Result<()> {
        self.encode_fixed(out)
    }
    fn decode_object(bytes: &[u8]) -> Result<Self> {
        Self::decode(bytes)
    }
    fn visit_references(&self, f: &mut dyn FnMut(ResourceId)) {
        self.0.visit_references(f)
    }
}
impl<K: StableHash + Eq> HashSet<K> {
    pub fn new<S: StoreWrite + ?Sized>(store: &mut S) -> Result<Self> {
        HashMap::new(store).map(Self)
    }
    pub fn len<S: StoreRead + ?Sized>(&self, store: &S) -> Result<u64> {
        self.0.len(store)
    }
    pub fn is_empty<S: StoreRead + ?Sized>(&self, store: &S) -> Result<bool> {
        self.0.is_empty(store)
    }
    pub fn contains<S: StoreRead + ?Sized>(&self, store: &S, key: &K) -> Result<bool> {
        self.0.contains_key(store, key)
    }
    pub fn get<S: StoreRead + ?Sized>(&self, store: &S, key: &K) -> Result<Option<K>> {
        Ok(self.0.get_key_value(store, key)?.map(|(key, ())| key))
    }
    pub fn insert<S: StoreWrite + ?Sized>(&self, store: &mut S, key: K) -> Result<bool> {
        mutation(store, |store| {
            Ok(self.0.put_inner(store, key, (), false, false)?.0)
        })
    }
    pub fn remove<S: StoreWrite + ?Sized>(&self, store: &mut S, key: &K) -> Result<bool> {
        self.0.remove(store, key)
    }
    pub fn take<S: StoreWrite + ?Sized>(&self, store: &mut S, key: &K) -> Result<Option<K>> {
        let Some(stored) = self.get(store, key)? else {
            return Ok(None);
        };
        self.0.remove(store, key)?;
        Ok(Some(stored))
    }
    pub fn clear_step<S: StoreWrite + ?Sized>(&self, store: &mut S, budget: usize) -> Result<u64> {
        self.0.clear_step(store, budget)
    }
    pub fn dispose<S: StoreWrite + ?Sized>(&self, store: &mut S) -> Result<()> {
        self.0.dispose(store)
    }
    pub fn cursor<S: StoreRead + ?Sized>(&self, store: &S) -> Result<HashSetCursor<K>> {
        Ok(HashSetCursor(self.0.cursor(store)?))
    }
}
pub struct HashSetCursor<K>(HashMapCursor<K, ()>);
impl<K: StableHash + Eq> HashSetCursor<K> {
    pub fn next<S: StoreRead + ?Sized>(&mut self, store: &S) -> Result<Option<K>> {
        self.0.next_key(store)
    }
}

impl<K: StableHash + Eq, V: Codec> cdk_rsx_store::FixedCodec for HashMap<K, V> {
    const SIZE: usize = ResourceId::MAX_SIZE;
}
impl<K: StableHash + Eq> cdk_rsx_store::FixedCodec for HashSet<K> {
    const SIZE: usize = ResourceId::MAX_SIZE;
}

#[cfg(test)]
mod tests {
    use super::*;
    use cdk_rsx_store::codec::BoundedString;
    use cdk_rsx_store::{HybridMemory, OwnerId, Storage, Store, VecMemory};

    #[test]
    fn fitting_replacements_keep_entry_identity_and_headroom() -> Result<()> {
        type Text = BoundedString<4096>;
        for placement in [Storage::Retained, Storage::Stable] {
            let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
            let owner = OwnerId(711);
            let map = store.write(owner, |tx| {
                tx.with_storage(placement, HashMap::<u64, Text>::new)
            })?;
            for initial in [1000, 3000] {
                let key = initial as u64;
                store.write(owner, |tx| {
                    map.put(tx, key, Text::new("a".repeat(initial))?)
                })?;
                let (identity, capacity) = store.read(owner, |read| {
                    let found = map
                        .locate(read, map.meta(read)?.root, key.stable_hash()?, &key)?
                        .unwrap();
                    let EntryValue::External { entry, header } = found.value else {
                        panic!("variable entry must be external")
                    };
                    Ok((entry, header.capacity))
                })?;
                for size in [1, initial / 2, initial] {
                    store.write(owner, |tx| map.put(tx, key, Text::new("b".repeat(size))?))?;
                    store = Store::open(store.into_memory())?;
                    store.read(owner, |read| {
                        let found = map
                            .locate(read, map.meta(read)?.root, key.stable_hash()?, &key)?
                            .unwrap();
                        let EntryValue::External { entry, header } = found.value else {
                            panic!("variable entry must be external")
                        };
                        assert_eq!(entry, identity);
                        assert_eq!(header.capacity, capacity);
                        assert_eq!(map.get(read, &key)?.unwrap().as_str().len(), size);
                        Ok(())
                    })?;
                }
            }
        }
        Ok(())
    }
    #[derive(Clone, PartialEq, Eq)]
    struct Colliding(u64);
    impl Codec for Colliding {
        const SCHEMA: u64 = 0x4841_5348_5445_5354;
        const MAX_SIZE: usize = 8;
        const FIXED_SIZE: Option<usize> = Some(8);
        const REFERENCE_DEPTH: Option<u32> = Some(0);
        fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
            self.0.encode(out)
        }
        fn decode(bytes: &[u8]) -> Result<Self> {
            Ok(Self(u64::decode(bytes)?))
        }
    }
    impl StableHash for Colliding {
        const HASH_SCHEMA: u64 = 0x4841_5348_5445_5355;
        fn stable_hash(&self) -> Result<u64> {
            Ok(0)
        }
    }

    fn check_resume<K: StableHash + Eq>(
        store: &Store<HybridMemory<VecMemory, VecMemory>>,
        owner: OwnerId,
        map: HashMap<K, u64>,
        absent: K,
    ) -> Result<()> {
        store.read(owner, |read| {
            let mut rows = Vec::new();
            let mut cursor = map.cursor(read)?;
            while let Some(row) = cursor.next(read)? {
                rows.push(row);
            }
            for (index, (key, _)) in rows.iter().enumerate() {
                let mut resumed = map.cursor_after(read, key)?;
                assert_eq!(
                    resumed.next(read)?.map(|(_, value)| value),
                    rows.get(index + 1).map(|(_, value)| *value)
                );
            }
            assert!(matches!(
                map.cursor_after(read, &absent),
                Err(Error::Corrupt("upgrade source entry disappeared"))
            ));
            Ok(())
        })
    }

    #[test]
    fn logical_upgrade_resume_matches_unordered_cursor_after_reopen() -> Result<()> {
        for placement in [Storage::Retained, Storage::Stable] {
            let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
            let owner = OwnerId(712);
            let (ordinary, colliding) = store.write(owner, |tx| {
                tx.with_storage(placement, |tx| {
                    let ordinary = HashMap::<u64, u64>::new(tx)?;
                    let colliding = HashMap::<Colliding, u64>::new(tx)?;
                    for key in 0..321 {
                        ordinary.put(tx, key, key)?;
                    }
                    for key in 0..33 {
                        colliding.put(tx, Colliding(key), key)?;
                    }
                    Ok((ordinary, colliding))
                })
            })?;
            check_resume(&store, owner, ordinary, 1000)?;
            check_resume(&store, owner, colliding, Colliding(1000))?;
            store = Store::open(store.into_memory())?;
            check_resume(&store, owner, ordinary, 1000)?;
            check_resume(&store, owner, colliding, Colliding(1000))?;
        }
        Ok(())
    }
    #[derive(Debug, PartialEq, Eq)]
    struct SelectiveValue(u64);
    impl Codec for SelectiveValue {
        const SCHEMA: u64 = 0x4841_5348_5244_0001;
        const MAX_SIZE: usize = 8;
        const FIXED_SIZE: Option<usize> = Some(8);
        const REFERENCE_DEPTH: Option<u32> = Some(0);
        fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
            self.0.encode(out)
        }
        fn decode(bytes: &[u8]) -> Result<Self> {
            let value = u64::decode(bytes)?;
            if value == 999 {
                return Err(Error::Codec("unselected value was decoded"));
            }
            Ok(Self(value))
        }
    }

    #[test]
    fn fused_point_reads_decode_only_the_matching_collision_value() -> Result<()> {
        for placement in [Storage::Retained, Storage::Stable] {
            let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
            let owner = OwnerId(715);
            let map = store.write(owner, |tx| {
                tx.with_storage(placement, |tx| {
                    let map = HashMap::<Colliding, SelectiveValue>::new(tx)?;
                    map.put(tx, Colliding(1), SelectiveValue(11))?;
                    map.put(tx, Colliding(2), SelectiveValue(999))?;
                    map.put(tx, Colliding(3), SelectiveValue(33))?;
                    Ok(map)
                })
            })?;
            store = Store::open(store.into_memory())?;
            store.read(owner, |read| {
                assert_eq!(map.get(read, &Colliding(1))?, Some(SelectiveValue(11)));
                assert_eq!(
                    map.get_key_value(read, &Colliding(3))?.unwrap().1,
                    SelectiveValue(33)
                );
                assert_eq!(map.get(read, &Colliding(4))?, None);
                assert!(map.contains_key(read, &Colliding(2))?);
                assert!(!map.contains_key(read, &Colliding(4))?);
                assert!(matches!(
                    map.get(read, &Colliding(2)),
                    Err(Error::Codec("unselected value was decoded"))
                ));
                Ok(())
            })?;
        }
        Ok(())
    }

    #[test]
    fn point_reads_cover_zero_width_references_and_large_fixed_values() -> Result<()> {
        use crate::blob::Blob;
        for placement in [Storage::Retained, Storage::Stable] {
            let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
            let owner = OwnerId(716);
            let (zero, references, wide, blob) = store.write(owner, |tx| {
                tx.with_storage(placement, |tx| {
                    let zero = HashMap::<(), ()>::new(tx)?;
                    zero.put(tx, (), ())?;
                    let blob = Blob::new(tx, b"selected payload")?;
                    let references = HashMap::<Colliding, Blob>::new(tx)?;
                    references.put(tx, Colliding(1), blob)?;
                    references.put(tx, Colliding(2), blob)?;
                    let wide = HashMap::<Colliding, [u8; 512]>::new(tx)?;
                    wide.put(tx, Colliding(1), [7; 512])?;
                    wide.put(tx, Colliding(2), [9; 512])?;
                    Ok((zero, references, wide, blob))
                })
            })?;
            store = Store::open(store.into_memory())?;
            store.read(owner, |read| {
                assert_eq!(zero.get(read, &())?, Some(()));
                assert!(zero.contains_key(read, &())?);
                assert_eq!(references.get(read, &Colliding(1))?, Some(blob));
                assert_eq!(references.get(read, &Colliding(3))?, None);
                assert_eq!(read.inbound_refs(blob.resource_id())?, 2);
                assert_eq!(wide.get(read, &Colliding(1))?, Some([7; 512]));
                assert_eq!(wide.get(read, &Colliding(2))?, Some([9; 512]));
                assert_eq!(wide.get(read, &Colliding(3))?, None);
                Ok(())
            })?;
        }
        Ok(())
    }
}
