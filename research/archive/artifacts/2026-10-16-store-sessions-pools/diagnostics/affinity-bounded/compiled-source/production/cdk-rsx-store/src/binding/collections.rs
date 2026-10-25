use super::*;
use crate::collections::{
    blob::{Blob, BlobBuilder, BlobStats},
    log::{AppendLog, LogPage, PruneProgress},
    map::{Map, Set},
    nodes::{NodeId, NodeStore},
    sequence::{Deque, HistoryRing},
    spatial::{RTree, Rect, SearchCursor, SearchPage},
};

impl<K: Codec + Ord, V: Codec, A: Access> Collection<Map<K, V>, A> {
    pub fn get(&self, key: &K) -> Result<Option<V>> {
        self.access.read(KEY, |r| self.handle.get(r, key))
    }
    pub fn len(&self) -> Result<u64> {
        self.access.read(KEY, |r| self.handle.len(r))
    }
    pub fn contains_key(&self, key: &K) -> Result<bool> {
        self.access.read(KEY, |r| self.handle.contains_key(r, key))
    }
    /// Read at most `limit` entries in key order between the requested bounds.
    pub fn range(
        &self,
        lower: std::ops::Bound<&K>,
        upper: std::ops::Bound<&K>,
        limit: usize,
    ) -> Result<Vec<(K, V)>> {
        self.access
            .read(KEY, |r| self.handle.range(r, lower, upper, limit))
    }
    /// Read ordered keys without requesting their values or reference ledgers.
    pub fn keys(
        &self,
        lower: std::ops::Bound<&K>,
        upper: std::ops::Bound<&K>,
        limit: usize,
    ) -> Result<Vec<K>> {
        self.access
            .read(KEY, |r| self.handle.keys(r, lower, upper, limit))
    }
    /// Seek once, then walk ordered entries within this access scope.
    ///
    /// Each step releases its Store borrow before returning. Other services may
    /// run between update steps, but a mutation of this map invalidates the cursor.
    /// Queries reuse admission because their captured scope excludes mutation.
    pub fn cursor(&self, lower: std::ops::Bound<&K>) -> Result<MapCursor<K, V, A>> {
        let cursor = self.access.read(KEY, |r| self.handle.cursor(r, lower))?;
        Ok(MapCursor {
            cursor,
            access: self.access,
        })
    }
    pub fn storage(&self) -> Result<crate::Storage> {
        self.access.read(KEY, |r| r.storage(self.handle.id()))
    }
}

/// An ordered Map cursor tied to the query or update scope that created it.
///
/// It holds a bounded leaf cache, not a Store borrow. Returned keys and values
/// are owned. The cursor cannot outlive its access scope. Save a key before an
/// await, then create a fresh cursor in the next scope to resume scanning.
pub struct MapCursor<K, V, A: Access> {
    cursor: crate::collections::map::MapCursor<K, V>,
    access: A,
}
impl<K: Codec + Ord, V: Codec, A: Access> MapCursor<K, V, A> {
    /// Return the next entry. An update cursor rejects a changed map revision;
    /// a query cursor's captured access excludes changes for its whole lifetime.
    /// A value step may prefetch up to 4 KiB of the current leaf's payload.
    pub fn next(&mut self) -> Result<Option<(K, V)>> {
        if let Some(scope) = self.access.immutable_scope(KEY) {
            scope.read(|r| self.cursor.next_admitted(r))
        } else {
            self.access.read(KEY, |r| self.cursor.next(r))
        }
    }
    /// Advance without requesting the entry's value or reference ledger.
    pub fn next_key(&mut self) -> Result<Option<K>> {
        if let Some(scope) = self.access.immutable_scope(KEY) {
            scope.read(|r| self.cursor.next_key_admitted(r))
        } else {
            self.access.read(KEY, |r| self.cursor.next_key(r))
        }
    }
}
impl<K: Codec + Ord, V: Codec, A: MutAccess> Collection<Map<K, V>, A> {
    pub fn put(&self, key: K, value: V) -> Result<()> {
        self.access.write(KEY, |w| self.handle.put(w, key, value))
    }
    pub fn take(&self, key: &K) -> Result<Option<V>> {
        self.access.write(KEY, |w| self.handle.take(w, key))
    }
    pub fn remove(&self, key: &K) -> Result<bool> {
        self.access.write(KEY, |w| self.handle.remove(w, key))
    }
}
impl<A: Access> Collection<Blob, A> {
    pub fn len(&self) -> Result<u64> {
        self.access.read(KEY, |r| self.handle.len(r))
    }
    pub fn read_range(&self, offset: u64, out: &mut [u8]) -> Result<usize> {
        self.access
            .read(KEY, |r| self.handle.read_range(r, offset, out))
    }
}
impl<T: Codec, A: Access> Collection<Deque<T>, A> {
    pub fn len(&self) -> Result<u64> {
        self.access.read(KEY, |r| self.handle.len(r))
    }
}
impl<T: Codec, A: MutAccess> Collection<Deque<T>, A> {
    pub fn push_back(&self, value: T) -> Result<()> {
        self.access.write(KEY, |w| self.handle.push_back(w, value))
    }
    pub fn pop_front(&self) -> Result<Option<T>> {
        self.access.write(KEY, |w| self.handle.pop_front(w))
    }
}
impl<T: Codec, A: Access> Collection<HistoryRing<T>, A> {
    pub fn len(&self) -> Result<u64> {
        self.access.read(KEY, |r| self.handle.len(r))
    }
    pub fn values(&self, limit: usize) -> Result<Vec<T>> {
        self.access
            .read(KEY, |r| self.handle.cursor(r)?.read_page(r, limit))
    }
}
impl<T: Codec, A: MutAccess> Collection<HistoryRing<T>, A> {
    pub fn push(&self, value: T) -> Result<u64> {
        self.access.write(KEY, |w| self.handle.push(w, value))
    }
}
impl<A: Access> Collection<RTree, A>
where
    A::Reader: Sized,
{
    pub fn search_page(
        &self,
        area: Rect,
        limit: usize,
        budget: usize,
        cursor: Option<SearchCursor>,
    ) -> Result<SearchPage> {
        self.access.read(KEY, |r| {
            self.handle.search_page(r, area, limit, budget, cursor)
        })
    }
}
impl<A: MutAccess> Collection<RTree, A>
where
    A::Writer: Sized,
{
    pub fn insert(&self, area: Rect, value: u64) -> Result<()> {
        self.access
            .write(KEY, |w| self.handle.insert(w, area, value))
    }
    pub fn remove(&self, area: Rect, value: u64) -> Result<bool> {
        self.access
            .write(KEY, |w| self.handle.remove(w, area, value))
    }
}

