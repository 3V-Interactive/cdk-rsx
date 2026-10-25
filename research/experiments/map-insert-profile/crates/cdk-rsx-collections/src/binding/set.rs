use super::*;
use std::ops::Bound;

impl<K: Codec + Ord, A: Access> Collection<Set<K>, A> {
    fn map_view(&self) -> MapView<K, (), A> {
        self.scope.bind(Map::from_id(self.scope.handle().id()))
    }
    pub fn len(&self) -> Result<u64> {
        self.scope.read(|r| self.scope.handle().len(r))
    }
    pub fn is_empty(&self) -> Result<bool> {
        self.scope.read(|r| self.scope.handle().is_empty(r))
    }
    pub fn contains(&self, key: &K) -> Result<bool> {
        self.scope.read(|r| self.scope.handle().contains(r, key))
    }
    /// Return the stored key, including any fields ignored by its ordering.
    pub fn get(&self, key: &K) -> Result<Option<K>> {
        self.scope.read(|r| self.scope.handle().get(r, key))
    }
    pub fn first(&self) -> Result<Option<K>> {
        self.scope.read(|r| self.scope.handle().first(r))
    }
    pub fn last(&self) -> Result<Option<K>> {
        self.scope.read(|r| self.scope.handle().last(r))
    }
    pub fn read_page(&self, lower: Bound<&K>, upper: Bound<&K>, limit: usize) -> Result<Vec<K>> {
        self.scope
            .read(|r| self.scope.handle().range(r, lower, upper, limit))
    }
    pub fn read_page_rev(
        &self,
        lower: Bound<&K>,
        upper: Bound<&K>,
        limit: usize,
    ) -> Result<Vec<K>> {
        self.scope
            .read(|r| self.scope.handle().reverse_range(r, lower, upper, limit))
    }
    pub fn iter(&self) -> Result<MapKeys<K, (), A>> {
        self.map_view().keys()
    }
    pub fn iter_from(&self, lower: Bound<&K>) -> Result<MapKeys<K, (), A>> {
        self.range(lower, Bound::Unbounded)
    }
    pub fn range(&self, lower: Bound<&K>, upper: Bound<&K>) -> Result<MapKeys<K, (), A>> {
        self.map_view().keys_range(lower, upper)
    }
    pub fn iter_rev(&self) -> Result<MapReverseKeys<K, (), A>> {
        self.map_view().keys_rev()
    }
    pub fn iter_rev_from(&self, upper: Bound<&K>) -> Result<MapReverseKeys<K, (), A>> {
        self.range_rev(Bound::Unbounded, upper)
    }
    pub fn range_rev(
        &self,
        lower: Bound<&K>,
        upper: Bound<&K>,
    ) -> Result<MapReverseKeys<K, (), A>> {
        self.map_view().keys_range_rev(lower, upper)
    }
    /// The callback runs after each short Store borrow has ended.
    pub fn find(&self, mut predicate: impl FnMut(&K) -> Result<bool>) -> Result<Option<K>> {
        for item in self.iter()? {
            let key = item?;
            if predicate(&key)? {
                return Ok(Some(key));
            }
        }
        Ok(None)
    }
    pub fn any(&self, predicate: impl FnMut(&K) -> Result<bool>) -> Result<bool> {
        Ok(self.find(predicate)?.is_some())
    }
    pub fn all(&self, mut predicate: impl FnMut(&K) -> Result<bool>) -> Result<bool> {
        Ok(self.find(|key| Ok(!predicate(key)?))?.is_none())
    }
    pub fn for_each(&self, mut visit: impl FnMut(K) -> Result<()>) -> Result<()> {
        self.iter()?.try_for_each(|item| visit(item?))
    }
    pub fn fold<T>(&self, initial: T, mut fold: impl FnMut(T, K) -> Result<T>) -> Result<T> {
        self.iter()?.try_fold(initial, |acc, item| fold(acc, item?))
    }
}
impl<K: Codec + Ord, A: MutAccess> Collection<Set<K>, A> {
    pub fn insert(&self, key: K) -> Result<bool> {
        self.scope.write(|w| self.scope.handle().insert(w, key))
    }
    pub fn remove(&self, key: &K) -> Result<bool> {
        self.scope.write(|w| self.scope.handle().remove(w, key))
    }
    pub fn take(&self, key: &K) -> Result<Option<K>> {
        self.scope.write(|w| self.scope.handle().take(w, key))
    }
    pub fn pop_first(&self) -> Result<Option<K>> {
        self.scope.write(|w| self.scope.handle().pop_first(w))
    }
    pub fn pop_last(&self) -> Result<Option<K>> {
        self.scope.write(|w| self.scope.handle().pop_last(w))
    }
    /// Advances the input outside the writer borrow.
    pub fn extend(&self, keys: impl IntoIterator<Item = K>) -> Result<u64> {
        let mut inserted = 0;
        for key in keys {
            inserted += u64::from(self.insert(key)?);
        }
        Ok(inserted)
    }
    /// Extend from a fallible stream. The input runs outside the writer borrow;
    /// an input error traps the execution so prior writes cannot be kept alone.
    pub fn try_extend(&self, keys: impl IntoIterator<Item = Result<K>>) -> Result<u64> {
        let mut inserted = 0;
        for key in keys {
            let key = match key {
                Ok(key) => key,
                Err(error) => self
                    .scope
                    .write(|w| cdk_rsx_store::StoreWrite::abort(w, error))?,
            };
            inserted += u64::from(self.insert(key)?);
        }
        Ok(inserted)
    }
    /// Copy one bounded source page into a distinct, already attached target.
    /// Resume with the returned last key; this preserves the target's placement.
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
    pub fn intersection_into(
        &self,
        other: &Self,
        target: &Self,
        lower: Bound<&K>,
        limit: usize,
    ) -> Result<crate::map::BulkProgress<K>> {
        self.scope.write(|w| {
            self.scope.handle().intersection_into(
                w,
                other.scope.handle(),
                *target.scope.handle(),
                lower,
                limit,
            )
        })
    }
    pub fn difference_into(
        &self,
        other: &Self,
        target: &Self,
        lower: Bound<&K>,
        limit: usize,
    ) -> Result<crate::map::BulkProgress<K>> {
        self.scope.write(|w| {
            self.scope.handle().difference_into(
                w,
                other.scope.handle(),
                *target.scope.handle(),
                lower,
                limit,
            )
        })
    }
    pub fn clear(&self, limit: usize) -> Result<usize> {
        self.scope.write(|w| self.scope.handle().clear(w, limit))
    }
    /// The predicate holds the writer and must not reenter a bound service.
    pub fn retain(
        &self,
        lower: Bound<&K>,
        limit: usize,
        keep: impl FnMut(&K) -> Result<bool>,
    ) -> Result<crate::map::RetainProgress<K>> {
        self.scope
            .write(|w| self.scope.handle().retain(w, lower, limit, keep))
    }
    /// Builders traverse sources synchronously and return a fresh handle in this
    /// set's placement. Attach it before this scope ends.
    pub fn copied(&self) -> Result<Set<K>> {
        self.scope.write(|w| {
            let placement = w.storage(self.scope.handle().id())?;
            cdk_rsx_store::storage::with_storage(w, placement, |w| self.scope.handle().copied(w))
        })
    }
    pub fn union(&self, other: &Self) -> Result<Set<K>> {
        self.scope.write(|w| {
            let placement = w.storage(self.scope.handle().id())?;
            cdk_rsx_store::storage::with_storage(w, placement, |w| {
                self.scope.handle().union(w, other.scope.handle())
            })
        })
    }
    pub fn intersection(&self, other: &Self) -> Result<Set<K>> {
        self.scope.write(|w| {
            let placement = w.storage(self.scope.handle().id())?;
            cdk_rsx_store::storage::with_storage(w, placement, |w| {
                self.scope.handle().intersection(w, other.scope.handle())
            })
        })
    }
    pub fn difference(&self, other: &Self) -> Result<Set<K>> {
        self.scope.write(|w| {
            let placement = w.storage(self.scope.handle().id())?;
            cdk_rsx_store::storage::with_storage(w, placement, |w| {
                self.scope.handle().difference(w, other.scope.handle())
            })
        })
    }
}
