//! Probe data and assertions belong to the owning module.
use cdk_rsx_store::binding::{Access, Memory, MutAccess};
use cdk_rsx_store::{Bindings, Error, Result};
pub mod memory;
mod ordered;
use memory::current as Mem;

#[derive(Bindings)]
pub struct Catalog {
    memory: Memory<Mem::Memory>,
}

// Shared prefix compression is exercised, while the saved logical upgrade
// cursor still encodes the complete 4096-byte key (larger than the old limit).
fn long_key(suffix: u8) -> Vec<u8> {
    let mut key = vec![b'x'; 4096];
    key[4095] = suffix;
    key
}

fn check(value: &Mem::Value, expected: u64) -> Result<()> {
    let tag = if cfg!(feature = "revision-two") {
        expected + 1000
    } else {
        0
    };
    if value.value != expected || value.tag() != tag {
        return Err(Error::InvalidInput("conversion probe value mismatch"));
    }
    Ok(())
}

impl<A: Access> CatalogView<'_, A> {
    pub fn placement_is_stable(&self) -> Result<bool> {
        let hash = self.memory.hash()?.storage()?;
        let radix = self.memory.radix()?.storage()?;
        let ordered = self.memory.ordered()?.storage()?;
        if hash != radix || hash != ordered {
            return Err(Error::InvalidInput("conversion probe mixed placement"));
        }
        Ok(hash == cdk_rsx_store::Storage::Stable)
    }

    pub fn verify(&self) -> Result<Vec<u64>> {
        let hash = self.memory.hash()?;
        let radix = self.memory.radix()?;
        let mutated = hash.contains_key(&65)?;
        let hash_len = if mutated { 66 } else { 65 };
        let radix_len = if mutated { 6 } else { 5 };
        if hash.len()? != hash_len || radix.len()? != radix_len {
            return Err(Error::InvalidInput("conversion probe length mismatch"));
        }
        let (mut hash_sum, mut hash_tags) = (0, 0);
        for key in 0..hash_len {
            let value = hash.get(&key)?.ok_or(Error::NotFound)?;
            let expected = match (mutated, key) {
                (true, 64) => 999,
                (true, 65) => 1001,
                _ => key * 3 + 7,
            };
            check(&value, expected)?;
            hash_sum += value.value;
            hash_tags += value.tag();
        }
        let empty = radix.get(&[])?.ok_or(Error::NotFound)?;
        check(&empty, 500)?;
        let (mut radix_sum, mut radix_tags) = (empty.value, empty.tag());
        for suffix in 0..(radix_len - 1) as u8 {
            let value = radix.get(&long_key(suffix))?.ok_or(Error::NotFound)?;
            let expected = match (mutated, suffix) {
                (true, 3) => 777,
                (true, 4) => 888,
                _ => u64::from(suffix) + 100,
            };
            check(&value, expected)?;
            radix_sum += value.value;
            radix_tags += value.tag();
        }
        if hash.contains_key(&1000)? || radix.contains_key(&long_key(255))? {
            return Err(Error::InvalidInput("conversion probe unexpected key"));
        }
        Ok(vec![
            u64::from(crate::BUILD_REVISION),
            hash_len,
            radix_len,
            hash_sum,
            radix_sum,
            hash_tags,
            radix_tags,
        ])
    }
}

impl<A: MutAccess> CatalogView<'_, A> {
    pub fn populate(&self) -> Result<()> {
        let hash = self.memory.hash()?;
        let radix = self.memory.radix()?;
        if !hash.is_empty()? || !radix.is_empty()? {
            return Err(Error::AlreadyExists);
        }
        for key in 0..65 {
            hash.put(key, Mem::Value::new(key * 3 + 7))?;
        }
        radix.put(&[], Mem::Value::new(500))?;
        for suffix in 0..4 {
            radix.put(&long_key(suffix), Mem::Value::new(u64::from(suffix) + 100))?;
        }
        Ok(())
    }

    pub fn mutate(&self) -> Result<()> {
        self.verify()?;
        let hash = self.memory.hash()?;
        let radix = self.memory.radix()?;
        hash.put(64, Mem::Value::new(999))?;
        hash.put(65, Mem::Value::new(1001))?;
        radix.put(&long_key(3), Mem::Value::new(777))?;
        radix.put(&long_key(4), Mem::Value::new(888))?;
        Ok(())
    }
}
