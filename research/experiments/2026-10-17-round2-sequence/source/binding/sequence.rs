use super::*;
use crate::sequence::{LookupCache, get_cached};
use std::cell::RefCell;

/// An execution-scoped sequence view with bounded indexed-read locality.
///
/// The view owns a header and at most two radix-node windows, loaded lazily by
/// `get`. Queries reuse their immutable admission; updates refresh the windows
/// after any revision change, including mutations through another view.
/// No borrowed persistent bytes or Store borrow survive a method call.
pub struct SequenceView<H, A: Access> {
    pub(super) scope: CollectionAccess<H, A>,
    cache: RefCell<LookupCache>,
}

impl<H, A: Access> SequenceView<H, A> {
    pub(super) fn new(handle: H, access: A) -> Self {
        Self {
            scope: CollectionAccess::new(handle, access),
            cache: RefCell::new(LookupCache::default()),
        }
    }

    pub fn bind<T: MemoryField>(&self, handle: T) -> T::Projection<A> {
        self.scope.bind(handle)
    }

    pub(super) fn get_indexed<T: Codec>(
        &self,
        id: cdk_rsx_store::ResourceId,
        kind: u32,
        position: u64,
    ) -> Result<Option<T>> {
        if let Some(scope) = self.scope.immutable_scope() {
            scope.read(|read| get_cached(read, id, kind, position, &self.cache, true))
        } else {
            self.scope
                .read(|read| get_cached(read, id, kind, position, &self.cache, false))
        }
    }
}

/// A forward iterator over a scoped sequence, retaining no Store borrow.
///
/// Each step returns an owned value and releases its short read borrow. An
/// update iterator checks revisions; a mutation of the same sequence invalidates
/// it. Queries reuse admission because their captured access excludes mutation.
/// The first error is returned once; subsequent steps return `None`. The iterator
/// cannot escape the root access scope or cross an `await`.
pub struct SequenceIter<T, A: Access, H> {
    cursor: crate::sequence::DequeCursor<T>,
    scope: CollectionAccess<H, A>,
    done: bool,
}

pub type DequeIter<T, A> = SequenceIter<T, A, Deque<T>>;
pub type HistoryRingIter<T, A> = SequenceIter<T, A, HistoryRing<T>>;

impl<T: Codec, A: Access, H> SequenceIter<T, A, H> {
    pub(super) fn new(
        cursor: crate::sequence::DequeCursor<T>,
        scope: CollectionAccess<H, A>,
    ) -> Self {
        let done = cursor.remaining() == 0;
        Self {
            cursor,
            scope,
            done,
        }
    }

    /// Number of unconsumed entries, or zero after exhaustion or an error.
    /// A future read may still fail, so this is not an `ExactSizeIterator`.
    pub fn remaining(&self) -> u64 {
        if self.done {
            0
        } else {
            self.cursor.remaining()
        }
    }

    pub fn try_next(&mut self) -> Result<Option<T>> {
        if self.done {
            return Ok(None);
        }
        let result = if let Some(scope) = self.scope.immutable_scope() {
            scope.read(|read| self.cursor.next_admitted(read))
        } else {
            self.scope.read(|read| self.cursor.next(read))
        };
        if !matches!(&result, Ok(Some(_))) || self.cursor.remaining() == 0 {
            self.done = true;
        }
        result
    }

    /// Read at most `limit` entries with one revision check and a short borrow.
    /// A zero limit does not advance or finish the iterator.
    pub fn read_page(&mut self, limit: usize) -> Result<Vec<T>> {
        if self.done || limit == 0 {
            return Ok(Vec::new());
        }
        let result = if let Some(scope) = self.scope.immutable_scope() {
            scope.read(|read| self.cursor.read_validated_page(read, limit))
        } else {
            self.scope.read(|read| self.cursor.read_page(read, limit))
        };
        if result.is_err() || self.cursor.remaining() == 0 {
            self.done = true;
        }
        result
    }
}

impl<T: Codec, A: Access, H> Iterator for SequenceIter<T, A, H> {
    type Item = Result<T>;

    fn next(&mut self) -> Option<Self::Item> {
        self.try_next().transpose()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (0, usize::try_from(self.remaining()).ok())
    }
}

impl<T: Codec, A: Access, H> FusedIterator for SequenceIter<T, A, H> {}

impl<T: Codec, A: Access> SequenceView<Deque<T>, A> {
    pub fn len(&self) -> Result<u64> {
        self.scope.read(|read| self.scope.handle().len(read))
    }

