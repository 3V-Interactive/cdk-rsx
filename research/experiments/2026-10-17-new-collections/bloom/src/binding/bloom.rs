use super::*;
use crate::bloom::{BloomFilter, BloomInfo};
use crate::hashing::StableHash;

impl<K: StableHash, A: Access> Collection<BloomFilter<K>, A> {
    /// False means definitely absent; true is only a possible membership.
    pub fn contains(&self, key: &K) -> Result<bool> {
        self.scope
            .read(|read| self.scope.handle().contains(read, key))
    }
    pub fn is_empty(&self) -> Result<bool> {
        self.scope.read(|read| self.scope.handle().is_empty(read))
    }
    pub fn capacity(&self) -> Result<u64> {
        self.scope.read(|read| self.scope.handle().capacity(read))
    }
    pub fn info(&self) -> Result<BloomInfo> {
        self.scope.read(|read| self.scope.handle().info(read))
    }
}
impl<K: StableHash, A: MutAccess> Collection<BloomFilter<K>, A> {
    /// Whether any bit changed, not whether the key was new.
    pub fn insert(&self, key: &K) -> Result<bool> {
        self.scope
            .write(|write| self.scope.handle().insert(write, key))
    }
    /// Input iteration happens outside Store borrows, allowing other services.
    pub fn extend(&self, keys: impl IntoIterator<Item = K>) -> Result<u64> {
        let mut changed = 0;
        for key in keys {
            changed += u64::from(self.insert(&key)?);
        }
        Ok(changed)
    }
    /// Constant-work logical reset; allocated pages remain for reuse.
    pub fn clear(&self) -> Result<()> {
        self.scope.write(|write| self.scope.handle().clear(write))
    }
}
