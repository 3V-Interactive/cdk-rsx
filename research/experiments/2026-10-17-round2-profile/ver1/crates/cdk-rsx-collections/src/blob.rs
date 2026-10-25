//! Immutable, independently rooted byte sequences with bounded chunk construction.
//!
//! Payload chunks are indexed by a radix-64 tree, rather than a linked chain.
//! Every allocation belongs to the blob resource, so ordinary store retirement
//! reclaims the payload and its index without decoding application values.
use cdk_rsx_store::storage::BlockWrite;
use cdk_rsx_store::{
    BlockId, Codec, Error, ResourceId, ResourceMeta, Result, StoreRead, StoreWrite,
};

const KIND: u32 = 20;
const SCHEMA: u64 = 0x4943_424c_4f42_0001;
const INDEX_MAGIC: [u8; 8] = *b"ICBIDX01";
const FANOUT: usize = 64;
const INDEX_HEADER: usize = 16;
const INDEX_BYTES: usize = INDEX_HEADER + FANOUT * 16;
const MAX_HEIGHT: u64 = 10;
/// Largest permitted payload chunk. This is independent of allocator page size.
pub const MAX_CHUNK_SIZE: u32 = 65_536;
/// A starting profile, not a claim that this size is optimal on every IC replica.
pub const DEFAULT_CHUNK_SIZE: u32 = 16_000;

/// A sealed immutable blob. This handle is a durable identity, not a Rust pointer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Blob(ResourceId);

/// A durable construction handle. Save it in module memory to resume next message.
/// After `finish`, all copies of this builder refuse further appends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlobBuilder(ResourceId);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlobStats {
    pub bytes: u64,
    pub chunks: u64,
    pub chunk_size: u32,
    /// Zero means a single index node; an empty blob has no index allocation.
    pub index_height: u32,
}

/// A transient position over an immutable blob. It owns no borrowed store access.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlobCursor {
    blob: Blob,
    position: u64,
}

impl BlobBuilder {
    pub fn create<S: StoreWrite + ?Sized>(store: &mut S, chunk_size: u32) -> Result<Self> {
        cdk_rsx_store::storage::mutation(store, |store| {
            if chunk_size == 0 || chunk_size > MAX_CHUNK_SIZE {
                return Err(Error::InvalidInput("blob chunk size must be 1..=65536"));
            }
            let id = store.create_ranked(KIND, SCHEMA, 1)?;
            let mut meta = store.meta(id)?;
            meta.aux = [u64::from(chunk_size), 0, 0, 0];
            store.set_meta(id, meta)?;
            Ok(Self(id))
        })
    }

    pub fn resource_id(self) -> ResourceId {
        self.0
    }

    /// Appends at most one configured chunk of input. It can fill a previous
    /// partial chunk and allocate one new chunk; index growth has bounded depth.
    /// Call this inside the store write scope, propagating any error.
    pub fn append<S: StoreWrite + ?Sized>(self, store: &mut S, bytes: &[u8]) -> Result<()> {
        cdk_rsx_store::storage::mutation(store, |store| {
            let mut meta = checked_meta(store, self.0, false)?;
            if meta.aux[2] != 0 {
                return Err(Error::InvalidInput("blob is sealed"));
            }
            if bytes.len() as u64 > meta.aux[0] {
                return Err(Error::InvalidInput(
                    "append exceeds configured blob chunk size",
                ));
            }
            if bytes.is_empty() {
                return Ok(());
            }
            let new_len = meta
                .len
                .checked_add(bytes.len() as u64)
                .ok_or(Error::Overflow)?;
            // One append touches at most the old partial chunk and one new
            // chunk. Publish both payload windows and length together.
            let mut writes = [BlockWrite {
                block: BlockId::default(),
                offset: 0,
                data: &[],
            }; 2];
            let mut write_count = 0;
            let mut written = 0;
            let mut position = meta.len;
            while written < bytes.len() {
                let chunk_index = position / meta.aux[0];
                let within = position % meta.aux[0];
                let block = if within == 0 {
                    let block = store.alloc(self.0, meta.aux[0])?;
                    insert_chunk(store, self.0, &mut meta, chunk_index, block)?;
                    meta.aux[3] = meta.aux[3].checked_add(1).ok_or(Error::Overflow)?;
                    block
                } else {
                    lookup_chunk(store, self.0, &meta, chunk_index)?
                };
                let count = (bytes.len() - written).min((meta.aux[0] - within) as usize);
                writes[write_count] = BlockWrite {
                    block,
                    offset: within,
                    data: &bytes[written..written + count],
                };
                write_count += 1;
                written += count;
                position += count as u64;
            }
            meta.len = new_len;
            store.write_blocks(self.0, &writes[..write_count], Some(meta))
        })
    }

