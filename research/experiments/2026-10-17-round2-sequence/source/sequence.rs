//! Independently rooted, chunked endpoint collections.
//!
//! Small compiled objects use fixed slots in 32-entry chunks without per-value
//! framing. Bounded variable codecs retain lengths. Larger bounded values
//! live in separately allocated blocks. Endpoint operations touch a bounded
//! number of chunks. A pruned radix directory resolves indexed reads in logarithmic
//! work, and linked cursors scan without repeated directory descent. Chunk and
//! radix slots use resource-owned reusable pools; the root control and external
//! values retain checked public allocation identities.
use cdk_rsx_store::codec::with_encoded;
use cdk_rsx_store::storage::{PrivateWrite, read_private_block_with};
use cdk_rsx_store::{
    BlockId, Codec, Error, FixedCodec, ResourceId, ResourceMeta, Result, StoreRead, StoreWrite,
};
use core::marker::PhantomData;
use std::cell::RefCell;

pub(crate) const DEQUE_KIND: u32 = 10;
pub(crate) const RING_KIND: u32 = 11;
const CHUNK_SLOTS: u64 = 32;
const HEADER_BYTES: u64 = 56;
const INDEX_FANOUT: u64 = 32;
const INDEX_BYTES: u64 = INDEX_FANOUT * 8;
const INITIAL_CHUNK: u64 = 1 << 63;
const MAX_INDEX_LEVEL: u64 = 11;
const LINKS_BYTES: u64 = 16;
const INLINE_LIMIT: usize = 64;
const VALUE_LIMIT: usize = 16 * 1024;
const DEQUE_SCHEMA: u64 = 0x4451_5545_5545_0004;
const RING_SCHEMA: u64 = 0x5249_4e47_0000_0004;
pub(crate) const LOG_KIND: u32 = 12;
pub(crate) const LOG_SCHEMA: u64 = 0x4c4f_4700_0000_0004;

fn schema<T: Codec>(family: u64) -> u64 {
    // Both representations participate: fixed slots use the object ABI;
    // variable and external slots use the codec. Const folds for each T.
    cdk_rsx_store::codec::combine_schema(family, cdk_rsx_store::codec::object::schema::<T>())
}

