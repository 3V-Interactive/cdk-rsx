use super::*;
use crate::radix::{RadixCursor, RadixMap};
use core::ops::Bound;

/// An execution-scoped, fallible byte-ordered stream. Each step releases its
/// Store borrow. Updating the map invalidates an update-scope stream.
pub struct RadixIter<V: Codec, A: Access, const N: usize = 1024> {
    cursor: RadixCursor<V, N>,
    scope: CollectionAccess<RadixMap<V, N>, A>,
    done: bool,
}
pub struct RadixKeys<V: Codec, A: Access, const N: usize = 1024> {
    iter: RadixIter<V, A, N>,
}
pub struct RadixValues<V: Codec, A: Access, const N: usize = 1024> {
    iter: RadixIter<V, A, N>,
}
impl<V: Codec, A: Access, const N: usize> RadixIter<V, A, N> {
    pub fn try_next(&mut self) -> Result<Option<(Vec<u8>, V)>> {
        if self.done {
            return Ok(None);
        }
        let next = if let Some(scope) = self.scope.immutable_scope() {
            scope.read(|r| self.cursor.next_admitted(r))
        } else {
            self.scope.read(|r| self.cursor.next(r))
        };
        if !matches!(&next, Ok(Some(_))) {
            self.done = true;
        }
        next
    }
    pub fn try_next_key(&mut self) -> Result<Option<Vec<u8>>> {
        if self.done {
            return Ok(None);
        }
        let next = if let Some(scope) = self.scope.immutable_scope() {
            scope.read(|r| self.cursor.next_key_admitted(r))
        } else {
            self.scope.read(|r| self.cursor.next_key(r))
        };
        if !matches!(&next, Ok(Some(_))) {
            self.done = true;
        }
        next
    }
    fn try_next_value(&mut self) -> Result<Option<V>> {
        if self.done {
            return Ok(None);
        }
        let next = if let Some(scope) = self.scope.immutable_scope() {
            scope.read(|r| self.cursor.next_value_admitted(r))
        } else {
            self.scope.read(|r| self.cursor.next_value(r))
        };
        if !matches!(&next, Ok(Some(_))) {
            self.done = true;
        }
        next
    }
    pub fn keys(self) -> RadixKeys<V, A, N> {
        RadixKeys { iter: self }
    }
    pub fn values(self) -> RadixValues<V, A, N> {
        RadixValues { iter: self }
    }
}
impl<V: Codec, A: Access, const N: usize> Iterator for RadixIter<V, A, N> {
    type Item = Result<(Vec<u8>, V)>;
    fn next(&mut self) -> Option<Self::Item> {
        self.try_next().transpose()
    }
}
impl<V: Codec, A: Access, const N: usize> FusedIterator for RadixIter<V, A, N> {}
impl<V: Codec, A: Access, const N: usize> RadixKeys<V, A, N> {
    pub fn try_next(&mut self) -> Result<Option<Vec<u8>>> {
        self.iter.try_next_key()
    }
}
impl<V: Codec, A: Access, const N: usize> Iterator for RadixKeys<V, A, N> {
    type Item = Result<Vec<u8>>;
    fn next(&mut self) -> Option<Self::Item> {
        self.try_next().transpose()
    }
}
impl<V: Codec, A: Access, const N: usize> FusedIterator for RadixKeys<V, A, N> {}
impl<V: Codec, A: Access, const N: usize> RadixValues<V, A, N> {
    pub fn try_next(&mut self) -> Result<Option<V>> {
        self.iter.try_next_value()
    }
}
impl<V: Codec, A: Access, const N: usize> Iterator for RadixValues<V, A, N> {
    type Item = Result<V>;
    fn next(&mut self) -> Option<Self::Item> {
        self.try_next().transpose()
    }
}
impl<V: Codec, A: Access, const N: usize> FusedIterator for RadixValues<V, A, N> {}