    /// Publishes immutable contents. Calling finish again returns the same blob.
    pub fn finish<S: StoreWrite + ?Sized>(self, store: &mut S) -> Result<Blob> {
        cdk_rsx_store::storage::mutation(store, |store| {
            let mut meta = checked_meta(store, self.0, false)?;
            if meta.aux[2] == 0 {
                meta.revision = meta.revision.checked_add(1).ok_or(Error::Overflow)?;
                meta.aux[2] = 1;
                store.set_meta(self.0, meta)?;
            }
            Ok(Blob(self.0))
        })
    }

    pub fn stats<S: StoreRead + ?Sized>(self, store: &S) -> Result<BlobStats> {
        Ok(stats_of(&checked_meta(store, self.0, false)?))
    }

    /// Abandon unfinished work. Physical freeing is bounded by reclaim_step.
    pub fn retire<S: StoreWrite + ?Sized>(self, store: &mut S) -> Result<()> {
        cdk_rsx_store::storage::mutation(store, |store| {
            checked_meta(store, self.0, false)?;
            store.retire(self.0)
        })
    }

    /// Request disposal after the final retained builder/blob alias is released.
    pub fn dispose<S: StoreWrite + ?Sized>(self, store: &mut S) -> Result<()> {
        cdk_rsx_store::storage::mutation(store, |store| {
            checked_meta(store, self.0, false)?;
            store.dispose(self.0)
        })
    }
}

impl Blob {
    /// Stores an already bounded buffer using the default allocation profile.
    /// Small payloads use one suitably sized chunk; empty payloads allocate none.
    /// Construction work scales with bytes.len(). Use a persisted BlobBuilder
    /// for payloads that must be built across multiple bounded executions.
    pub fn new<S: StoreWrite + ?Sized>(store: &mut S, bytes: &[u8]) -> Result<Self> {
        let chunk_size = bytes.len().clamp(1, DEFAULT_CHUNK_SIZE as usize) as u32;
        Self::from_bytes(store, bytes, chunk_size)
    }

    /// Convenient construction for an already bounded in-message buffer.
    /// For large payloads, persist a builder and append across executions.
    pub fn from_bytes<S: StoreWrite + ?Sized>(
        store: &mut S,
        bytes: &[u8],
        chunk_size: u32,
    ) -> Result<Self> {
        cdk_rsx_store::storage::mutation(store, |store| {
            let builder = BlobBuilder::create(store, chunk_size)?;
            for chunk in bytes.chunks(chunk_size as usize) {
                builder.append(store, chunk)?;
            }
            builder.finish(store)
        })
    }

    pub fn resource_id(self) -> ResourceId {
        self.0
    }

    /// Recover a typed handle from an identity; operations still validate kind,
    /// schema, owner, liveness and the sealed flag before accessing bytes.
    pub fn from_resource(id: ResourceId) -> Self {
        Self(id)
    }

    pub fn len<S: StoreRead + ?Sized>(self, store: &S) -> Result<u64> {
        Ok(checked_meta(store, self.0, true)?.len)
    }

    pub fn is_empty<S: StoreRead + ?Sized>(self, store: &S) -> Result<bool> {
        Ok(self.len(store)? == 0)
    }

    pub fn stats<S: StoreRead + ?Sized>(self, store: &S) -> Result<BlobStats> {
        Ok(stats_of(&checked_meta(store, self.0, true)?))
    }

