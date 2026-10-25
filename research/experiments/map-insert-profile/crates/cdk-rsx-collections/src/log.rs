//! A chunked append log with absolute positions and bounded prefix removal.
//!
//! Entries cannot be replaced or reordered. Prefix removal never reuses their
//! positions, including after the log becomes empty. Index and payload chunks
//! use shared resource-owned pools; the log does not reserve a private memory
//! region. Empty classes retain one reusable slab until the log is retired.
//! Store [`super::blob::Blob`] handles for large immutable payloads or sharing
//! the same bytes between several logs. Removing an entry releases its pins;
//! it does not implicitly retire independently owned payload resources.
use super::sequence::{self, DequeCursor, LOG_KIND, LOG_SCHEMA};
use cdk_rsx_store::{
    Codec, Error, FixedCodec, ResourceId, ResourceMeta, Result, StoreRead, StoreWrite,
};
use core::marker::PhantomData;

/// Maximum number of entries returned or removed by one bounded batch.
/// The encoded bytes per entry are independently bounded by the sequence codec.
/// At the 16 KiB entry limit, 256 entries can represent 4 MiB of payload. This
/// ceiling is not an IC message or instruction budget: callers choose a smaller
/// batch for their entry sizes, reference counts and IC execution budget.
pub const MAX_BATCH_ITEMS: usize = 256;

/// A durable append-only sequence. Copying this handle shares the same log.
#[derive(Debug)]
pub struct AppendLog<T> {
    id: ResourceId,
    marker: PhantomData<fn() -> T>,
}

impl<T> Copy for AppendLog<T> {}
impl<T> Clone for AppendLog<T> {
    fn clone(&self) -> Self {
        *self
    }
}

/// A bounded page starting at `start`. The position of `entries[i]` is
/// `start + i`; pass `next` to resume. `end` is the log end observed by this
/// read, so appends between pages do not invalidate saved positions.
/// Prefix pruning can invalidate a saved position; that read returns `Bounds`.
#[derive(Debug, PartialEq, Eq)]
pub struct LogPage<T> {
    pub start: u64,
    pub entries: Vec<T>,
    pub next: u64,
    pub end: u64,
}

/// Progress from one bounded prefix-removal batch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PruneProgress {
    pub removed: usize,
    pub first: u64,
    /// True when the requested exclusive boundary has been reached.
    pub done: bool,
}

impl<T: Codec> AppendLog<T> {
    pub fn new(store: &mut (impl StoreWrite + ?Sized)) -> Result<Self> {
        let () = const { cdk_rsx_store::codec::validate_codec::<T>() };
        cdk_rsx_store::storage::mutation(store, |store| {
            Ok(Self::from_id(sequence::create::<T>(
                store, LOG_KIND, [0; 4],
            )?))
        })
    }

