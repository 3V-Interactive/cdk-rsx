use super::*;
use std::ops::Bound;

/// A fallible ordered stream. Values are owned and each step releases its Store
/// borrow. A query reuses its immutable admission proof; an update checks the
/// collection revision. Both exhaustion and the first error permanently fuse it.
/// Save an owned key and open a fresh iterator after an await.
pub struct MapCursor<K, V, A: Access, C = crate::map::MapCursor<K, V>> {
    cursor: C,
    scope: CollectionAccess<Map<K, V>, A>,
    end: Bound<K>,
    done: bool,
}
/// A descending stream with the same capability and invalidation rules.
pub type MapReverseCursor<K, V, A> = MapCursor<K, V, A, crate::map::MapReverseCursor<K, V>>;
/// A key-only stream. It does not request payload bytes or reference ledgers.
pub struct MapKeys<K, V, A: Access, C = crate::map::MapCursor<K, V>> {
    cursor: MapCursor<K, V, A, C>,
}
pub type MapReverseKeys<K, V, A> = MapKeys<K, V, A, crate::map::MapReverseCursor<K, V>>;
/// Owned values in key order.
pub struct MapValues<K, V, A: Access, C = crate::map::MapCursor<K, V>> {
    cursor: MapCursor<K, V, A, C>,
}

fn owned_bound<K: Codec>(bound: Bound<&K>) -> Result<Bound<K>> {
    fn copy<K: Codec>(key: &K) -> Result<K> {
        let mut bytes = Vec::new();
        key.encode(&mut bytes)?;
        K::decode(&bytes)
    }
    Ok(match bound {
        Bound::Included(key) => Bound::Included(copy(key)?),
        Bound::Excluded(key) => Bound::Excluded(copy(key)?),
        Bound::Unbounded => Bound::Unbounded,
    })
}

macro_rules! cursor_impl {
    ($raw:ident, $past:expr) => {
        impl<K: Codec + Ord, V: Codec, A: Access> MapCursor<K, V, A, crate::map::$raw<K, V>> {
            /// Read one entry; return an error once, then remain exhausted.
            pub fn try_next(&mut self) -> Result<Option<(K, V)>> {
                if self.done {
                    return Ok(None);
                }
                let result = if let Some(scope) = self.scope.immutable_scope() {
                    scope.read(|r| match self.end.as_ref() {
                        Bound::Unbounded => self.cursor.next_admitted(r),
                        end => self.cursor.next_bounded_admitted(r, end),
                    })
                } else {
                    self.scope.read(|r| match self.end.as_ref() {
                        Bound::Unbounded => self.cursor.next(r),
                        end => self.cursor.next_bounded(r, end),
                    })
                };
                if !matches!(&result, Ok(Some(_))) {
                    self.done = true;
                }
                result
            }
            /// Advance without requesting the selected payload.
            pub fn try_next_key(&mut self) -> Result<Option<K>> {
                if self.done {
                    return Ok(None);
                }
                let result = if let Some(scope) = self.scope.immutable_scope() {
                    scope.read(|r| self.cursor.next_key_admitted(r))
                } else {
                    self.scope.read(|r| self.cursor.next_key(r))
                };
                match result {
                    Ok(Some(key)) if !($past)(&key, self.end.as_ref()) => Ok(Some(key)),
                    Ok(_) => {
                        self.done = true;
                        Ok(None)
                    }
                    Err(error) => {
                        self.done = true;
                        Err(error)
                    }
                }
            }
            pub fn keys(self) -> MapKeys<K, V, A, crate::map::$raw<K, V>> {
                MapKeys { cursor: self }
            }
            pub fn values(self) -> MapValues<K, V, A, crate::map::$raw<K, V>> {
                MapValues { cursor: self }
            }
        }
        impl<K: Codec + Ord, V: Codec, A: Access> Iterator
            for MapCursor<K, V, A, crate::map::$raw<K, V>>
        {
            type Item = Result<(K, V)>;
            fn next(&mut self) -> Option<Self::Item> {
                self.try_next().transpose()
            }
        }
        impl<K: Codec + Ord, V: Codec, A: Access> FusedIterator
            for MapCursor<K, V, A, crate::map::$raw<K, V>>
        {
        }
        impl<K: Codec + Ord, V: Codec, A: Access> MapKeys<K, V, A, crate::map::$raw<K, V>> {
            pub fn try_next(&mut self) -> Result<Option<K>> {
                self.cursor.try_next_key()
            }
        }
        impl<K: Codec + Ord, V: Codec, A: Access> Iterator
            for MapKeys<K, V, A, crate::map::$raw<K, V>>
        {
            type Item = Result<K>;
            fn next(&mut self) -> Option<Self::Item> {
                self.try_next().transpose()
            }
        }
        impl<K: Codec + Ord, V: Codec, A: Access> FusedIterator
            for MapKeys<K, V, A, crate::map::$raw<K, V>>
        {
        }
    };
}
cursor_impl!(MapCursor, |key: &K, bound: Bound<&K>| match bound {
    Bound::Included(end) => key > end,
    Bound::Excluded(end) => key >= end,
    Bound::Unbounded => false,
});
cursor_impl!(MapReverseCursor, |key: &K, bound: Bound<&K>| match bound {
    Bound::Included(end) => key < end,
    Bound::Excluded(end) => key <= end,
    Bound::Unbounded => false,
});
impl<K, V, A: Access, C> MapValues<K, V, A, C>
where
    MapCursor<K, V, A, C>: Iterator<Item = Result<(K, V)>>,
{
    pub fn try_next(&mut self) -> Result<Option<V>> {
        self.next().transpose()
    }
}
impl<K, V, A: Access, C> Iterator for MapValues<K, V, A, C>
where
    MapCursor<K, V, A, C>: Iterator<Item = Result<(K, V)>>,
{
    type Item = Result<V>;
    fn next(&mut self) -> Option<Self::Item> {
        self.cursor.next().map(|item| item.map(|(_, value)| value))
    }
}
impl<K, V, A: Access, C> FusedIterator for MapValues<K, V, A, C> where
    MapCursor<K, V, A, C>: FusedIterator<Item = Result<(K, V)>>
{
}