fn object_inline<T: Codec>() -> Option<usize> {
    T::OBJECT_SIZE.filter(|size| *size <= INLINE_LIMIT)
}
fn inline<T: Codec>() -> bool {
    object_inline::<T>().is_some() || T::MAX_SIZE <= INLINE_LIMIT
}
fn slot_width<T: Codec>() -> u64 {
    match object_inline::<T>() {
        Some(size) => size as u64,
        None if inline::<T>() => 8 + T::MAX_SIZE as u64,
        None => 16,
    }
}
/// Prepare the selected persistent representation before changing endpoints or
/// retaining edges. Fixed objects have a compiled width and need no wire codec.
fn with_slot_bytes<T: Codec, R>(value: &T, f: impl FnOnce(&[u8]) -> Result<R>) -> Result<R> {
    let () = const { cdk_rsx_store::codec::validate_codec::<T>() };
    if let Some(size) = object_inline::<T>() {
        let mut bytes = [0; INLINE_LIMIT];
        value.encode_object(&mut bytes[..size])?;
        f(&bytes[..size])
    } else {
        with_encoded(value, f)
    }
}
fn chunk_bytes<T: Codec>() -> u64 {
    LINKS_BYTES + CHUNK_SLOTS * slot_width::<T>()
}
fn slot_offset<T: Codec>(slot: u64) -> Result<u64> {
    if slot >= CHUNK_SLOTS {
        return Err(Error::Corrupt("sequence slot"));
    }
    Ok(LINKS_BYTES + slot * slot_width::<T>())
}
/// An actual payload address scoped to its admitted sequence. It is deliberately
/// not a public generational identity and never enters the reference ledger.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PrivateLink(u64);
fn get_link(bytes: &[u8], at: usize) -> Option<PrivateLink> {
    match number(bytes, at) {
        0 => None,
        offset => Some(PrivateLink(offset)),
    }
}
fn put_link(bytes: &mut [u8], at: usize, link: Option<PrivateLink>) {
    put_number(bytes, at, link.map_or(0, |link| link.0));
}
fn free_private(
    store: &mut (impl StoreWrite + ?Sized),
    id: ResourceId,
    block: PrivateLink,
) -> Result<()> {
    // SAFETY: the exclusive mutation will never follow this allocation again.
    // Any temporarily persisted link is cleared before publication/return;
    // index pruning clears its parent next, and endpoint edits keep the live
    // header locally. No application reentry observes those intermediate bytes.
    unsafe { store.free_private_slot(id, block.0) }
}
// Structural authority for this module: every entry point admits the exported
// resource through `meta::<T>` before resolving its header or private links.
// Chunks and radix nodes never escape as application handles. Freed links are
// never followed again and are removed before publication. A cursor validates
// liveness plus revision before following its cached link. Each lend ends before
// allocation/mutation.
// External variable values retain their checked allocation-length boundary.
fn read_private(
    store: &(impl StoreRead + ?Sized),
    id: ResourceId,
    block: PrivateLink,
    offset: u64,
    out: &mut [u8],
) -> Result<()> {
    // SAFETY: callers use admitted, current sequence links and a range proved
    // by the fixed header/index/chunk layout. The backend still checks bounds.
    unsafe { store.read_private_block(id, block.0, offset, out) }
}
fn read_private_with<T>(
    store: &(impl StoreRead + ?Sized),
    id: ResourceId,
    block: PrivateLink,
    offset: u64,
    len: usize,
    f: impl FnOnce(&[u8]) -> Result<T>,
) -> Result<T> {
    // SAFETY: same structural proof as read_private. The callback returns an
    // owned value and cannot retain the lent byte slice or mutate this Store.
    unsafe { read_private_block_with(store, id, block.0, offset, len, f) }
}
fn write_private(
    store: &mut (impl StoreWrite + ?Sized),
    id: ResourceId,
    writes: &[PrivateWrite<'_>],
    meta: Option<ResourceMeta>,
) -> Result<()> {
    // SAFETY: only this collection mutates these live private allocations.
    // Publication follows complete value preparation; no lent slice survives
    // here. Store checks exported authority and the new public revision.
    unsafe { store.write_private_blocks(id, writes, meta) }
}
fn write_private_one(
    store: &mut (impl StoreWrite + ?Sized),
    id: ResourceId,
    block: PrivateLink,
    offset: u64,
    data: &[u8],
) -> Result<()> {
    write_private(
        store,
        id,
        &[PrivateWrite {
            address: block.0,
            offset,
            data,
        }],
        None,
    )
}
fn number(bytes: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(bytes[at..at + 8].try_into().unwrap())
}
fn put_number(bytes: &mut [u8], at: usize, n: u64) {
    bytes[at..at + 8].copy_from_slice(&n.to_le_bytes());
}
fn get_id(bytes: &[u8], at: usize) -> Option<BlockId> {
    let offset = number(bytes, at);
    let incarnation = number(bytes, at + 8);
    if offset == 0 && incarnation == 0 {
        None
    } else {
        Some(BlockId {
            offset,
            incarnation,
        })
    }
}
fn put_id(bytes: &mut [u8], at: usize, id: Option<BlockId>) {
    put_number(bytes, at, id.map_or(0, |id| id.offset));
    put_number(bytes, at + 8, id.map_or(0, |id| id.incarnation));
}

// The tail position follows from the first slot and public length. Reduce the
// length before addition so even u64::MAX cannot overflow; callers admit first
// below CHUNK_SLOTS before using it.
fn tail_end(first: u64, len: u64) -> u64 {
    if len == 0 {
        0
    } else {
        (first + (len - 1) % CHUNK_SLOTS) % CHUNK_SLOTS + 1
    }
}

#[derive(Clone, Copy, Default)]
struct Header {
    head: Option<PrivateLink>,
    tail: Option<PrivateLink>,
    first: u64,
    // Derived on read; local mutations keep their intermediate endpoint here.
    end: u64,
    index: Option<PrivateLink>,
    index_base: u64,
    index_level: u64,
    first_chunk: u64,
}
impl Header {
    fn read(
        store: &(impl StoreRead + ?Sized),
        id: ResourceId,
        meta: &ResourceMeta,
    ) -> Result<Self> {
        let root = meta.root.ok_or(Error::Corrupt("missing sequence header"))?;
        let mut bytes = [0; HEADER_BYTES as usize];
        read_private(
            store,
            id,
            PrivateLink(root.payload_address()?),
            0,
            &mut bytes,
        )?;
        let first = number(&bytes, 16);
        if first >= CHUNK_SLOTS {
            return Err(Error::Corrupt("sequence endpoints"));
        }
        let header = Self {
            head: get_link(&bytes, 0),
            tail: get_link(&bytes, 8),
            first,
            end: tail_end(first, meta.len),
            index: get_link(&bytes, 24),
            index_base: number(&bytes, 32),
            index_level: number(&bytes, 40),
            first_chunk: number(&bytes, 48),
        };
        if header.index_level > MAX_INDEX_LEVEL
            || (meta.len == 0 && header.index.is_some())
            || (meta.len != 0 && header.head != header.tail && header.index.is_none())
            || (meta.len == 0 && (header.head.is_some() || header.tail.is_some()))
            || (meta.len != 0 && (header.head.is_none() || header.tail.is_none()))
        {
            return Err(Error::Corrupt("sequence endpoints"));
        }
        if meta.len > 0
            && header.head == header.tail
            && (header.end <= header.first || meta.len != header.end - header.first)
        {
            return Err(Error::Corrupt("single chunk sequence length"));
        }
        Ok(header)
    }
    fn encode(self) -> [u8; HEADER_BYTES as usize] {
        let mut bytes = [0; HEADER_BYTES as usize];
        put_link(&mut bytes, 0, self.head);
        put_link(&mut bytes, 8, self.tail);
        put_number(&mut bytes, 16, self.first);
        put_link(&mut bytes, 24, self.index);
        put_number(&mut bytes, 32, self.index_base);
        put_number(&mut bytes, 40, self.index_level);
        put_number(&mut bytes, 48, self.first_chunk);
        bytes
    }
}
fn family(kind: u32) -> Result<u64> {
    match kind {
        DEQUE_KIND => Ok(DEQUE_SCHEMA),
        RING_KIND => Ok(RING_SCHEMA),
        LOG_KIND => Ok(LOG_SCHEMA),
        _ => Err(Error::WrongKind),
    }
}
pub(crate) fn meta<T: Codec>(
    store: &(impl StoreRead + ?Sized),
    id: ResourceId,
    kind: u32,
) -> Result<ResourceMeta> {
    let m = store.meta(id)?;
    if m.kind != kind {
        return Err(Error::WrongKind);
    }
    if m.schema != schema::<T>(family(kind)?) {
        return Err(Error::SchemaMismatch);
    }
    Ok(m)
}
pub(crate) fn create<T: Codec>(
    store: &mut (impl StoreWrite + ?Sized),
    kind: u32,
    aux: [u64; 4],
) -> Result<ResourceId> {
    let () = const { cdk_rsx_store::codec::validate_codec::<T>() };
    let schema = schema::<T>(family(kind)?);
    let id = match cdk_rsx_store::codec::reference_depth_next(T::REFERENCE_DEPTH) {
        Some(depth) => store.create_ranked(kind, schema, depth)?,
        None => store.create(kind, schema)?,
    };
    let root = store.alloc(id, HEADER_BYTES)?;
    let mut m = store.meta(id)?;
    m.root = Some(root);
    m.aux = aux;
    store.set_meta(id, m)?;
    Ok(id)
}

// Index nodes contain only chunk/subtree handles; payload bytes remain separate.
// The root expands around its previous range and contracts after prefix/suffix
// pruning. Thus long-lived rolling queues do not retain abandoned index paths.
fn index_span(level: u64) -> Result<u64> {
    if level > MAX_INDEX_LEVEL {
        return Err(Error::Corrupt("sequence index level"));
    }
    Ok(1 << (5 * (level + 1)))
}
fn index_node<T: Codec>(
    store: &mut (impl StoreWrite + ?Sized),
    id: ResourceId,
) -> Result<PrivateLink> {
    // Co-locate similarly sized private index/data nodes. Wide chunks retain
    // compact directory slots: padding every index to their size would scatter
    // directory reads. This profile is determined entirely by the compiled T.
    let chunk = chunk_bytes::<T>();
    let bytes = if chunk >= INDEX_BYTES && chunk <= 2 * INDEX_BYTES {
        chunk
    } else {
        INDEX_BYTES
    };
    store.alloc_private(id, bytes, &[]).map(PrivateLink)
}
fn index_child(
    store: &(impl StoreRead + ?Sized),
    id: ResourceId,
    node: PrivateLink,
    slot: u64,
) -> Result<Option<PrivateLink>> {
    if slot >= INDEX_FANOUT {
        return Err(Error::Corrupt("sequence index slot"));
    }
    let mut bytes = [0; 8];
    read_private(store, id, node, slot * 8, &mut bytes)?;
    Ok(get_link(&bytes, 0))
}
fn index_set(
    store: &mut (impl StoreWrite + ?Sized),
    id: ResourceId,
    node: PrivateLink,
    slot: u64,
    child: Option<PrivateLink>,
) -> Result<()> {
    if slot >= INDEX_FANOUT {
        return Err(Error::Corrupt("sequence index slot"));
    }
    let mut bytes = [0; 8];
    put_link(&mut bytes, 0, child);
    write_private_one(store, id, node, slot * 8, &bytes)
}
fn index_get(
    store: &(impl StoreRead + ?Sized),
    id: ResourceId,
    h: &Header,
    key: u64,
) -> Result<PrivateLink> {
    let mut relative = key
        .checked_sub(h.index_base)
        .filter(|n| *n < index_span(h.index_level).unwrap_or(0))
        .ok_or(Error::Corrupt("sequence index range"))?;
    let mut node = h.index.ok_or(Error::Corrupt("missing sequence index"))?;
    for level in (0..=h.index_level).rev() {
        let shift = level * 5;
        let slot = relative >> shift;
        node = index_child(store, id, node, slot)?
            .ok_or(Error::Corrupt("missing indexed sequence chunk"))?;
        relative &= (1 << shift) - 1;
    }
    Ok(node)
}
fn index_insert<T: Codec>(
    store: &mut (impl StoreWrite + ?Sized),
    id: ResourceId,
    h: &mut Header,
    key: u64,
    chunk: PrivateLink,
) -> Result<()> {
    if h.index.is_none() {
        h.index = Some(index_node::<T>(store, id)?);
        h.index_base = key.checked_sub(INDEX_FANOUT / 2).ok_or(Error::Overflow)?;
        h.index_level = 0;
    }
    loop {
        let span = index_span(h.index_level)?;
        if key >= h.index_base && key - h.index_base < span {
            break;
        }
        if h.index_level == MAX_INDEX_LEVEL {
            return Err(Error::Capacity);
        }
        let root = index_node::<T>(store, id)?;
        let old_slot = (h.index_base / span).min(INDEX_FANOUT / 2 - 1);
        index_set(store, id, root, old_slot, h.index)?;
        h.index_base -= old_slot * span;
        h.index_level += 1;
        h.index = Some(root);
    }
    let mut relative = key - h.index_base;
    let mut node = h.index.unwrap();
    for level in (1..=h.index_level).rev() {
        let shift = level * 5;
        let slot = relative >> shift;
        node = match index_child(store, id, node, slot)? {
            Some(child) => child,
            None => {
                let child = index_node::<T>(store, id)?;
                index_set(store, id, node, slot, Some(child))?;
                child
            }
        };
        relative &= (1 << shift) - 1;
    }
    if index_child(store, id, node, relative)?.is_some() {
        return Err(Error::Corrupt("duplicate sequence chunk index"));
    }
    index_set(store, id, node, relative, Some(chunk))
}
fn index_remove(
    store: &mut (impl StoreWrite + ?Sized),
    id: ResourceId,
    h: &mut Header,
    key: u64,
    expected: PrivateLink,
) -> Result<()> {
    let mut relative = key
        .checked_sub(h.index_base)
        .filter(|n| *n < index_span(h.index_level).unwrap_or(0))
        .ok_or(Error::Corrupt("sequence index range"))?;
    let mut node = h.index.ok_or(Error::Corrupt("missing sequence index"))?;
    // The directory depth is a compiled bound, not a reason to allocate an
    // execution-heap vector on every chunk retirement.
    let mut path = [(PrivateLink(0), 0); MAX_INDEX_LEVEL as usize + 1];
    let mut depth = 0;
    for level in (0..=h.index_level).rev() {
        let shift = level * 5;
        let slot = relative >> shift;
        path[depth] = (node, slot);
        depth += 1;
        node = index_child(store, id, node, slot)?
            .ok_or(Error::Corrupt("missing indexed sequence chunk"))?;
        relative &= (1 << shift) - 1;
    }
    if node != expected {
        return Err(Error::Corrupt("sequence index/link mismatch"));
    }
    for &(node, slot) in path[..depth].iter().rev() {
        let mut bytes = [0; INDEX_BYTES as usize];
        read_private(store, id, node, 0, &mut bytes)?;
        put_link(&mut bytes, slot as usize * 8, None);
        if (0..INDEX_FANOUT).any(|i| get_link(&bytes, i as usize * 8).is_some()) {
            index_set(store, id, node, slot, None)?;
            break;
        }
        // An empty node is freed immediately. Its parent is cleared by the
        // next iteration, so writing the soon-to-be-freed node is unnecessary.
        free_private(store, id, node)?;
        if h.index == Some(node) {
            h.index = None;
        }
    }
    while h.index_level > 0 {
        let Some(root) = h.index else { break };
        let mut bytes = [0; INDEX_BYTES as usize];
        read_private(store, id, root, 0, &mut bytes)?;
        let mut children = (0..INDEX_FANOUT)
            .filter_map(|i| get_link(&bytes, i as usize * 8).map(|child| (i, child)));
        let Some((slot, child)) = children.next() else {
            return Err(Error::Corrupt("empty sequence index root"));
        };
        if children.next().is_some() {
            break;
        }
        h.index_base = h
            .index_base
            .checked_add(slot * (1 << (h.index_level * 5)))
            .ok_or(Error::Overflow)?;
        h.index_level -= 1;
        h.index = Some(child);
        free_private(store, id, root)?;
    }
    Ok(())
}
fn locate(
    store: &(impl StoreRead + ?Sized),
    id: ResourceId,
    h: &Header,
    index: u64,
    len: u64,
) -> Result<(PrivateLink, u64)> {
    let position = h.first.checked_add(index).ok_or(Error::Overflow)?;
    if position < CHUNK_SLOTS {
        return Ok((
            h.head.ok_or(Error::Corrupt("missing sequence head"))?,
            position,
        ));
    }
    if index >= len.saturating_sub(h.end) {
        return Ok((
            h.tail.ok_or(Error::Corrupt("missing sequence tail"))?,
            position % CHUNK_SLOTS,
        ));
    }
    let key = h
        .first_chunk
        .checked_add(position / CHUNK_SLOTS)
        .ok_or(Error::Overflow)?;
    Ok((index_get(store, id, h, key)?, position % CHUNK_SLOTS))
}
fn links(
    store: &(impl StoreRead + ?Sized),
    id: ResourceId,
    chunk: PrivateLink,
) -> Result<(Option<PrivateLink>, Option<PrivateLink>)> {
    let mut bytes = [0; LINKS_BYTES as usize];
    read_private(store, id, chunk, 0, &mut bytes)?;
    Ok((get_link(&bytes, 0), get_link(&bytes, 8)))
}
fn link(
    store: &mut (impl StoreWrite + ?Sized),
    id: ResourceId,
    chunk: PrivateLink,
    at: u64,
    target: Option<PrivateLink>,
) -> Result<()> {
    let mut bytes = [0; 8];
    put_link(&mut bytes, 0, target);
    write_private_one(store, id, chunk, at, &bytes)
}
fn new_chunk<T: Codec>(
    store: &mut (impl StoreWrite + ?Sized),
    id: ResourceId,
    prev: Option<PrivateLink>,
    next: Option<PrivateLink>,
) -> Result<PrivateLink> {
    let mut bytes = [0; LINKS_BYTES as usize];
    put_link(&mut bytes, 0, prev);
    put_link(&mut bytes, 8, next);
    store
        .alloc_private(id, chunk_bytes::<T>(), &bytes)
        .map(PrivateLink)
}

fn references<T: Codec>(value: &T) -> Vec<ResourceId> {
    let mut refs = Vec::new();
    if T::REFERENCE_DEPTH == Some(0) {
        return refs;
    }
    value.visit_references(&mut |id| refs.push(id));
    refs
}
fn decode_inline<T: Codec>(bytes: &[u8]) -> Result<T> {
    if object_inline::<T>().is_some() {
        T::decode_object(bytes)
    } else {
        let size = number(bytes, 0);
        if size > T::MAX_SIZE as u64 {
            return Err(Error::Corrupt("inline sequence length"));
        }
        T::decode(&bytes[8..8 + size as usize])
    }
}
fn read_external<T: Codec>(
    store: &(impl StoreRead + ?Sized),
    id: ResourceId,
    bytes: &[u8],
) -> Result<T> {
    let block = get_id(bytes, 0).ok_or(Error::Corrupt("missing sequence value"))?;
    cdk_rsx_store::storage::read_bounded_block_with(
        store,
        id,
        block,
        8,
        8 + T::MAX_SIZE.min(VALUE_LIMIT) as u64,
        |payload| {
            if payload.len() < 8 {
                return Err(Error::Corrupt("sequence value length"));
            }
            let size = number(payload, 0);
            if size > VALUE_LIMIT as u64
                || size > T::MAX_SIZE as u64
                || payload.len() as u64 != size + 8
            {
                return Err(Error::Corrupt("sequence value length"));
            }
            T::decode(&payload[8..])
        },
    )
}
fn read_value<T: Codec>(
    store: &(impl StoreRead + ?Sized),
    id: ResourceId,
    chunk: PrivateLink,
    slot: u64,
) -> Result<T> {
    let offset = slot_offset::<T>(slot)?;
    if inline::<T>() {
        read_private_with(
            store,
            id,
            chunk,
            offset,
            slot_width::<T>() as usize,
            decode_inline::<T>,
        )
    } else {
        let mut bytes = [0; 16];
        read_private(store, id, chunk, offset, &mut bytes)?;
        read_external(store, id, &bytes)
    }
}
/// One complete slot is prepared before publication. The persistent payload
/// may be allocated first, but readers cannot observe it until this slot and
/// the sequence endpoints are published together in the exclusive write scope.
struct SlotWrite {
    block: PrivateLink,
    offset: u64,
    bytes: [u8; 8 + INLINE_LIMIT],
    len: usize,
}
impl SlotWrite {
    fn write(&self) -> PrivateWrite<'_> {
        PrivateWrite {
            address: self.block.0,
            offset: self.offset,
            data: &self.bytes[..self.len],
        }
    }
}
fn prepare_value<T: Codec>(
    store: &mut (impl StoreWrite + ?Sized),
    id: ResourceId,
    chunk: PrivateLink,
    slot: u64,
    bytes: &[u8],
) -> Result<SlotWrite> {
    let mut slot_write = SlotWrite {
        block: chunk,
        offset: slot_offset::<T>(slot)?,
        bytes: [0; 8 + INLINE_LIMIT],
        len: slot_width::<T>() as usize,
    };
    if let Some(size) = object_inline::<T>() {
        if bytes.len() != size {
            return Err(Error::Codec("fixed sequence object length"));
        }
        slot_write.bytes[..size].copy_from_slice(bytes);
    } else if inline::<T>() {
        put_number(&mut slot_write.bytes, 0, bytes.len() as u64);
        slot_write.bytes[8..8 + bytes.len()].copy_from_slice(bytes);
    } else {
        let mut payload = Vec::with_capacity(8 + bytes.len());
        payload.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
        payload.extend_from_slice(bytes);
        let value = store.alloc_initialized(id, payload.len() as u64, &payload)?;
        put_id(&mut slot_write.bytes, 0, Some(value));
    }
    Ok(slot_write)
}
/// Tail-only edits publish the slot and public length without rewriting the
/// header. Front edits change one stored endpoint word. Slot/header edits and
/// public metadata advance the resource revision once; allocator/edge mutations
/// remain independently checked by Store.
fn publish(
    store: &mut (impl StoreWrite + ?Sized),
    id: ResourceId,
    meta: ResourceMeta,
    before: Header,
    after: Header,
    slot: Option<&SlotWrite>,
) -> Result<()> {
    // Compare only persisted fields. `end` is reconstructed from first/len on
    // the next read and must never cause an otherwise unnecessary header write.
    let mut bytes = [0; HEADER_BYTES as usize];
    let (offset, len) = if before.head == after.head
        && before.tail == after.tail
        && before.index == after.index
        && before.index_base == after.index_base
        && before.index_level == after.index_level
        && before.first_chunk == after.first_chunk
    {
        if before.first == after.first {
            (0, 0)
        } else {
            put_number(&mut bytes, 0, after.first);
            (16, 8)
        }
    } else {
        bytes = after.encode();
        (0, HEADER_BYTES as usize)
    };
    let root = meta.root.ok_or(Error::Corrupt("missing sequence header"))?;
    let header_write = PrivateWrite {
        address: root.payload_address()?,
        offset,
        data: &bytes[..len],
    };
    match (slot, len != 0) {
        (Some(slot), true) => write_private(store, id, &[slot.write(), header_write], Some(meta)),
        (None, true) => write_private(store, id, &[header_write], Some(meta)),
        (Some(slot), false) => write_private(store, id, &[slot.write()], Some(meta)),
        (None, false) => store.set_meta(id, meta),
    }
}