    /// Copies up to out.len() bytes, stopping at EOF. offset==len is valid;
    /// offset>len is an error. No whole-blob allocation or decoding occurs.
    pub fn read_range<S: StoreRead + ?Sized>(
        self,
        store: &S,
        offset: u64,
        out: &mut [u8],
    ) -> Result<usize> {
        let meta = checked_meta(store, self.0, true)?;
        if offset > meta.len {
            return Err(Error::Bounds);
        }
        let count = (meta.len - offset).min(out.len() as u64) as usize;
        let mut copied = 0;
        while copied < count {
            let position = offset + copied as u64;
            let chunk_index = position / meta.aux[0];
            let within = position % meta.aux[0];
            let take = (count - copied).min((meta.aux[0] - within) as usize);
            let block = lookup_chunk(store, self.0, &meta, chunk_index)?;
            store.read_block(self.0, block, within, &mut out[copied..copied + take])?;
            copied += take;
        }
        Ok(copied)
    }

    pub fn cursor(self) -> BlobCursor {
        BlobCursor {
            blob: self,
            position: 0,
        }
    }

    /// Explicit lifecycle operation; other retained handles can prevent retirement.
    pub fn retire<S: StoreWrite + ?Sized>(self, store: &mut S) -> Result<()> {
        cdk_rsx_store::storage::mutation(store, |store| {
            checked_meta(store, self.0, true)?;
            store.retire(self.0)
        })
    }

    /// Request disposal after the final retained alias is released.
    pub fn dispose<S: StoreWrite + ?Sized>(self, store: &mut S) -> Result<()> {
        cdk_rsx_store::storage::mutation(store, |store| {
            checked_meta(store, self.0, true)?;
            store.dispose(self.0)
        })
    }
}

impl BlobCursor {
    pub fn position(&self) -> u64 {
        self.position
    }
    pub fn seek<S: StoreRead + ?Sized>(&mut self, store: &S, position: u64) -> Result<()> {
        if position > self.blob.len(store)? {
            return Err(Error::Bounds);
        }
        self.position = position;
        Ok(())
    }
    pub fn read<S: StoreRead + ?Sized>(&mut self, store: &S, out: &mut [u8]) -> Result<usize> {
        let count = self.blob.read_range(store, self.position, out)?;
        self.position += count as u64;
        Ok(count)
    }
}

fn checked_meta<S: StoreRead + ?Sized>(
    store: &S,
    id: ResourceId,
    sealed: bool,
) -> Result<ResourceMeta> {
    let meta = store.meta(id)?;
    if meta.kind != KIND {
        return Err(Error::WrongKind);
    }
    if meta.schema != SCHEMA {
        return Err(Error::SchemaMismatch);
    }
    if meta.aux[0] == 0
        || meta.aux[0] > u64::from(MAX_CHUNK_SIZE)
        || meta.aux[1] > MAX_HEIGHT
        || meta.aux[2] > 1
    {
        return Err(Error::Corrupt("blob metadata"));
    }
    if meta.aux[1] < MAX_HEIGHT && meta.aux[3] > (1u64 << (6 * (meta.aux[1] + 1))) {
        return Err(Error::Corrupt("blob index cannot cover length"));
    }
    let expected_chunks = meta.len / meta.aux[0] + u64::from(meta.len % meta.aux[0] != 0);
    if meta.aux[3] != expected_chunks || meta.root.is_some() != (meta.len != 0) {
        return Err(Error::Corrupt("blob length and index disagree"));
    }
    if sealed && meta.aux[2] != 1 {
        return Err(Error::Busy);
    }
    Ok(meta)
}

fn stats_of(meta: &ResourceMeta) -> BlobStats {
    BlobStats {
        bytes: meta.len,
        chunks: meta.aux[3],
        chunk_size: meta.aux[0] as u32,
        index_height: meta.aux[1] as u32,
    }
}

fn new_index<S: StoreWrite + ?Sized>(
    store: &mut S,
    id: ResourceId,
    height: u64,
) -> Result<BlockId> {
    let mut bytes = [0u8; INDEX_HEADER];
    bytes[..8].copy_from_slice(&INDEX_MAGIC);
    bytes[8..16].copy_from_slice(&height.to_le_bytes());
    store.alloc_initialized(id, INDEX_BYTES as u64, &bytes)
}