impl<K: Codec + Ord, V: Codec, A: Access> Collection<Map<K, V>, A> {
    /// Experiment-only untimed fixture selector.
    pub fn profile_leaf_shape(&self, key: &K) -> Result<(u64, u64, u64)> {
        self.scope
            .read(|r| self.scope.handle().profile_leaf_shape(r, key))
    }

    pub fn get(&self, key: &K) -> Result<Option<V>> {
        self.scope.read(|r| self.scope.handle().get(r, key))
    }
    pub fn get_key_value(&self, key: &K) -> Result<Option<(K, V)>> {
        self.scope
            .read(|r| self.scope.handle().get_key_value(r, key))
    }
    pub fn len(&self) -> Result<u64> {
        self.scope.read(|r| self.scope.handle().len(r))
    }
    pub fn is_empty(&self) -> Result<bool> {
        self.scope.read(|r| self.scope.handle().is_empty(r))
    }
    pub fn contains_key(&self, key: &K) -> Result<bool> {
        self.scope
            .read(|r| self.scope.handle().contains_key(r, key))
    }
    pub fn first(&self) -> Result<Option<(K, V)>> {
        self.scope.read(|r| self.scope.handle().first(r))
    }
    pub fn last(&self) -> Result<Option<(K, V)>> {
        self.scope.read(|r| self.scope.handle().last(r))
    }
    pub fn storage(&self) -> Result<cdk_rsx_store::Storage> {
        self.scope.read(|r| r.storage(self.scope.handle().id()))
    }
    /// Read at most `limit` entries in key order.
    pub fn read_page(
        &self,
        lower: Bound<&K>,
        upper: Bound<&K>,
        limit: usize,
    ) -> Result<Vec<(K, V)>> {
        self.scope
            .read(|r| self.scope.handle().range(r, lower, upper, limit))
    }
    /// Read keys only, without their payloads.
    pub fn read_keys(&self, lower: Bound<&K>, upper: Bound<&K>, limit: usize) -> Result<Vec<K>> {
        self.scope
            .read(|r| self.scope.handle().keys(r, lower, upper, limit))
    }
    pub fn read_page_rev(
        &self,
        lower: Bound<&K>,
        upper: Bound<&K>,
        limit: usize,
    ) -> Result<Vec<(K, V)>> {
        self.scope
            .read(|r| self.scope.handle().reverse_range(r, lower, upper, limit))
    }
    pub fn read_keys_rev(
        &self,
        lower: Bound<&K>,
        upper: Bound<&K>,
        limit: usize,
    ) -> Result<Vec<K>> {
        self.scope
            .read(|r| self.scope.handle().reverse_keys(r, lower, upper, limit))
    }
    pub fn iter(&self) -> Result<MapCursor<K, V, A>> {
        self.iter_from(Bound::Unbounded)
    }
    pub fn iter_from(&self, lower: Bound<&K>) -> Result<MapCursor<K, V, A>> {
        self.range(lower, Bound::Unbounded)
    }
    /// Seek once and stream bounded entries. The end key is copied through its
    /// codec at construction, so neither the iterator nor a Store borrow pins it.
    pub fn range(&self, lower: Bound<&K>, upper: Bound<&K>) -> Result<MapCursor<K, V, A>> {
        let end = owned_bound(upper)?;
        let cursor = self.scope.read(|r| self.scope.handle().cursor(r, lower))?;
        Ok(MapCursor {
            cursor,
            scope: self.scope,
            end,
            done: false,
        })
    }
    pub fn iter_rev(&self) -> Result<MapReverseCursor<K, V, A>> {
        self.iter_rev_from(Bound::Unbounded)
    }
    pub fn iter_rev_from(&self, upper: Bound<&K>) -> Result<MapReverseCursor<K, V, A>> {
        self.range_rev(Bound::Unbounded, upper)
    }
    pub fn range_rev(
        &self,
        lower: Bound<&K>,
        upper: Bound<&K>,
    ) -> Result<MapReverseCursor<K, V, A>> {
        let end = owned_bound(lower)?;
        let cursor = self
            .scope
            .read(|r| self.scope.handle().reverse_cursor(r, upper))?;
        Ok(MapCursor {
            cursor,
            scope: self.scope,
            end,
            done: false,
        })
    }
    pub fn keys(&self) -> Result<MapKeys<K, V, A>> {
        Ok(self.iter()?.keys())
    }
    pub fn keys_range(&self, lower: Bound<&K>, upper: Bound<&K>) -> Result<MapKeys<K, V, A>> {
        Ok(self.range(lower, upper)?.keys())
    }
    pub fn keys_rev(&self) -> Result<MapReverseKeys<K, V, A>> {
        Ok(self.iter_rev()?.keys())
    }
    pub fn keys_range_rev(
        &self,
        lower: Bound<&K>,
        upper: Bound<&K>,
    ) -> Result<MapReverseKeys<K, V, A>> {
        Ok(self.range_rev(lower, upper)?.keys())
    }
    pub fn values(&self) -> Result<MapValues<K, V, A>> {
        Ok(self.iter()?.values())
    }
    /// Short-circuit at the first match. The callback runs without a Store borrow.
    pub fn find(
        &self,
        mut predicate: impl FnMut(&K, &V) -> Result<bool>,
    ) -> Result<Option<(K, V)>> {
        for item in self.iter()? {
            let (key, value) = item?;
            if predicate(&key, &value)? {
                return Ok(Some((key, value)));
            }
        }
        Ok(None)
    }
    pub fn any(&self, predicate: impl FnMut(&K, &V) -> Result<bool>) -> Result<bool> {
        Ok(self.find(predicate)?.is_some())
    }
    pub fn all(&self, mut predicate: impl FnMut(&K, &V) -> Result<bool>) -> Result<bool> {
        Ok(self
            .find(|key, value| Ok(!predicate(key, value)?))?
            .is_none())
    }
    pub fn for_each(&self, mut visit: impl FnMut(K, V) -> Result<()>) -> Result<()> {
        self.iter()?.try_for_each(|item| {
            let (key, value) = item?;
            visit(key, value)
        })
    }
    pub fn fold<T>(&self, initial: T, mut fold: impl FnMut(T, K, V) -> Result<T>) -> Result<T> {
        self.iter()?.try_fold(initial, |acc, item| {
            let (key, value) = item?;
            fold(acc, key, value)
        })
    }
}

