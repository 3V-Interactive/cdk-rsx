//! Committed fixed, reference-free leaf updates through ordinary scoped access.
use super::ProbeView;
use cdk_rsx_collections::Map;
use cdk_rsx_store::binding::{Access, MutAccess};
use cdk_rsx_store::{Error, Result};

impl<A: Access> ProbeView<'_, A> {
    pub fn packed_verify(&self) -> Result<Vec<u64>> {
        let map = self.memory.packed()?;
        let entries = map.iter()?.collect::<Result<Vec<_>>>()?;
        assert_eq!(map.len()?, entries.len() as u64);
        for key in 0..=61 {
            assert_eq!(
                map.get(&key)?,
                entries
                    .iter()
                    .find(|(saved, _)| *saved == key)
                    .map(|(_, value)| *value)
            );
        }
        let mut report = vec![entries.len() as u64];
        for (key, value) in entries {
            report.extend([key, value]);
        }
        Ok(report)
    }
}

impl<A: MutAccess> ProbeView<'_, A> {
    pub fn packed_prepare(&self) -> Result<()> {
        if !self.memory.packed()?.is_empty()? {
            return Err(Error::AlreadyExists);
        }
        let map = self
            .memory
            .create(|tx| Map::from_iter(tx, (0..31u64).map(|index| (index * 2, index * 6))))?;
        self.memory.set_packed(map)?;
        assert!(self.memory.packed()?.remove(&20)?);
        Ok(())
    }

    pub fn packed_mutate(&self) -> Result<()> {
        let map = self.memory.packed()?;
        // Reuse a payload hole whose position differs from the new key order,
        // then overwrite an existing fixed slot without growing or splitting.
        assert!(map.insert(1, 8888)?);
        assert_eq!(map.swap(22, 7777)?, Some(66));
        Ok(())
    }

    pub fn packed_clear(&self) -> Result<u64> {
        Ok(self.memory.packed()?.clear(usize::MAX)? as u64)
    }
}
