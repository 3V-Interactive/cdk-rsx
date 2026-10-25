use super::*;
use crate::hash_map::HashMap;
use crate::hashing::StableHash;

/// An unordered, fallible stream of owned entries. Each step releases its Store
/// borrow; mutation of this map invalidates the cursor. An error or exhaustion
/// permanently ends the stream. Use Rust's `take` adapter to limit traversal.
pub struct HashMapCursor<K, V, A: Access> {
    cursor: crate::hash_map::HashMapCursor<K, V>,
    scope: CollectionAccess<HashMap<K, V>, A>,
    done: bool,
}

/// An unordered key stream that does not request value bytes.
pub struct HashMapKeys<K, V, A: Access> {
    cursor: HashMapCursor<K, V, A>,
}

/// An unordered stream of owned values.
pub struct HashMapValues<K, V, A: Access> {
    cursor: HashMapCursor<K, V, A>,
}

impl<K: StableHash + Eq, V: Codec, A: Access> HashMapCursor<K, V, A> {
    pub fn try_next(&mut self) -> Result<Option<(K, V)>> {
        if self.done {
            return Ok(None);
        }
        let result = self.scope.read(|read| self.cursor.next(read));
        if !matches!(&result, Ok(Some(_))) {
            self.done = true;
        }
        result
    }

    pub fn try_next_key(&mut self) -> Result<Option<K>> {
        if self.done {
            return Ok(None);
        }
        let result = self.scope.read(|read| self.cursor.next_key(read));
        if !matches!(&result, Ok(Some(_))) {
            self.done = true;
        }
        result
    }

    pub fn keys(self) -> HashMapKeys<K, V, A> {
        HashMapKeys { cursor: self }
    }

    pub fn values(self) -> HashMapValues<K, V, A> {
        HashMapValues { cursor: self }
    }
}

impl<K: StableHash + Eq, V: Codec, A: Access> Iterator for HashMapCursor<K, V, A> {
    type Item = Result<(K, V)>;
    fn next(&mut self) -> Option<Self::Item> {
        self.try_next().transpose()
    }
}
impl<K: StableHash + Eq, V: Codec, A: Access> FusedIterator for HashMapCursor<K, V, A> {}

impl<K: StableHash + Eq, V: Codec, A: Access> HashMapKeys<K, V, A> {
    pub fn try_next(&mut self) -> Result<Option<K>> {
        self.cursor.try_next_key()
    }
}
impl<K: StableHash + Eq, V: Codec, A: Access> Iterator for HashMapKeys<K, V, A> {
    type Item = Result<K>;
    fn next(&mut self) -> Option<Self::Item> {
        self.try_next().transpose()
    }
}
impl<K: StableHash + Eq, V: Codec, A: Access> FusedIterator for HashMapKeys<K, V, A> {}

impl<K: StableHash + Eq, V: Codec, A: Access> HashMapValues<K, V, A> {
    pub fn try_next(&mut self) -> Result<Option<V>> {
        self.cursor
            .try_next()
            .map(|entry| entry.map(|(_, value)| value))
    }
}
impl<K: StableHash + Eq, V: Codec, A: Access> Iterator for HashMapValues<K, V, A> {
    type Item = Result<V>;
    fn next(&mut self) -> Option<Self::Item> {
        self.try_next().transpose()
    }
}
impl<K: StableHash + Eq, V: Codec, A: Access> FusedIterator for HashMapValues<K, V, A> {}

impl<K: StableHash + Eq, V: Codec, A: Access> Collection<HashMap<K, V>, A> {
    pub fn get(&self, key: &K) -> Result<Option<V>> {
        self.scope.read(|read| self.scope.handle().get(read, key))
    }

    pub fn get_key_value(&self, key: &K) -> Result<Option<(K, V)>> {
        self.scope
            .read(|read| self.scope.handle().get_key_value(read, key))
    }

    pub fn contains_key(&self, key: &K) -> Result<bool> {
        self.scope
            .read(|read| self.scope.handle().contains_key(read, key))
    }

    pub fn len(&self) -> Result<u64> {
        self.scope.read(|read| self.scope.handle().len(read))
    }

    /// Saved growth estimate; zero selects ordinary single-slab allocation.
    pub fn expected_len(&self) -> Result<u64> {
        self.scope
            .read(|read| self.scope.handle().expected_len(read))
    }

    pub fn is_empty(&self) -> Result<bool> {
        self.scope.read(|read| self.scope.handle().is_empty(read))
    }

    pub fn storage(&self) -> Result<cdk_rsx_store::Storage> {
        self.scope
            .read(|read| read.storage(self.scope.handle().id()))
    }