impl<K: Codec + Ord, V: Codec, A: MutAccess> Collection<Map<K, V>, A> {
    pub fn put(&self, key: K, value: V) -> Result<()> {
        self.scope.write(|w| self.scope.handle().put(w, key, value))
    }
    /// Upsert and report whether this inserted a new key.
    pub fn insert(&self, key: K, value: V) -> Result<bool> {
        self.scope
            .write(|w| self.scope.handle().insert(w, key, value))
    }
    pub fn swap(&self, key: K, value: V) -> Result<Option<V>> {
        self.scope
            .write(|w| self.scope.handle().swap(w, key, value))
    }
    pub fn replace(&self, key: K, value: V) -> Result<Option<V>> {
        self.scope
            .write(|w| self.scope.handle().replace(w, key, value))
    }
    /// Edit only an existing value. The callback is pure: it holds the scoped
    /// writer and must not call bound services. A rejected edit writes nothing.
    pub fn edit<T>(&self, key: &K, edit: impl FnOnce(&mut V) -> Result<T>) -> Result<Option<T>> {
        self.scope.write(|w| self.scope.handle().edit(w, key, edit))
    }
    /// Compute a replacement from the old value or absence. Like `edit`, the
    /// callback must not reenter a bound service. Reports whether the key is new.
    pub fn upsert(&self, key: K, edit: impl FnOnce(Option<V>) -> Result<V>) -> Result<bool> {
        self.scope
            .write(|w| self.scope.handle().upsert(w, key, edit))
    }
    pub fn take(&self, key: &K) -> Result<Option<V>> {
        self.scope.write(|w| self.scope.handle().take(w, key))
    }
    pub fn take_entry(&self, key: &K) -> Result<Option<(K, V)>> {
        self.scope.write(|w| self.scope.handle().take_entry(w, key))
    }
    pub fn remove(&self, key: &K) -> Result<bool> {
        self.scope.write(|w| self.scope.handle().remove(w, key))
    }
    pub fn pop_first(&self) -> Result<Option<(K, V)>> {
        self.scope.write(|w| self.scope.handle().pop_first(w))
    }
    pub fn pop_last(&self) -> Result<Option<(K, V)>> {
        self.scope.write(|w| self.scope.handle().pop_last(w))
    }
    /// Input iteration runs outside the writer borrow, so adapters may use other
    /// scoped collections. Mutating this map invalidates any live iterator of it.
    pub fn extend(&self, entries: impl IntoIterator<Item = (K, V)>) -> Result<u64> {
        let mut inserted = 0;
        for (key, value) in entries {
            inserted += u64::from(self.insert(key, value)?);
        }
        Ok(inserted)
    }
    /// Extend from a fallible stream, advancing it outside the writer borrow.
    /// An input error traps the execution, including earlier writes; validate
    /// ordinary business rejections before starting persistent mutation.
    pub fn try_extend(&self, entries: impl IntoIterator<Item = Result<(K, V)>>) -> Result<u64> {
        let mut inserted = 0;
        for entry in entries {
            let (key, value) = match entry {
                Ok(entry) => entry,
                Err(error) => self
                    .scope
                    .write(|w| cdk_rsx_store::StoreWrite::abort(w, error))?,
            };
            inserted += u64::from(self.insert(key, value)?);
        }
        Ok(inserted)
    }
    /// Copy at most `limit` source entries into an already attached target.
    /// Resume with `Bound::Excluded(progress.last_key.as_ref().unwrap())` when
    /// `has_more` is true. Source and target must have distinct identities.
    pub fn copy_into(
        &self,
        target: &Self,
        lower: Bound<&K>,
        limit: usize,
    ) -> Result<crate::map::BulkProgress<K>> {
        self.scope.write(|w| {
            self.scope
                .handle()
                .copy_into(w, *target.scope.handle(), lower, limit)
        })
    }
    /// Bounded transformation into an attached target. The callback holds the
    /// writer and must not call bound services. Source and target must differ.
    pub fn filter_map_into<W: Codec>(
        &self,
        target: &Collection<Map<K, W>, A>,
        lower: Bound<&K>,
        limit: usize,
        transform: impl FnMut(K, V) -> Result<Option<(K, W)>>,
    ) -> Result<crate::map::BulkProgress<K>> {
        self.scope.write(|w| {
            self.scope
                .handle()
                .filter_map_into(w, *target.scope.handle(), lower, limit, transform)
        })
    }
    /// Remove at most `limit` entries. Call again to finish a large map.
    pub fn clear(&self, limit: usize) -> Result<usize> {
        self.scope.write(|w| self.scope.handle().clear(w, limit))
    }
    /// Inspect at most `limit` entries, returning a continuation. The predicate
    /// holds the writer and must not call another bound service.
    pub fn retain(
        &self,
        lower: Bound<&K>,
        limit: usize,
        keep: impl FnMut(&K, &V) -> Result<bool>,
    ) -> Result<crate::map::RetainProgress<K>> {
        self.scope
            .write(|w| self.scope.handle().retain(w, lower, limit, keep))
    }
    /// Build an independent tree in its source placement, traversing the entire
    /// source synchronously. Payload handles are shared. Attach the returned
    /// handle to persistent memory before this write scope ends.
    pub fn copied(&self) -> Result<Map<K, V>> {
        self.scope.write(|w| {
            let placement = w.storage(self.scope.handle().id())?;
            cdk_rsx_store::storage::with_storage(w, placement, |w| self.scope.handle().copied(w))
        })
    }
    /// Traverse the entire source and build a new tree in its source placement
    /// synchronously. The callback must not reenter bound
    /// services. Attach the returned handle before the write scope ends.
    pub fn filter_map<W: Codec>(
        &self,
        transform: impl FnMut(K, V) -> Result<Option<(K, W)>>,
    ) -> Result<Map<K, W>> {
        self.scope.write(|w| {
            let placement = w.storage(self.scope.handle().id())?;
            cdk_rsx_store::storage::with_storage(w, placement, |w| {
                self.scope.handle().filter_map(w, transform)
            })
        })
    }
}