    /// Recover the typed handle. Operations validate its kind, schema, owner
    /// and liveness before accessing persistent contents.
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
        Ok(self.checked_meta(store)?.len)
    }

    pub fn is_empty(&self, store: &(impl StoreRead + ?Sized)) -> Result<bool> {
        Ok(self.len(store)? == 0)
    }

    /// First retained position, or `next_position` when the log is empty.
    pub fn first_position(&self, store: &(impl StoreRead + ?Sized)) -> Result<u64> {
        Ok(self.checked_meta(store)?.aux[0])
    }

    /// Position assigned by the next successful append. Never wraps or resets.
    pub fn next_position(&self, store: &(impl StoreRead + ?Sized)) -> Result<u64> {
        Ok(self.checked_meta(store)?.aux[1])
    }

    /// Append one bounded value, returning its absolute position. Large values
    /// should be represented by immutable Blob handles. No existing entry is
    /// decoded or rewritten. Any failure rolls back through the host execution.
    pub fn append(&self, store: &mut (impl StoreWrite + ?Sized), value: T) -> Result<u64> {
        cdk_rsx_store::storage::mutation(store, |store| {
            let meta = self.checked_meta(store)?;
            let position = meta.aux[1];
            let next = position.checked_add(1).ok_or(Error::Overflow)?;
            sequence::push_with_meta(store, self.id, meta, value, false, Some(next))?;
            Ok(position)
        })
    }

    /// Read an absolute position using the chunk index. Pruned and not-yet-
    /// appended positions return None, without walking intervening chunks.
    pub fn get(&self, store: &(impl StoreRead + ?Sized), position: u64) -> Result<Option<T>> {
        let meta = self.checked_meta(store)?;
        if position < meta.aux[0] || position >= meta.aux[1] {
            return Ok(None);
        }
        sequence::get_with_meta(store, self.id, &meta, position - meta.aux[0])
    }

    /// Stream from the first retained position. The cursor seeks once, then
    /// follows linked chunks; it neither pins the log nor its entry resources.
    /// Appending or pruning invalidates it. Use absolute positions and
    /// [`Self::read_page`] to resume across mutations instead.
    pub fn cursor(&self, store: &(impl StoreRead + ?Sized)) -> Result<DequeCursor<T>> {
        let meta = self.checked_meta(store)?;
        DequeCursor::at_with_meta(store, self.id, LOG_KIND, &meta, 0)
    }

    /// Stream from an absolute position, seeking through the chunk index once.
    /// Starting at the end produces an empty cursor; a pruned or future position
    /// returns [`Error::Bounds`]. Appending or pruning invalidates the cursor.
    pub fn cursor_from(
        &self,
        store: &(impl StoreRead + ?Sized),
        from: u64,
    ) -> Result<DequeCursor<T>> {
        let meta = self.checked_meta(store)?;
        if from < meta.aux[0] || from > meta.aux[1] {
            return Err(Error::Bounds);
        }
        DequeCursor::at_with_meta(store, self.id, LOG_KIND, &meta, from - meta.aux[0])
    }

    /// Seek once through the chunk index, then read sequentially. `max_items`
    /// must be 1..=MAX_BATCH_ITEMS. Starting at the end returns an empty page;
    /// starting outside the retained interval returns Bounds. The next call
    /// needs only an absolute position, not a persisted native cursor.
    pub fn read_page(
        &self,
        store: &(impl StoreRead + ?Sized),
        from: u64,
        max_items: usize,
    ) -> Result<LogPage<T>> {
        check_batch(max_items)?;
        let meta = self.checked_meta(store)?;
        if from < meta.aux[0] || from > meta.aux[1] {
            return Err(Error::Bounds);
        }
        let count = (meta.aux[1] - from).min(max_items as u64) as usize;
        let entries = if count != 0 {
            let mut cursor = DequeCursor::<T>::at_with_meta(
                store,
                self.id,
                LOG_KIND,
                &meta,
                from - meta.aux[0],
            )?;
            cursor.read_validated_page(store, count)?
        } else {
            Vec::new()
        };
        Ok(LogPage {
            start: from,
            next: from + entries.len() as u64,
            end: meta.aux[1],
            entries,
        })
    }

    /// Remove at most `max_items` entries strictly before `before`. Chunks and
    /// their index paths are reused by the shared allocator when empty. A
    /// partial chunk stays allocated for its remaining entries. `before` may
    /// name an already-pruned position, but may not exceed `next_position`.
    /// Resume using the same boundary until `done`; appends do not move it.
    pub fn prune_before(
        &self,
        store: &mut (impl StoreWrite + ?Sized),
        before: u64,
        max_items: usize,
    ) -> Result<PruneProgress> {
        cdk_rsx_store::storage::mutation(store, |store| {
            check_batch(max_items)?;
            let meta = self.checked_meta(store)?;
            if before > meta.aux[1] {
                return Err(Error::Bounds);
            }
            let count = before.saturating_sub(meta.aux[0]).min(max_items as u64) as usize;
            let first = meta.aux[0] + count as u64;
            sequence::prune_log::<T>(store, self.id, meta, count)?;
            Ok(PruneProgress {
                removed: count,
                first,
                done: first >= before,
            })
        })
    }

    /// Retire the whole log. Bounded store reclamation releases all remaining
    /// entry references without requiring an application-level traversal.
    pub fn retire(self, store: &mut (impl StoreWrite + ?Sized)) -> Result<()> {
        cdk_rsx_store::storage::mutation(store, |store| {
            self.checked_meta(store)?;
            store.retire(self.id)
        })
    }

    /// Request bounded disposal of the log and its referenced payload resources.
    /// Shared payloads remain usable while another retained alias pins them.
    pub fn dispose(self, store: &mut (impl StoreWrite + ?Sized)) -> Result<()> {
        cdk_rsx_store::storage::mutation(store, |store| {
            self.checked_meta(store)?;
            store.dispose(self.id)
        })
    }

    fn checked_meta(&self, store: &(impl StoreRead + ?Sized)) -> Result<ResourceMeta> {
        let () = const { cdk_rsx_store::codec::validate_codec::<T>() };
        let meta = sequence::meta::<T>(store, self.id, LOG_KIND)?;
        if meta.aux[1].checked_sub(meta.aux[0]) != Some(meta.len) {
            return Err(Error::Corrupt("append log positions"));
        }
        Ok(meta)
    }
}

fn check_batch(count: usize) -> Result<()> {
    if count == 0 || count > MAX_BATCH_ITEMS {
        return Err(Error::InvalidInput("log batch must be 1..=256 items"));
    }
    Ok(())
}

impl<T: Codec> Codec for AppendLog<T> {
    const CONTRACT: cdk_rsx_store::codec::ContractId = cdk_rsx_store::codec::ContractHash::codec(
        "sequence",
        Self::SCHEMA,
        Self::MAX_SIZE,
        Self::REFERENCE_DEPTH,
    )
    .u64(LOG_SCHEMA)
    .child(ResourceId::CONTRACT)
    .child(T::CONTRACT)
    .child(T::OBJECT_CONTRACT)
    .finish();
    const OBJECT_ALIGN: usize = 8;
    const OBJECT_CONTRACT: cdk_rsx_store::codec::ContractId = Self::CONTRACT;
    const REFERENCE_DEPTH: Option<u32> =
        cdk_rsx_store::codec::reference_depth_next(T::REFERENCE_DEPTH);
    const VALIDATE: () = cdk_rsx_store::codec::validate_codec::<T>();
    const SCHEMA: u64 = cdk_rsx_store::codec::combine_schema(
        cdk_rsx_store::codec::combine_schema(LOG_SCHEMA, T::SCHEMA),
        ResourceId::SCHEMA,
    );
    const MAX_SIZE: usize = ResourceId::ENCODED_SIZE;
    const FIXED_SIZE: Option<usize> = Some(ResourceId::ENCODED_SIZE);

    fn encode_fixed(&self, out: &mut [u8]) -> Result<()> {
        self.id.encode_fixed(out)
    }

    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        let () = Self::VALIDATE;
        self.id.encode(out)
    }

    fn decode(bytes: &[u8]) -> Result<Self> {
        let () = Self::VALIDATE;
        Ok(Self::from_id(ResourceId::decode(bytes)?))
    }

    fn visit_references(&self, visitor: &mut dyn FnMut(ResourceId)) {
        visitor(self.id);
    }
}

impl<T: Codec> FixedCodec for AppendLog<T> {
    const SIZE: usize = ResourceId::ENCODED_SIZE;
}