    pub fn is_empty(&self) -> Result<bool> {
        self.scope.read(|read| self.scope.handle().is_empty(read))
    }

    pub fn get(&self, index: u64) -> Result<Option<T>> {
        self.get_indexed(self.scope.handle().id(), crate::sequence::DEQUE_KIND, index)
    }

    pub fn front(&self) -> Result<Option<T>> {
        self.scope.read(|read| self.scope.handle().front(read))
    }

    pub fn back(&self) -> Result<Option<T>> {
        self.scope.read(|read| self.scope.handle().back(read))
    }

    /// Seek once, then read at most `limit` entries in sequence order.
    pub fn read_page(&self, start: u64, limit: usize) -> Result<Vec<T>> {
        self.scope.read(|read| {
            self.scope
                .handle()
                .cursor_at(read, start)?
                .read_validated_page(read, limit)
        })
    }

    pub fn iter(&self) -> Result<DequeIter<T, A>> {
        self.iter_from(0)
    }

    /// Seek once through the chunk index, then traverse linked chunks.
    /// Indices at or beyond the current length yield an empty iterator.
    pub fn iter_from(&self, index: u64) -> Result<DequeIter<T, A>> {
        let cursor = self
            .scope
            .read(|read| self.scope.handle().cursor_at(read, index))?;
        Ok(SequenceIter::new(cursor, self.scope))
    }
}

impl<T: Codec, A: MutAccess> SequenceView<Deque<T>, A> {
    pub fn push_back(&self, value: T) -> Result<()> {
        self.scope
            .write(|write| self.scope.handle().push_back(write, value))
    }

    pub fn push_front(&self, value: T) -> Result<()> {
        self.scope
            .write(|write| self.scope.handle().push_front(write, value))
    }

    pub fn pop_back(&self) -> Result<Option<T>> {
        self.scope
            .write(|write| self.scope.handle().pop_back(write))
    }

    pub fn pop_front(&self) -> Result<Option<T>> {
        self.scope
            .write(|write| self.scope.handle().pop_front(write))
    }

    /// Remove at most `budget` entries from the front; resume in another scope
    /// for bounded cleanup of a larger sequence.
    pub fn truncate_front(&self, budget: usize) -> Result<usize> {
        self.scope
            .write(|write| self.scope.handle().truncate_front(write, budget))
    }
}

impl<T: Codec, A: Access> SequenceView<HistoryRing<T>, A> {
    pub fn len(&self) -> Result<u64> {
        self.scope.read(|read| self.scope.handle().len(read))
    }

    pub fn is_empty(&self) -> Result<bool> {
        self.scope.read(|read| self.scope.handle().is_empty(read))
    }

    pub fn capacity(&self) -> Result<u64> {
        self.scope.read(|read| self.scope.handle().capacity(read))
    }

    pub fn get(&self, sequence: u64) -> Result<Option<T>> {
        self.get_indexed(
            self.scope.handle().id(),
            crate::sequence::RING_KIND,
            sequence,
        )
    }

    pub fn oldest_sequence(&self) -> Result<u64> {
        self.scope
            .read(|read| self.scope.handle().oldest_sequence(read))
    }

    pub fn next_sequence(&self) -> Result<u64> {
        self.scope
            .read(|read| self.scope.handle().next_sequence(read))
    }

    /// Start at `from`, clamped to the oldest retained sequence if it expired.
    pub fn read_page(&self, from: u64, limit: usize) -> Result<Vec<T>> {
        self.scope.read(|read| {
            self.scope
                .handle()
                .cursor_from(read, from)?
                .read_validated_page(read, limit)
        })
    }

    pub fn iter(&self) -> Result<HistoryRingIter<T, A>> {
        let cursor = self.scope.read(|read| self.scope.handle().cursor(read))?;
        Ok(SequenceIter::new(cursor, self.scope))
    }

    /// Seek to an absolute sequence, clamped to the oldest retained sequence.
    /// A sequence at or beyond the end yields an empty iterator.
    pub fn iter_from(&self, sequence: u64) -> Result<HistoryRingIter<T, A>> {
        let cursor = self
            .scope
            .read(|read| self.scope.handle().cursor_from(read, sequence))?;
        Ok(SequenceIter::new(cursor, self.scope))
    }
}

impl<T: Codec, A: MutAccess> SequenceView<HistoryRing<T>, A> {
    /// Append and evict the oldest item when full, returning the new sequence.
    pub fn push(&self, value: T) -> Result<u64> {
        self.scope
            .write(|write| self.scope.handle().push(write, value))
    }
}
