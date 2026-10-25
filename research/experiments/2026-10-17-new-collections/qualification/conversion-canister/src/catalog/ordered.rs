//! Derived values in a fitting leaf; encoding follows the selected Map profile.
use super::{CatalogView, Mem, check};
use cdk_rsx_store::binding::{Access, MutAccess};
use cdk_rsx_store::codec::to_bytes;
use cdk_rsx_store::{Codec, Error, Result, Storage};

impl<A: Access> CatalogView<'_, A> {
    pub fn ordered_values(&self) -> Result<Vec<(u64, u64, u64)>> {
        let map = self.memory.ordered()?;
        let mut values = Vec::new();
        // Probe every key in the prepared domain, including every absent odd key
        // and the removed even key. The host builds its expected rows separately.
        for key in 0..=60 {
            if let Some(value) = map.get(&key)? {
                check(&value, value.value)?;
                values.push((key, value.value, value.tag()));
            }
        }
        let scanned = map
            .iter()?
            .map(|entry| entry.map(|(key, value)| (key, value.value, value.tag())))
            .collect::<Result<Vec<_>>>()?;
        assert_eq!(values, scanned);
        assert_eq!(map.len()?, values.len() as u64);
        Ok(values)
    }

    pub fn ordered_profile(&self) -> Result<Vec<u64>> {
        let map = self.memory.ordered()?;
        Ok(vec![
            Mem::Value::OBJECT_SIZE.unwrap() as u64,
            to_bytes(&Mem::Value::new(0))?.len() as u64,
            map.len()?,
            u64::from(map.storage()? == Storage::Stable),
        ])
    }
}

impl<A: MutAccess> CatalogView<'_, A> {
    pub fn ordered_prepare(&self) -> Result<()> {
        let map = self.memory.ordered()?;
        if !map.is_empty()? {
            return Err(Error::AlreadyExists);
        }
        for key in (0..=60).step_by(2) {
            map.put(key, Mem::Value::new(key * 3 + 7))?;
        }
        assert!(map.remove(&20)?);
        Ok(())
    }

    pub fn ordered_mutate(&self, seed: u64) -> Result<()> {
        if seed > u64::MAX - 10000 {
            return Err(Error::InvalidInput("ordered seed overflow"));
        }
        let replacement = seed + 9000;
        let edited = seed + 7000;
        let inserted = seed + 8000;
        let map = self.memory.ordered()?;
        assert_eq!(
            map.edit(&22, |value| {
                *value = Mem::Value::new(edited);
                Ok(())
            })?,
            Some(())
        );
        let previous = map
            .replace(22, Mem::Value::new(replacement))?
            .ok_or(Error::NotFound)?;
        check(&previous, edited)?;
        // The first mutation inserts at sorted index 1; later mutations replace it.
        map.put(1, Mem::Value::new(inserted))
    }
}