fn free_value<T: Codec>(
    store: &mut (impl StoreWrite + ?Sized),
    id: ResourceId,
    chunk: PrivateLink,
    slot: u64,
) -> Result<()> {
    if !inline::<T>() {
        let mut bytes = [0; 16];
        read_private(store, id, chunk, slot_offset::<T>(slot)?, &mut bytes)?;
        store.free(
            id,
            get_id(&bytes, 0).ok_or(Error::Corrupt("missing sequence value"))?,
        )?;
    }
    Ok(())
}
pub(crate) fn push<T: Codec>(
    store: &mut (impl StoreWrite + ?Sized),
    id: ResourceId,
    kind: u32,
    value: T,
    front: bool,
    next_position: Option<u64>,
) -> Result<()> {
    let m = meta::<T>(store, id, kind)?;
    push_with_meta(store, id, m, value, front, next_position)
}
/// The caller checked this metadata in the same exclusive write scope.
pub(crate) fn push_with_meta<T: Codec>(
    store: &mut (impl StoreWrite + ?Sized),
    id: ResourceId,
    mut m: ResourceMeta,
    value: T,
    front: bool,
    next_position: Option<u64>,
) -> Result<()> {
    with_slot_bytes(&value, |bytes| {
        if bytes.len() > VALUE_LIMIT {
            return Err(Error::Capacity);
        }
        let mut h = Header::read(store, id, &m)?;
        let before = h;
        let slot = push_into(store, id, &mut m, &mut h, &value, bytes, front)?;
        if let Some(next) = next_position {
            m.aux[1] = next;
        }
        publish(store, id, m, before, h, Some(&slot))
    })
}
fn push_into<T: Codec>(
    store: &mut (impl StoreWrite + ?Sized),
    id: ResourceId,
    m: &mut ResourceMeta,
    h: &mut Header,
    value: &T,
    bytes: &[u8],
    front: bool,
) -> Result<SlotWrite> {
    let next_len = m.len.checked_add(1).ok_or(Error::Overflow)?;
    for target in references(value) {
        store.retain(id, target)?;
    }
    if m.len == 0 {
        let chunk = new_chunk::<T>(store, id, None, None)?;
        h.head = Some(chunk);
        h.tail = Some(chunk);
        h.first = CHUNK_SLOTS / 2;
        h.end = h.first;
        h.first_chunk = INITIAL_CHUNK;
    }
    let slot = if front {
        if h.first == 0 {
            if h.index.is_none() {
                let key = h.first_chunk;
                let head = h.head.unwrap();
                index_insert::<T>(store, id, h, key, head)?;
            }
            let chunk = new_chunk::<T>(store, id, None, h.head)?;
            h.first_chunk = h.first_chunk.checked_sub(1).ok_or(Error::Overflow)?;
            let key = h.first_chunk;
            index_insert::<T>(store, id, h, key, chunk)?;
            link(store, id, h.head.unwrap(), 0, Some(chunk))?;
            h.head = Some(chunk);
            h.first = CHUNK_SLOTS;
        }
        h.first -= 1;
        prepare_value::<T>(store, id, h.head.unwrap(), h.first, bytes)?
    } else {
        if h.end == CHUNK_SLOTS {
            if h.index.is_none() {
                let key = h.first_chunk;
                let head = h.head.unwrap();
                index_insert::<T>(store, id, h, key, head)?;
            }
            let chunk = new_chunk::<T>(store, id, h.tail, None)?;
            let key = h
                .first_chunk
                .checked_add(h.first.checked_add(m.len).ok_or(Error::Overflow)? / CHUNK_SLOTS)
                .ok_or(Error::Overflow)?;
            index_insert::<T>(store, id, h, key, chunk)?;
            link(store, id, h.tail.unwrap(), 8, Some(chunk))?;
            h.tail = Some(chunk);
            h.end = 0;
        }
        let slot = prepare_value::<T>(store, id, h.tail.unwrap(), h.end, bytes)?;
        h.end += 1;
        slot
    };
    m.len = next_len;
    Ok(slot)
}
pub(crate) fn pop<T: Codec>(
    store: &mut (impl StoreWrite + ?Sized),
    id: ResourceId,
    kind: u32,
    front: bool,
) -> Result<Option<T>> {
    let mut m = meta::<T>(store, id, kind)?;
    if m.len == 0 {
        return Ok(None);
    }
    let mut h = Header::read(store, id, &m)?;
    let before = h;
    let value = pop_into::<T>(store, id, &mut m, &mut h, front, true)?
        .ok_or(Error::Corrupt("missing captured sequence value"))?;
    publish(store, id, m, before, h, None)?;
    Ok(Some(value))
}
fn pop_into<T: Codec>(
    store: &mut (impl StoreWrite + ?Sized),
    id: ResourceId,
    m: &mut ResourceMeta,
    h: &mut Header,
    front: bool,
    capture: bool,
) -> Result<Option<T>> {
    let (chunk, slot) = if front {
        (h.head.unwrap(), h.first)
    } else {
        (h.tail.unwrap(), h.end - 1)
    };
    // Leaf contracts carry no persistent edges. Discarding them needs only
    // allocation/endpoint bookkeeping; callers returning the old value still
    // decode it, and reference-bearing values always run the complete visitor.
    let value = if capture || T::REFERENCE_DEPTH != Some(0) {
        Some(read_value::<T>(store, id, chunk, slot)?)
    } else {
        None
    };
    if let Some(value) = &value {
        for target in references(value) {
            store.release(id, target)?;
        }
    }
    free_value::<T>(store, id, chunk, slot)?;
    m.len -= 1;
    if m.len == 0 {
        let key = h.first_chunk;
        if h.index.is_some() {
            index_remove(store, id, h, key, chunk)?;
        }
        free_private(store, id, chunk)?;
        *h = Header::default();
    } else if front {
        h.first += 1;
        if h.first == CHUNK_SLOTS {
            let next = links(store, id, chunk)?
                .1
                .ok_or(Error::Corrupt("missing next sequence chunk"))?;
            link(store, id, next, 0, None)?;
            let key = h.first_chunk;
            index_remove(store, id, h, key, chunk)?;
            h.first_chunk = h.first_chunk.checked_add(1).ok_or(Error::Overflow)?;
            free_private(store, id, chunk)?;
            h.head = Some(next);
            h.first = 0;
        }
    } else {
        h.end -= 1;
        if h.end == 0 {
            let prev = links(store, id, chunk)?
                .0
                .ok_or(Error::Corrupt("missing previous sequence chunk"))?;
            link(store, id, prev, 8, None)?;
            let key = h
                .first_chunk
                .checked_add(h.first.checked_add(m.len).ok_or(Error::Overflow)? / CHUNK_SLOTS)
                .ok_or(Error::Overflow)?;
            index_remove(store, id, h, key, chunk)?;
            free_private(store, id, chunk)?;
            h.tail = Some(prev);
            h.end = CHUNK_SLOTS;
        }
    }
    if m.len != 0 && h.head == h.tail && h.index.is_some() {
        let key = h.first_chunk;
        let chunk = h.head.unwrap();
        index_remove(store, id, h, key, chunk)?;
    }
    Ok(value)
}
/// Discard a validated prefix without publishing each item separately. Inline
/// leaf values need no payload access: skip the active span, then reuse the
/// endpoint removal path once to retire a chunk or update a partial endpoint.
/// External allocations and reference-bearing entries retain per-item cleanup.
fn discard_front_into<T: Codec>(
    store: &mut (impl StoreWrite + ?Sized),
    id: ResourceId,
    m: &mut ResourceMeta,
    h: &mut Header,
    count: usize,
) -> Result<()> {
    let mut remaining = count as u64;
    while remaining != 0 {
        let span = if inline::<T>() && T::REFERENCE_DEPTH == Some(0) {
            remaining.min(CHUNK_SLOTS - h.first).min(m.len)
        } else {
            1
        };
        let skipped = span - 1;
        h.first += skipped;
        m.len -= skipped;
        pop_into::<T>(store, id, m, h, true, false)?;
        remaining -= span;
    }
    Ok(())
}
/// Prune a caller-validated log interval with one endpoint/metadata publication.
pub(crate) fn prune_log<T: Codec>(
    store: &mut (impl StoreWrite + ?Sized),
    id: ResourceId,
    mut m: ResourceMeta,
    count: usize,
) -> Result<()> {
    if count == 0 {
        return Ok(());
    }
    let first = m.aux[0].checked_add(count as u64).ok_or(Error::Overflow)?;
    if count as u64 > m.len {
        return Err(Error::Bounds);
    }
    let mut h = Header::read(store, id, &m)?;
    let before = h;
    discard_front_into::<T>(store, id, &mut m, &mut h, count)?;
    m.aux[0] = first;
    publish(store, id, m, before, h, None)
}
pub(crate) fn get<T: Codec>(
    store: &(impl StoreRead + ?Sized),
    id: ResourceId,
    kind: u32,
    index: u64,
) -> Result<Option<T>> {
    let m = meta::<T>(store, id, kind)?;
    get_with_meta(store, id, &m, index)
}
// The caller validated this descriptor during the same immutable read.
pub(crate) fn get_with_meta<T: Codec>(
    store: &(impl StoreRead + ?Sized),
    id: ResourceId,
    m: &ResourceMeta,
    index: u64,
) -> Result<Option<T>> {
    if index >= m.len {
        return Ok(None);
    }
    let h = Header::read(store, id, m)?;
    let (chunk, slot) = locate(store, id, &h, index, m.len)?;
    read_value::<T>(store, id, chunk, slot).map(Some)
}

