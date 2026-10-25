use super::*;
use crate::hash_map::HashSet;
use crate::hashing::StableHash;

/// An unordered, fallible stream of owned keys. Each step releases its Store
/// borrow. Set mutation invalidates it; errors and exhaustion permanently fuse
/// it. Use `take` to bound traversal within the current execution scope.
pub struct HashSetIter<K, A: Access> {
    cursor: crate::hash_map::HashSetCursor<K>,
    scope: CollectionAccess<HashSet<K>, A>,
    done: bool,
}

impl<K: StableHash + Eq, A: Access> HashSetIter<K, A> {
    pub fn try_next(&mut self) -> Result<Option<K>> {
        if self.done {
            return Ok(None);
        }
        let result = self.scope.read(|read| self.cursor.next(read));
        if !matches!(&result, Ok(Some(_))) {
            self.done = true;
        }
        result
    }
}
impl<K: StableHash + Eq, A: Access> Iterator for HashSetIter<K, A> {
    type Item = Result<K>;
    fn next(&mut self) -> Option<Self::Item> {
        self.try_next().transpose()
    }
}
impl<K: StableHash + Eq, A: Access> FusedIterator for HashSetIter<K, A> {}

impl<K: StableHash + Eq, A: Access> Collection<HashSet<K>, A> {
    pub fn len(&self) -> Result<u64> {
        self.scope.read(|read| self.scope.handle().len(read))
    }

    pub fn is_empty(&self) -> Result<bool> {
        self.scope.read(|read| self.scope.handle().is_empty(read))
    }

    pub fn contains(&self, key: &K) -> Result<bool> {
        self.scope
            .read(|read| self.scope.handle().contains(read, key))
    }

    /// Return the stored representative of an equal key.
    pub fn get(&self, key: &K) -> Result<Option<K>> {
        self.scope.read(|read| self.scope.handle().get(read, key))
    }

    pub fn storage(&self) -> Result<cdk_rsx_store::Storage> {
        self.scope
            .read(|read| read.storage(self.scope.handle().id()))
    }

    /// Iteration order is unspecified. The cursor belongs to this execution
    /// scope and cannot be kept across calls or an await.
    pub fn iter(&self) -> Result<HashSetIter<K, A>> {
        let cursor = self.scope.read(|read| self.scope.handle().cursor(read))?;
        Ok(HashSetIter {
            cursor,
            scope: self.scope,
            done: false,
        })
    }

    /// The callback runs without a Store borrow and may call other services.
    pub fn find(&self, mut predicate: impl FnMut(&K) -> Result<bool>) -> Result<Option<K>> {
        for key in self.iter()? {
            let key = key?;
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
        self.iter()?.try_for_each(|key| visit(key?))
    }

    pub fn fold<T>(&self, initial: T, mut fold: impl FnMut(T, K) -> Result<T>) -> Result<T> {
        self.iter()?.try_fold(initial, |acc, key| fold(acc, key?))
    }
}

impl<K: StableHash + Eq, A: MutAccess> Collection<HashSet<K>, A> {
    pub fn insert(&self, key: K) -> Result<bool> {
        self.scope
            .write(|write| self.scope.handle().insert(write, key))
    }

    pub fn remove(&self, key: &K) -> Result<bool> {
        self.scope
            .write(|write| self.scope.handle().remove(write, key))
    }

    pub fn take(&self, key: &K) -> Result<Option<K>> {
        self.scope
            .write(|write| self.scope.handle().take(write, key))
    }

    /// Count newly inserted keys. Advance the input outside the writer borrow.
    pub fn extend(&self, keys: impl IntoIterator<Item = K>) -> Result<u64> {
        let mut inserted = 0;
        for key in keys {
            inserted += u64::from(self.insert(key)?);
        }
        Ok(inserted)
    }

    /// Advance a fallible input without holding a writer borrow. An input error
    /// traps the execution, including earlier writes.
    pub fn try_extend(&self, keys: impl IntoIterator<Item = Result<K>>) -> Result<u64> {
        let mut inserted = 0;
        for key in keys {
            let key = match key {
                Ok(key) => key,
                Err(error) => self
                    .scope
                    .write(|write| cdk_rsx_store::StoreWrite::abort(write, error))?,
            };
            inserted += u64::from(self.insert(key)?);
        }
        Ok(inserted)
    }

    /// Remove at most `limit` keys and return how many were removed. Repeat
    /// until empty; the set's persistent attachment remains in place.
    pub fn clear(&self, limit: usize) -> Result<usize> {
        self.scope.write(|write| {
            self.scope
                .handle()
                .clear_step(write, limit)
                .map(|removed| removed as usize)
        })
    }
}