impl<V: Codec, A: Access, const N: usize> Collection<RadixMap<V, N>, A> {
    pub fn len(&self) -> Result<u64> {
        self.scope.read(|r| self.scope.handle().len(r))
    }
    pub fn is_empty(&self) -> Result<bool> {
        self.scope.read(|r| self.scope.handle().is_empty(r))
    }
    pub fn get(&self, key: &[u8]) -> Result<Option<V>> {
        self.scope.read(|r| self.scope.handle().get(r, key))
    }
    pub fn contains_key(&self, key: &[u8]) -> Result<bool> {
        self.scope
            .read(|r| self.scope.handle().contains_key(r, key))
    }
    pub fn first(&self) -> Result<Option<(Vec<u8>, V)>> {
        self.scope.read(|r| self.scope.handle().first(r))
    }
    pub fn last(&self) -> Result<Option<(Vec<u8>, V)>> {
        self.scope.read(|r| self.scope.handle().last(r))
    }
    pub fn longest_prefix(&self, key: &[u8]) -> Result<Option<(Vec<u8>, V)>> {
        self.scope
            .read(|r| self.scope.handle().longest_prefix(r, key))
    }
    pub fn storage(&self) -> Result<cdk_rsx_store::Storage> {
        self.scope.read(|r| r.storage(self.scope.handle().id()))
    }
    pub fn page(&self, after: Option<&[u8]>, limit: usize) -> Result<Vec<(Vec<u8>, V)>> {
        self.scope
            .read(|r| self.scope.handle().page(r, after, limit))
    }
    pub fn prefix(
        &self,
        prefix: &[u8],
        after: Option<&[u8]>,
        limit: usize,
    ) -> Result<Vec<(Vec<u8>, V)>> {
        self.scope
            .read(|r| self.scope.handle().prefix(r, prefix, after, limit))
    }
    pub fn range(
        &self,
        lower: Bound<&[u8]>,
        upper: Bound<&[u8]>,
        limit: usize,
    ) -> Result<Vec<(Vec<u8>, V)>> {
        self.scope
            .read(|r| self.scope.handle().range(r, lower, upper, limit))
    }
    pub fn iter(&self) -> Result<RadixIter<V, A, N>> {
        self.range_iter(Bound::Unbounded, Bound::Unbounded)
    }
    pub fn range_iter(
        &self,
        lower: Bound<&[u8]>,
        upper: Bound<&[u8]>,
    ) -> Result<RadixIter<V, A, N>> {
        Ok(RadixIter {
            cursor: self
                .scope
                .read(|r| self.scope.handle().cursor(r, lower, upper))?,
            scope: self.scope,
            done: false,
        })
    }
    pub fn prefix_iter(&self, prefix: &[u8]) -> Result<RadixIter<V, A, N>> {
        Ok(RadixIter {
            cursor: self
                .scope
                .read(|r| self.scope.handle().prefix_cursor(r, prefix))?,
            scope: self.scope,
            done: false,
        })
    }
    pub fn keys(&self) -> Result<RadixKeys<V, A, N>> {
        Ok(self.iter()?.keys())
    }
    pub fn values(&self) -> Result<RadixValues<V, A, N>> {
        Ok(self.iter()?.values())
    }
}
impl<V: Codec, A: MutAccess, const N: usize> Collection<RadixMap<V, N>, A> {
    pub fn put(&self, key: &[u8], value: V) -> Result<()> {
        self.scope.write(|w| self.scope.handle().put(w, key, value))
    }
    pub fn insert(&self, key: &[u8], value: V) -> Result<bool> {
        self.scope
            .write(|w| self.scope.handle().insert(w, key, value))
    }
    pub fn swap(&self, key: &[u8], value: V) -> Result<Option<V>> {
        self.scope
            .write(|w| self.scope.handle().swap(w, key, value))
    }
    pub fn edit<T>(&self, key: &[u8], edit: impl FnOnce(&mut V) -> Result<T>) -> Result<T> {
        self.scope.write(|w| self.scope.handle().edit(w, key, edit))
    }
    pub fn take(&self, key: &[u8]) -> Result<Option<V>> {
        self.scope.write(|w| self.scope.handle().take(w, key))
    }
    pub fn remove(&self, key: &[u8]) -> Result<bool> {
        self.scope.write(|w| self.scope.handle().remove(w, key))
    }
    pub fn clear(&self, budget: usize) -> Result<usize> {
        self.scope.write(|w| self.scope.handle().clear(w, budget))
    }
}