impl<K: Codec + Ord, V: Codec> Binding for Map<K, V> {
    type View<'a, A: Access>
        = Collection<Self, A>
    where
        Self: 'a;
    fn view<A: Access>(&self, access: A) -> Self::View<'_, A> {
        Collection {
            handle: *self,
            access,
        }
    }
}

impl<T: Codec, A: Access> Collection<Deque<T>, A> {
    pub fn get(&self, index: u64) -> Result<Option<T>> {
        self.access.read(KEY, |r| self.handle.get(r, index))
    }
    pub fn read_page(&self, start: u64, limit: usize) -> Result<Vec<T>> {
        self.access.read(KEY, |r| {
            self.handle.cursor_at(r, start)?.read_page(r, limit)
        })
    }
}
impl<T: Codec, A: Access> Collection<HistoryRing<T>, A> {
    pub fn get(&self, sequence: u64) -> Result<Option<T>> {
        self.access.read(KEY, |r| self.handle.get(r, sequence))
    }
    pub fn oldest_sequence(&self) -> Result<u64> {
        self.access.read(KEY, |r| self.handle.oldest_sequence(r))
    }
    pub fn next_sequence(&self) -> Result<u64> {
        self.access.read(KEY, |r| self.handle.next_sequence(r))
    }
    /// Starts at `from`, clamped to the oldest retained sequence if it expired.
    pub fn read_page(&self, from: u64, limit: usize) -> Result<Vec<T>> {
        self.access.read(KEY, |r| {
            self.handle.cursor_from(r, from)?.read_page(r, limit)
        })
    }
}
impl<T: Codec, A: Access> Collection<AppendLog<T>, A> {
    pub fn len(&self) -> Result<u64> {
        self.access.read(KEY, |r| self.handle.len(r))
    }
    pub fn get(&self, position: u64) -> Result<Option<T>> {
        self.access.read(KEY, |r| self.handle.get(r, position))
    }
    pub fn first_position(&self) -> Result<u64> {
        self.access.read(KEY, |r| self.handle.first_position(r))
    }
    pub fn next_position(&self) -> Result<u64> {
        self.access.read(KEY, |r| self.handle.next_position(r))
    }
    /// Rejects pruned/out-of-range positions; unlike HistoryRing, does not clamp.
    pub fn read_page(&self, from: u64, limit: usize) -> Result<LogPage<T>> {
        self.access
            .read(KEY, |r| self.handle.read_page(r, from, limit))
    }
}
impl<T: Codec, A: MutAccess> Collection<AppendLog<T>, A> {
    pub fn append(&self, value: T) -> Result<u64> {
        self.access.write(KEY, |w| self.handle.append(w, value))
    }
    pub fn prune_before(&self, before: u64, limit: usize) -> Result<PruneProgress> {
        self.access
            .write(KEY, |w| self.handle.prune_before(w, before, limit))
    }
}
impl<T: Codec, A: Access> Collection<NodeStore<T>, A> {
    pub fn len(&self) -> Result<u64> {
        self.access.read(KEY, |r| self.handle.len(r))
    }
    pub fn get(&self, id: NodeId<T>) -> Result<Option<T>> {
        self.access.read(KEY, |r| self.handle.get(r, id))
    }
    pub fn scan(&self, after: Option<NodeId<T>>, limit: usize) -> Result<Vec<(NodeId<T>, T)>> {
        self.access.read(KEY, |r| self.handle.scan(r, after, limit))
    }
}
impl<T: Codec, A: MutAccess> Collection<NodeStore<T>, A> {
    pub fn insert(&self, value: T) -> Result<NodeId<T>> {
        self.access.write(KEY, |w| self.handle.insert(w, value))
    }
    pub fn edit<O>(&self, id: NodeId<T>, edit: impl FnOnce(&mut T) -> Result<O>) -> Result<O> {
        self.access.write(KEY, |w| self.handle.edit(w, id, edit))
    }
    pub fn remove(&self, id: NodeId<T>) -> Result<bool> {
        self.access.write(KEY, |w| self.handle.remove(w, id))
    }
}
impl<K: Codec + Ord, A: Access> Collection<Set<K>, A> {
    pub fn len(&self) -> Result<u64> {
        self.access.read(KEY, |r| self.handle.len(r))
    }
    pub fn contains(&self, key: &K) -> Result<bool> {
        self.access.read(KEY, |r| self.handle.contains(r, key))
    }
    pub fn range(
        &self,
        lower: std::ops::Bound<&K>,
        upper: std::ops::Bound<&K>,
        limit: usize,
    ) -> Result<Vec<K>> {
        self.access
            .read(KEY, |r| self.handle.range(r, lower, upper, limit))
    }
}
impl<K: Codec + Ord, A: MutAccess> Collection<Set<K>, A> {
    pub fn insert(&self, key: K) -> Result<()> {
        self.access.write(KEY, |w| self.handle.insert(w, key))
    }
    pub fn remove(&self, key: &K) -> Result<bool> {
        self.access.write(KEY, |w| self.handle.remove(w, key))
    }
}
impl<A: Access> Collection<RTree, A>
where
    A::Reader: Sized,
{
    pub fn len(&self) -> Result<u64> {
        self.access.read(KEY, |r| self.handle.len(r))
    }
}
impl<A: Access> Collection<BlobBuilder, A> {
    pub fn stats(&self) -> Result<BlobStats> {
        self.access.read(KEY, |r| self.handle.stats(r))
    }
}
impl<A: MutAccess> Collection<BlobBuilder, A> {
    pub fn append(&self, bytes: &[u8]) -> Result<()> {
        self.access.write(KEY, |w| self.handle.append(w, bytes))
    }
    pub fn finish(&self) -> Result<Blob> {
        self.access.write(KEY, |w| self.handle.finish(w))
    }
}