// Scoped indexed reads retain owned facts only. Each cache belongs to exactly
// one SequenceView and its captured access capability, never to a Store or TLS.
#[derive(Default)]
pub(crate) struct LookupCache {
    state: Option<LookupState>,
}

struct LookupState {
    revision: u64,
    len: u64,
    base: u64,
    header: Header,
    // The top two levels cover many indexed reads without repeatedly touching
    // the same private node. Deeper levels keep their narrow single-child read.
    nodes: [Option<IndexWindow>; 2],
}

struct IndexWindow {
    address: PrivateLink,
    bytes: [u8; INDEX_BYTES as usize],
}

impl LookupState {
    fn locate(
        &mut self,
        store: &(impl StoreRead + ?Sized),
        id: ResourceId,
        index: u64,
    ) -> Result<(PrivateLink, u64)> {
        let h = &self.header;
        let position = h.first.checked_add(index).ok_or(Error::Overflow)?;
        if position < CHUNK_SLOTS {
            return Ok((
                h.head.ok_or(Error::Corrupt("missing sequence head"))?,
                position,
            ));
        }
        if index >= self.len.saturating_sub(h.end) {
            return Ok((
                h.tail.ok_or(Error::Corrupt("missing sequence tail"))?,
                position % CHUNK_SLOTS,
            ));
        }
        let key = h
            .first_chunk
            .checked_add(position / CHUNK_SLOTS)
            .ok_or(Error::Overflow)?;
        let mut relative = key
            .checked_sub(h.index_base)
            .filter(|n| *n < index_span(h.index_level).unwrap_or(0))
            .ok_or(Error::Corrupt("sequence index range"))?;
        let mut node = h.index.ok_or(Error::Corrupt("missing sequence index"))?;
        for level in (0..=h.index_level).rev() {
            let shift = level * 5;
            let slot = relative >> shift;
            let window = (h.index_level - level) as usize;
            let child = if let Some(cached) = self.nodes.get_mut(window) {
                if cached.as_ref().is_none_or(|saved| saved.address != node) {
                    let mut bytes = [0; INDEX_BYTES as usize];
                    // index_node initializes all 256 bytes. This owned copy
                    // ends the backing read before replacing the cached window.
                    read_private(store, id, node, 0, &mut bytes)?;
                    *cached = Some(IndexWindow {
                        address: node,
                        bytes,
                    });
                }
                // The admitted index range proves slot < INDEX_FANOUT.
                get_link(&cached.as_ref().unwrap().bytes, (slot * 8) as usize)
            } else {
                index_child(store, id, node, slot)?
            };
            node = child.ok_or(Error::Corrupt("missing indexed sequence chunk"))?;
            relative &= (1 << shift) - 1;
        }
        Ok((node, position % CHUNK_SLOTS))
    }
}