    /// Iteration order is unspecified. The cursor belongs to this execution
    /// scope and cannot be kept across calls or an await.
    pub fn iter(&self) -> Result<HashMapCursor<K, V, A>> {
        let cursor = self.scope.read(|read| self.scope.handle().cursor(read))?;
        Ok(HashMapCursor {
            cursor,
            scope: self.scope,
            done: false,
        })
    }

    pub fn keys(&self) -> Result<HashMapKeys<K, V, A>> {
        Ok(self.iter()?.keys())
    }

    pub fn values(&self) -> Result<HashMapValues<K, V, A>> {
        Ok(self.iter()?.values())
    }

    /// Stop at the first match in unspecified order. The callback runs after
    /// releasing the Store borrow and may call other scoped services.
    pub fn find(
        &self,
        mut predicate: impl FnMut(&K, &V) -> Result<bool>,
    ) -> Result<Option<(K, V)>> {
        for entry in self.iter()? {
            let (key, value) = entry?;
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
        self.iter()?.try_for_each(|entry| {
            let (key, value) = entry?;
            visit(key, value)
        })
    }

    pub fn fold<T>(&self, initial: T, mut fold: impl FnMut(T, K, V) -> Result<T>) -> Result<T> {
        self.iter()?.try_fold(initial, |acc, entry| {
            let (key, value) = entry?;
            fold(acc, key, value)
        })
    }
}

impl<K: StableHash + Eq, V: Codec, A: MutAccess> Collection<HashMap<K, V>, A> {
    /// Change future allocation policy without moving or reserving entries.
    /// A changed estimate makes existing cursors stale.
    pub fn set_expected_len(&self, expected_len: u64) -> Result<()> {
        self.scope
            .write(|write| self.scope.handle().set_expected_len(write, expected_len))
    }

    pub fn put(&self, key: K, value: V) -> Result<()> {
        self.scope
            .write(|write| self.scope.handle().put(write, key, value))
    }

    /// Upsert and report whether this inserted a new key.
    pub fn insert(&self, key: K, value: V) -> Result<bool> {
        self.scope
            .write(|write| self.scope.handle().insert(write, key, value))
    }

    /// Upsert and return the previous value when present.
    pub fn swap(&self, key: K, value: V) -> Result<Option<V>> {
        self.scope
            .write(|write| self.scope.handle().swap(write, key, value))
    }

    /// Replace only an existing entry and return its previous value.
    pub fn replace(&self, key: K, value: V) -> Result<Option<V>> {
        self.scope
            .write(|write| self.scope.handle().replace(write, key, value))
    }

    /// Edit an existing value. The callback holds the writer and must not call
    /// bound services; use a read followed by `put` for service composition.
    pub fn edit<T>(&self, key: &K, edit: impl FnOnce(&mut V) -> Result<T>) -> Result<Option<T>> {
        self.scope
            .write(|write| self.scope.handle().edit(write, key, edit))
    }

    /// Compute a replacement from the previous value or absence. The callback
    /// holds the writer and must not reenter a bound service. Reports insertion.
    pub fn upsert(&self, key: K, edit: impl FnOnce(Option<V>) -> Result<V>) -> Result<bool> {
        self.scope
            .write(|write| self.scope.handle().upsert(write, key, edit))
    }

    pub fn take(&self, key: &K) -> Result<Option<V>> {
        self.scope
            .write(|write| self.scope.handle().take(write, key))
    }

    pub fn remove(&self, key: &K) -> Result<bool> {
        self.scope
            .write(|write| self.scope.handle().remove(write, key))
    }

    /// Insert a stream, counting newly added keys. Advance the input outside
    /// the writer borrow so adapters may use other scoped collections.
    pub fn extend(&self, entries: impl IntoIterator<Item = (K, V)>) -> Result<u64> {
        let mut inserted = 0;
        for (key, value) in entries {
            inserted += u64::from(self.insert(key, value)?);
        }
        Ok(inserted)
    }

    /// An input error traps the execution, including earlier writes. Validate
    /// ordinary business rejections before starting persistent mutation.
    pub fn try_extend(&self, entries: impl IntoIterator<Item = Result<(K, V)>>) -> Result<u64> {
        let mut inserted = 0;
        for entry in entries {
            let (key, value) = match entry {
                Ok(entry) => entry,
                Err(error) => self
                    .scope
                    .write(|write| cdk_rsx_store::StoreWrite::abort(write, error))?,
            };
            inserted += u64::from(self.insert(key, value)?);
        }
        Ok(inserted)
    }

    /// Remove at most `limit` entries and return how many were removed.
    /// Repeat until the map is empty; this does not dispose of its attachment.
    pub fn clear(&self, limit: usize) -> Result<usize> {
        self.scope.write(|write| {
            self.scope
                .handle()
                .clear_step(write, limit)
                .map(|removed| removed as usize)
        })
    }
}