impl<T: Codec> Binding for Cell<T> {
    type View<'a, A: Access>
        = Collection<Self, A>
    where
        Self: 'a;
    fn view<A: Access>(&self, access: A) -> Self::View<'_, A> {
        Collection {
            handle: *self,
            access,
        }
    }
}

impl<T: Codec> Binding for Deque<T> {
    type View<'a, A: Access>
        = Collection<Self, A>
    where
        Self: 'a;
    fn view<A: Access>(&self, access: A) -> Self::View<'_, A> {
        Collection {
            handle: *self,
            access,
        }
    }
}

impl<T: Codec> Binding for HistoryRing<T> {
    type View<'a, A: Access>
        = Collection<Self, A>
    where
        Self: 'a;
    fn view<A: Access>(&self, access: A) -> Self::View<'_, A> {
        Collection {
            handle: *self,
            access,
        }
    }
}

impl<T: Codec> Binding for AppendLog<T> {
    type View<'a, A: Access>
        = Collection<Self, A>
    where
        Self: 'a;
    fn view<A: Access>(&self, access: A) -> Self::View<'_, A> {
        Collection {
            handle: *self,
            access,
        }
    }
}

impl<T: Codec> Binding for NodeStore<T> {
    type View<'a, A: Access>
        = Collection<Self, A>
    where
        Self: 'a;
    fn view<A: Access>(&self, access: A) -> Self::View<'_, A> {
        Collection {
            handle: *self,
            access,
        }
    }
}

impl<K: Codec + Ord> Binding for Set<K> {
    type View<'a, A: Access>
        = Collection<Self, A>
    where
        Self: 'a;
    fn view<A: Access>(&self, access: A) -> Self::View<'_, A> {
        Collection {
            handle: *self,
            access,
        }
    }
}

impl Binding for Blob {
    type View<'a, A: Access>
        = Collection<Self, A>
    where
        Self: 'a;
    fn view<A: Access>(&self, access: A) -> Self::View<'_, A> {
        Collection {
            handle: *self,
            access,
        }
    }
}

impl Binding for BlobBuilder {
    type View<'a, A: Access>
        = Collection<Self, A>
    where
        Self: 'a;
    fn view<A: Access>(&self, access: A) -> Self::View<'_, A> {
        Collection {
            handle: *self,
            access,
        }
    }
}

impl Binding for RTree {
    type View<'a, A: Access>
        = Collection<Self, A>
    where
        Self: 'a;
    fn view<A: Access>(&self, access: A) -> Self::View<'_, A> {
        Collection {
            handle: *self,
            access,
        }
    }
}