// `immutable` is supplied only by the sealed exact-scope proof in SequenceView.
// Otherwise re-admit on every operation, before consulting revision or links.
pub(crate) fn get_cached<T: Codec>(
    store: &(impl StoreRead + ?Sized),
    id: ResourceId,
    kind: u32,
    position: u64,
    cache: &RefCell<LookupCache>,
    immutable: bool,
) -> Result<Option<T>> {
    let () = const { cdk_rsx_store::codec::validate_codec::<T>() };
    let (chunk, slot) = {
        let mut cache = cache.borrow_mut();
        if cache.state.is_none() || !immutable {
            let m = meta::<T>(store, id, kind)?;
            if cache
                .state
                .as_ref()
                .is_none_or(|state| state.revision != m.revision)
            {
                cache.state = None;
                let base = match kind {
                    RING_KIND => m.aux[1]
                        .checked_sub(m.len)
                        .ok_or(Error::Corrupt("ring sequence"))?,
                    LOG_KIND => {
                        if m.aux[1].checked_sub(m.aux[0]) != Some(m.len) {
                            return Err(Error::Corrupt("append log positions"));
                        }
                        m.aux[0]
                    }
                    _ => 0,
                };
                if position
                    .checked_sub(base)
                    .is_none_or(|index| index >= m.len)
                {
                    return Ok(None);
                }
                cache.state = Some(LookupState {
                    revision: m.revision,
                    len: m.len,
                    base,
                    header: Header::read(store, id, &m)?,
                    nodes: [None, None],
                });
            }
        }
        let state = cache.state.as_mut().unwrap();
        let Some(index) = position
            .checked_sub(state.base)
            .filter(|index| *index < state.len)
        else {
            return Ok(None);
        };
        state.locate(store, id, index)?
    };
    // A codec may perform nested immutable reads. Release the cache RefMut
    // before invoking it; the same Store read still excludes any mutation.
    read_value::<T>(store, id, chunk, slot).map(Some)
}