/// Read the header and selected radix slot, not the unrelated 63 entries.
/// The allocation length and each byte range still cross the checked Store
/// boundary; direct and copying backends share the same representation checks.
fn read_entry<S: StoreRead + ?Sized>(
    store: &S,
    id: ResourceId,
    block: BlockId,
    height: u64,
    index: usize,
) -> Result<Option<BlockId>> {
    if store.block_len(id, block)? != INDEX_BYTES as u64 {
        return Err(Error::Corrupt("blob index size"));
    }
    let mut header = [0; INDEX_HEADER];
    store.read_block(id, block, 0, &mut header)?;
    if header[..8] != INDEX_MAGIC || read_u64(&header[8..16]) != height {
        return Err(Error::Corrupt("blob index header"));
    }
    let mut slot = [0; 16];
    store.read_block(id, block, (INDEX_HEADER + index * 16) as u64, &mut slot)?;
    let address = read_u64(&slot[..8]);
    let incarnation = read_u64(&slot[8..]);
    match (address, incarnation) {
        (0, 0) => Ok(None),
        (_, 0) => Err(Error::Corrupt("blob index identity")),
        _ => Ok(Some(BlockId {
            offset: address,
            incarnation,
        })),
    }
}

fn write_entry<S: StoreWrite + ?Sized>(
    store: &mut S,
    id: ResourceId,
    index_block: BlockId,
    index: usize,
    value: BlockId,
) -> Result<()> {
    let mut bytes = [0; 16];
    bytes[..8].copy_from_slice(&value.offset.to_le_bytes());
    bytes[8..].copy_from_slice(&value.incarnation.to_le_bytes());
    store.write_block(id, index_block, (INDEX_HEADER + index * 16) as u64, &bytes)
}

fn insert_chunk<S: StoreWrite + ?Sized>(
    store: &mut S,
    id: ResourceId,
    meta: &mut ResourceMeta,
    index: u64,
    chunk: BlockId,
) -> Result<()> {
    if meta.root.is_none() {
        meta.root = Some(new_index(store, id, 0)?);
    }
    // Height 10 already covers all u64 indices (11 groups of six bits).
    while meta.aux[1] < MAX_HEIGHT && index >= (1u64 << (6 * (meta.aux[1] + 1))) {
        let next = new_index(store, id, meta.aux[1] + 1)?;
        write_entry(
            store,
            id,
            next,
            0,
            meta.root.ok_or(Error::Corrupt("missing blob root"))?,
        )?;
        meta.root = Some(next);
        meta.aux[1] += 1;
    }
    let mut current = meta.root.ok_or(Error::Corrupt("missing blob root"))?;
    for height in (0..=meta.aux[1]).rev() {
        let slot = ((index >> (height * 6)) & 63) as usize;
        let existing = read_entry(store, id, current, height, slot)?;
        if height == 0 {
            if existing.is_some() {
                return Err(Error::Corrupt("duplicate blob chunk"));
            }
            return write_entry(store, id, current, slot, chunk);
        }
        current = match existing {
            Some(next) => next,
            None => {
                let next = new_index(store, id, height - 1)?;
                write_entry(store, id, current, slot, next)?;
                next
            }
        };
    }
    Err(Error::Corrupt("blob index traversal"))
}

fn lookup_chunk<S: StoreRead + ?Sized>(
    store: &S,
    id: ResourceId,
    meta: &ResourceMeta,
    index: u64,
) -> Result<BlockId> {
    if index >= meta.aux[3] {
        return Err(Error::Corrupt("blob chunk outside length"));
    }
    let mut current = meta.root.ok_or(Error::Corrupt("missing blob root"))?;
    for height in (0..=meta.aux[1]).rev() {
        let slot = ((index >> (height * 6)) & 63) as usize;
        current = read_entry(store, id, current, height, slot)?
            .ok_or(Error::Corrupt("missing blob chunk"))?;
    }
    if store.block_len(id, current)? != meta.aux[0] {
        return Err(Error::Corrupt("blob chunk size"));
    }
    Ok(current)
}