/// A durable handle to a chunked double-ended queue. Copying it does not clone data.
#[derive(Debug)]
pub struct Deque<T> {
    id: ResourceId,
    marker: PhantomData<fn() -> T>,
}
impl<T> Copy for Deque<T> {}
impl<T> Clone for Deque<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T: Codec> Deque<T> {
    pub fn new(store: &mut (impl StoreWrite + ?Sized)) -> Result<Self> {
        cdk_rsx_store::storage::mutation(store, |store| {
            Ok(Self::from_id(create::<T>(store, DEQUE_KIND, [0; 4])?))
        })
    }
    pub const fn from_id(id: ResourceId) -> Self {
        Self {
            id,
            marker: PhantomData,
        }
    }
    pub const fn id(self) -> ResourceId {
        self.id
    }
    pub fn len(&self, store: &(impl StoreRead + ?Sized)) -> Result<u64> {
        Ok(meta::<T>(store, self.id, DEQUE_KIND)?.len)
    }
    pub fn is_empty(&self, store: &(impl StoreRead + ?Sized)) -> Result<bool> {
        Ok(self.len(store)? == 0)
    }
    pub fn push_back(&self, store: &mut (impl StoreWrite + ?Sized), value: T) -> Result<()> {
        cdk_rsx_store::storage::mutation(store, |store| {
            push(store, self.id, DEQUE_KIND, value, false, None)
        })
    }
    pub fn push_front(&self, store: &mut (impl StoreWrite + ?Sized), value: T) -> Result<()> {
        cdk_rsx_store::storage::mutation(store, |store| {
            push(store, self.id, DEQUE_KIND, value, true, None)
        })
    }
    pub fn pop_back(&self, store: &mut (impl StoreWrite + ?Sized)) -> Result<Option<T>> {
        cdk_rsx_store::storage::mutation(store, |store| pop(store, self.id, DEQUE_KIND, false))
    }
    pub fn pop_front(&self, store: &mut (impl StoreWrite + ?Sized)) -> Result<Option<T>> {
        cdk_rsx_store::storage::mutation(store, |store| pop(store, self.id, DEQUE_KIND, true))
    }
    /// Resolve the chunk through the radix directory in O(log32(chunks)) reads.
    pub fn get(&self, store: &(impl StoreRead + ?Sized), index: u64) -> Result<Option<T>> {
        get(store, self.id, DEQUE_KIND, index)
    }
    pub fn front(&self, store: &(impl StoreRead + ?Sized)) -> Result<Option<T>> {
        self.get(store, 0)
    }
    pub fn back(&self, store: &(impl StoreRead + ?Sized)) -> Result<Option<T>> {
        let meta = meta::<T>(store, self.id, DEQUE_KIND)?;
        if meta.len == 0 {
            Ok(None)
        } else {
            get_with_meta(store, self.id, &meta, meta.len - 1)
        }
    }
    /// Remove at most `budget` entries; remaining work can resume next execution.
    pub fn truncate_front(
        &self,
        store: &mut (impl StoreWrite + ?Sized),
        budget: usize,
    ) -> Result<usize> {
        cdk_rsx_store::storage::mutation(store, |store| {
            let mut m = meta::<T>(store, self.id, DEQUE_KIND)?;
            let removed = m.len.min(budget as u64) as usize;
            if removed == 0 {
                return Ok(0);
            }
            let mut h = Header::read(store, self.id, &m)?;
            let before = h;
            discard_front_into::<T>(store, self.id, &mut m, &mut h, removed)?;
            publish(store, self.id, m, before, h, None)?;
            Ok(removed)
        })
    }
    pub fn cursor(&self, store: &(impl StoreRead + ?Sized)) -> Result<DequeCursor<T>> {
        self.cursor_at(store, 0)
    }
    /// Seek once through the index, then scan linked chunks in order.
    pub fn cursor_at(
        &self,
        store: &(impl StoreRead + ?Sized),
        index: u64,
    ) -> Result<DequeCursor<T>> {
        DequeCursor::at(store, self.id, DEQUE_KIND, index)
    }
    /// Retire the whole resource. Store reclamation releases its persisted edges.
    pub fn retire(self, store: &mut (impl StoreWrite + ?Sized)) -> Result<()> {
        cdk_rsx_store::storage::mutation(store, |store| {
            meta::<T>(store, self.id, DEQUE_KIND)?;
            store.retire(self.id)
        })
    }
    /// Request bounded disposal of this collection and its referenced descendants.
    /// Retained aliases keep their resources usable until the final pin is released.
    pub fn dispose(self, store: &mut (impl StoreWrite + ?Sized)) -> Result<()> {
        cdk_rsx_store::storage::mutation(store, |store| {
            meta::<T>(store, self.id, DEQUE_KIND)?;
            store.dispose(self.id)
        })
    }
}
/// FIFO use of [`Deque`]: `push_back` and `pop_front`.
pub type Queue<T> = Deque<T>;
pub type PersistentDeque<T> = Deque<T>;
pub type PersistentQueue<T> = Deque<T>;

/// A revision-checked forward cursor. It owns no persistent borrows.
#[derive(Debug)]
pub struct DequeCursor<T> {
    id: ResourceId,
    kind: u32,
    revision: u64,
    chunk: Option<PrivateLink>,
    slot: u64,
    remaining: u64,
    marker: PhantomData<fn() -> T>,
}
impl<T: Codec> DequeCursor<T> {
    pub(crate) fn new(
        store: &(impl StoreRead + ?Sized),
        id: ResourceId,
        kind: u32,
    ) -> Result<Self> {
        Self::at(store, id, kind, 0)
    }
    pub(crate) fn at(
        store: &(impl StoreRead + ?Sized),
        id: ResourceId,
        kind: u32,
        index: u64,
    ) -> Result<Self> {
        let m = meta::<T>(store, id, kind)?;
        Self::at_with_meta(store, id, kind, &m, index)
    }
    /// Caller admitted the exact kind/schema during this same immutable read.
    pub(crate) fn at_with_meta(
        store: &(impl StoreRead + ?Sized),
        id: ResourceId,
        kind: u32,
        m: &ResourceMeta,
        index: u64,
    ) -> Result<Self> {
        let h = Header::read(store, id, &m)?;
        let (chunk, slot) = if index < m.len {
            let (chunk, slot) = locate(store, id, &h, index, m.len)?;
            (Some(chunk), slot)
        } else {
            (None, 0)
        };
        Ok(Self {
            id,
            kind,
            revision: m.revision,
            chunk,
            slot,
            remaining: m.len.saturating_sub(index),
            marker: PhantomData,
        })
    }
    pub fn remaining(&self) -> u64 {
        self.remaining
    }
    pub fn next(&mut self, store: &(impl StoreRead + ?Sized)) -> Result<Option<T>> {
        if meta::<T>(store, self.id, self.kind)?.revision != self.revision {
            return Err(Error::StaleCursor);
        }
        self.next_admitted(store)
    }
    /// Reuse construction admission only within an immutable scope or an
    /// uninterrupted collection read. Never call across an intervening write.
    pub(crate) fn next_admitted(&mut self, store: &(impl StoreRead + ?Sized)) -> Result<Option<T>> {
        self.advance(store)
    }
    /// Read at most `limit` entries, validating the revision once for this
    /// immutable read. Work and returned memory are bounded by the requested
    /// item count and the collection's per-entry codec limit.
    pub fn read_page(&mut self, store: &(impl StoreRead + ?Sized), limit: usize) -> Result<Vec<T>> {
        if meta::<T>(store, self.id, self.kind)?.revision != self.revision {
            return Err(Error::StaleCursor);
        }
        self.read_validated_page(store, limit)
    }
    /// The cursor was constructed or revision-checked in the same immutable
    /// operation. Never call across an intervening mutation.
    pub(crate) fn read_validated_page(
        &mut self,
        store: &(impl StoreRead + ?Sized),
        limit: usize,
    ) -> Result<Vec<T>> {
        let count = self.remaining.min(limit as u64) as usize;
        let mut values = Vec::with_capacity(count);
        let width = slot_width::<T>() as usize;
        while values.len() < count {
            let chunk = self.chunk.ok_or(Error::Corrupt("cursor chunk"))?;
            let run = (count - values.len()).min((CHUNK_SLOTS - self.slot) as usize);
            // This range contains only requested live slots, never an entire
            // sequence or unrelated allocation. The maximum is one chunk.
            // Fixed zero-width objects intentionally decode the empty slice
            // `run` times; chunks_exact(0) would not represent that layout.
            read_private_with(
                store,
                self.id,
                chunk,
                slot_offset::<T>(self.slot)?,
                run * width,
                |bytes| {
                    for index in 0..run {
                        let slot = &bytes[index * width..(index + 1) * width];
                        values.push(if inline::<T>() {
                            decode_inline::<T>(slot)?
                        } else {
                            // Nested immutable reads keep the external block's
                            // identity/length checks; the outer slot lend ends
                            // before any mutation can occur.
                            read_external::<T>(store, self.id, slot)?
                        });
                    }
                    Ok(())
                },
            )?;
            self.remaining -= run as u64;
            self.slot += run as u64;
            if self.remaining != 0 && self.slot == CHUNK_SLOTS {
                self.chunk = links(store, self.id, chunk)?.1;
                self.slot = 0;
            }
        }
        Ok(values)
    }
    fn advance(&mut self, store: &(impl StoreRead + ?Sized)) -> Result<Option<T>> {
        if self.remaining == 0 {
            return Ok(None);
        }
        let chunk = self.chunk.ok_or(Error::Corrupt("cursor chunk"))?;
        let value = read_value::<T>(store, self.id, chunk, self.slot)?;
        self.remaining -= 1;
        self.slot += 1;
        if self.remaining != 0 && self.slot == CHUNK_SLOTS {
            self.chunk = links(store, self.id, chunk)?.1;
            self.slot = 0;
        }
        Ok(Some(value))
    }
}