fn read_u64(bytes: &[u8]) -> u64 {
    u64::from_le_bytes(bytes.try_into().expect("fixed internal field"))
}

impl Codec for Blob {
    const SCHEMA: u64 =
        cdk_rsx_store::codec::combine_schema(0x4943_424c_5246_0001, ResourceId::SCHEMA);
    const MAX_SIZE: usize = ResourceId::ENCODED_SIZE;
    const FIXED_SIZE: Option<usize> = Some(ResourceId::ENCODED_SIZE);
    const OBJECT_ALIGN: usize = ResourceId::OBJECT_ALIGN;
    const CONTRACT: cdk_rsx_store::codec::ContractId = cdk_rsx_store::codec::ContractHash::codec(
        "blob-handle",
        Self::SCHEMA,
        Self::MAX_SIZE,
        Self::REFERENCE_DEPTH,
    )
    .u64(SCHEMA)
    .child(ResourceId::CONTRACT)
    .finish();
    const OBJECT_CONTRACT: cdk_rsx_store::codec::ContractId =
        cdk_rsx_store::codec::object::hash("blob-handle", Self::OBJECT_SIZE, Self::OBJECT_ALIGN)
            .child(Self::CONTRACT)
            .child(ResourceId::OBJECT_CONTRACT)
            .finish();
    const REFERENCE_DEPTH: Option<u32> = Some(1);
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.0.encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        Ok(Self(ResourceId::decode(bytes)?))
    }
    fn encode_fixed(&self, out: &mut [u8]) -> Result<()> {
        self.0.encode_fixed(out)
    }
    fn encode_object(&self, out: &mut [u8]) -> Result<()> {
        self.0.encode_object(out)
    }
    fn decode_object(bytes: &[u8]) -> Result<Self> {
        Ok(Self(ResourceId::decode_object(bytes)?))
    }
    fn visit_references(&self, visit: &mut dyn FnMut(ResourceId)) {
        visit(self.0);
    }
}

impl Codec for BlobBuilder {
    const SCHEMA: u64 =
        cdk_rsx_store::codec::combine_schema(0x4943_4242_5246_0001, ResourceId::SCHEMA);
    const MAX_SIZE: usize = ResourceId::ENCODED_SIZE;
    const FIXED_SIZE: Option<usize> = Some(ResourceId::ENCODED_SIZE);
    const OBJECT_ALIGN: usize = ResourceId::OBJECT_ALIGN;
    const CONTRACT: cdk_rsx_store::codec::ContractId = cdk_rsx_store::codec::ContractHash::codec(
        "blob-builder-handle",
        Self::SCHEMA,
        Self::MAX_SIZE,
        Self::REFERENCE_DEPTH,
    )
    .u64(SCHEMA)
    .child(ResourceId::CONTRACT)
    .finish();
    const OBJECT_CONTRACT: cdk_rsx_store::codec::ContractId = cdk_rsx_store::codec::object::hash(
        "blob-builder-handle",
        Self::OBJECT_SIZE,
        Self::OBJECT_ALIGN,
    )
    .child(Self::CONTRACT)
    .child(ResourceId::OBJECT_CONTRACT)
    .finish();
    const REFERENCE_DEPTH: Option<u32> = Some(1);
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.0.encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        Ok(Self(ResourceId::decode(bytes)?))
    }
    fn encode_fixed(&self, out: &mut [u8]) -> Result<()> {
        self.0.encode_fixed(out)
    }
    fn encode_object(&self, out: &mut [u8]) -> Result<()> {
        self.0.encode_object(out)
    }
    fn decode_object(bytes: &[u8]) -> Result<Self> {
        Ok(Self(ResourceId::decode_object(bytes)?))
    }
    fn visit_references(&self, visit: &mut dyn FnMut(ResourceId)) {
        visit(self.0);
    }
}

impl cdk_rsx_store::FixedCodec for Blob {
    const SIZE: usize = ResourceId::ENCODED_SIZE;
}
impl cdk_rsx_store::FixedCodec for BlobBuilder {
    const SIZE: usize = ResourceId::ENCODED_SIZE;
}