/// Fixed retained-count history with absolute, never-wrapping sequence numbers.
#[derive(Debug)]
pub struct HistoryRing<T> {
    id: ResourceId,
    marker: PhantomData<fn() -> T>,
}
impl<T> Copy for HistoryRing<T> {}
impl<T> Clone for HistoryRing<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T: Codec> HistoryRing<T> {
    pub fn new(store: &mut (impl StoreWrite + ?Sized), capacity: u64) -> Result<Self> {
        cdk_rsx_store::storage::mutation(store, |store| {
            if capacity == 0 {
                return Err(Error::InvalidInput("ring capacity must be positive"));
            }
            Ok(Self::from_id(create::<T>(
                store,
                RING_KIND,
                [capacity, 0, 0, 0],
            )?))
        })
    }
    pub const fn from_id(id: ResourceId) -> Self {
        Self {
            id,
            marker: PhantomData,
        }
    }
    pub const fn id(self) -> ResourceId {
        self.id
    }
    pub fn len(&self, store: &(impl StoreRead + ?Sized)) -> Result<u64> {
        Ok(meta::<T>(store, self.id, RING_KIND)?.len)
    }
    pub fn is_empty(&self, store: &(impl StoreRead + ?Sized)) -> Result<bool> {
        Ok(self.len(store)? == 0)
    }
    pub fn capacity(&self, store: &(impl StoreRead + ?Sized)) -> Result<u64> {
        Ok(meta::<T>(store, self.id, RING_KIND)?.aux[0])
    }
    pub fn next_sequence(&self, store: &(impl StoreRead + ?Sized)) -> Result<u64> {
        Ok(meta::<T>(store, self.id, RING_KIND)?.aux[1])
    }
    pub fn oldest_sequence(&self, store: &(impl StoreRead + ?Sized)) -> Result<u64> {
        let m = meta::<T>(store, self.id, RING_KIND)?;
        m.aux[1]
            .checked_sub(m.len)
            .ok_or(Error::Corrupt("ring sequence"))
    }
    /// Append and evict the oldest item when full, returning this item's sequence.
    pub fn push(&self, store: &mut (impl StoreWrite + ?Sized), value: T) -> Result<u64> {
        cdk_rsx_store::storage::mutation(store, |store| {
            let mut m = meta::<T>(store, self.id, RING_KIND)?;
            let sequence = m.aux[1];
            let next = sequence.checked_add(1).ok_or(Error::Overflow)?;
            if m.aux[0] == 0 || m.len > m.aux[0] {
                return Err(Error::Corrupt("ring capacity"));
            }
            // Encoding and position validation precede eviction. The IC owns
            // rollback; one exclusive operation publishes the resulting state.
            with_slot_bytes(&value, |bytes| {
                if bytes.len() > VALUE_LIMIT {
                    return Err(Error::Capacity);
                }
                let mut h = Header::read(store, self.id, &m)?;
                let before = h;
                if m.len == m.aux[0] {
                    pop_into::<T>(store, self.id, &mut m, &mut h, true, false)?;
                }
                let slot = push_into(store, self.id, &mut m, &mut h, &value, bytes, false)?;
                m.aux[1] = next;
                publish(store, self.id, m, before, h, Some(&slot))?;
                Ok(sequence)
            })
        })
    }
    pub fn get(&self, store: &(impl StoreRead + ?Sized), sequence: u64) -> Result<Option<T>> {
        let m = meta::<T>(store, self.id, RING_KIND)?;
        let oldest = m.aux[1]
            .checked_sub(m.len)
            .ok_or(Error::Corrupt("ring sequence"))?;
        if sequence < oldest || sequence >= m.aux[1] {
            return Ok(None);
        }
        get_with_meta(store, self.id, &m, sequence - oldest)
    }
    pub fn cursor(&self, store: &(impl StoreRead + ?Sized)) -> Result<DequeCursor<T>> {
        DequeCursor::new(store, self.id, RING_KIND)
    }
    /// Seek to an absolute sequence, clamped to the oldest retained sequence.
    pub fn cursor_from(
        &self,
        store: &(impl StoreRead + ?Sized),
        sequence: u64,
    ) -> Result<DequeCursor<T>> {
        let m = meta::<T>(store, self.id, RING_KIND)?;
        let oldest = m.aux[1]
            .checked_sub(m.len)
            .ok_or(Error::Corrupt("ring sequence"))?;
        DequeCursor::at_with_meta(
            store,
            self.id,
            RING_KIND,
            &m,
            sequence.saturating_sub(oldest),
        )
    }
    pub fn retire(self, store: &mut (impl StoreWrite + ?Sized)) -> Result<()> {
        cdk_rsx_store::storage::mutation(store, |store| {
            meta::<T>(store, self.id, RING_KIND)?;
            store.retire(self.id)
        })
    }
    /// Request bounded disposal of this collection and its referenced descendants.
    /// Retained aliases keep their resources usable until the final pin is released.
    pub fn dispose(self, store: &mut (impl StoreWrite + ?Sized)) -> Result<()> {
        cdk_rsx_store::storage::mutation(store, |store| {
            meta::<T>(store, self.id, RING_KIND)?;
            store.dispose(self.id)
        })
    }
}

macro_rules! handle_codec {
    ($ty:ident, $family:expr_2021) => {
        impl<T: Codec> Codec for $ty<T> {
            const CONTRACT: cdk_rsx_store::codec::ContractId =
                cdk_rsx_store::codec::ContractHash::codec(
                    "sequence",
                    Self::SCHEMA,
                    Self::MAX_SIZE,
                    Self::REFERENCE_DEPTH,
                )
                .u64($family)
                .child(ResourceId::CONTRACT)
                .child(T::CONTRACT)
                .child(T::OBJECT_CONTRACT)
                .finish();
            const OBJECT_ALIGN: usize = 8;
            const OBJECT_CONTRACT: cdk_rsx_store::codec::ContractId = Self::CONTRACT;
            const SCHEMA: u64 = cdk_rsx_store::codec::combine_schema(
                cdk_rsx_store::codec::combine_schema($family, T::SCHEMA),
                ResourceId::SCHEMA,
            );
            const MAX_SIZE: usize = ResourceId::ENCODED_SIZE;
            const FIXED_SIZE: Option<usize> = Some(ResourceId::ENCODED_SIZE);
            const VALIDATE: () = cdk_rsx_store::codec::validate_codec::<T>();
            const REFERENCE_DEPTH: Option<u32> =
                cdk_rsx_store::codec::reference_depth_next(T::REFERENCE_DEPTH);
            fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
                self.id.encode(out)
            }
            fn encode_fixed(&self, out: &mut [u8]) -> Result<()> {
                self.id.encode_fixed(out)
            }
            fn decode(bytes: &[u8]) -> Result<Self> {
                Ok(Self::from_id(ResourceId::decode(bytes)?))
            }
            fn visit_references(&self, visitor: &mut dyn FnMut(ResourceId)) {
                visitor(self.id);
            }
        }
        impl<T: Codec> FixedCodec for $ty<T> {
            const SIZE: usize = ResourceId::SIZE;
        }
    };
}
handle_codec!(Deque, DEQUE_SCHEMA);
handle_codec!(HistoryRing, RING_SCHEMA);

#[cfg(test)]
mod tests {
    use super::*;
    use cdk_rsx_store::{HybridMemory, OwnerId, Storage, Store, VecMemory};

    #[test]
    fn derived_tail_handles_all_slots_and_extreme_lengths() {
        for first in 0..CHUNK_SLOTS {
            for len in [
                0,
                1,
                15,
                16,
                31,
                32,
                33,
                63,
                64,
                65,
                u64::MAX - 31,
                u64::MAX,
            ] {
                let expected = if len == 0 {
                    0
                } else {
                    ((u128::from(first) + u128::from(len) - 1) % u128::from(CHUNK_SLOTS) + 1) as u64
                };
                assert_eq!(tail_end(first, len), expected, "first={first}, len={len}");
            }
        }
    }

    #[test]
    fn corrupt_first_slot_rejects_before_tail_arithmetic() -> Result<()> {
        for placement in [Storage::Retained, Storage::Stable] {
            for first in [CHUNK_SLOTS, u64::MAX] {
                let mut store =
                    Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
                let queue = store.write(OwnerId(714), |write| {
                    write.with_storage(placement, |write| {
                        let queue = Deque::new(write)?;
                        queue.push_back(write, 17u64)?;
                        let meta = meta::<u64>(write, queue.id, DEQUE_KIND)?;
                        write.write_block(
                            queue.id,
                            meta.root.unwrap(),
                            16,
                            &first.to_le_bytes(),
                        )?;
                        Ok(queue)
                    })
                })?;
                store = Store::open(store.into_memory())?;
                assert_eq!(
                    store.read(OwnerId(714), |read| queue.get(read, 0)),
                    Err(Error::Corrupt("sequence endpoints"))
                );
            }
        }
        Ok(())
    }

    #[test]
    fn typed_slots_decode_invalid_boolean_bytes_without_native_transmutation() -> Result<()> {
        for placement in [Storage::Retained, Storage::Stable] {
            let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
            let queue = store.write(OwnerId(713), |write| {
                write.with_storage(placement, |write| {
                    let queue = Deque::new(write)?;
                    queue.push_back(write, false)?;
                    let meta = meta::<bool>(write, queue.id, DEQUE_KIND)?;
                    let header = Header::read(write, queue.id, &meta)?;
                    // Deliberately corrupt an admitted slot through trusted
                    // infrastructure; the direct path must still decode bool.
                    write_private_one(
                        write,
                        queue.id,
                        header.head.unwrap(),
                        slot_offset::<bool>(header.first)?,
                        &[2],
                    )?;
                    Ok(queue)
                })
            })?;
            store = Store::open(store.into_memory())?;
            assert!(matches!(
                store.read(OwnerId(713), |read| queue.get(read, 0)),
                Err(Error::Codec(_))
            ));
        }
        Ok(())
    }
}
