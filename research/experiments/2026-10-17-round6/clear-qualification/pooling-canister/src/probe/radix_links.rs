//! A changed child slot below a dense parent, followed by overflow-prefix collapse.
use super::ProbeView;
use cdk_rsx_collections::binding::RadixMapView;
use cdk_rsx_store::binding::{Access, MutAccess};
use cdk_rsx_store::{Error, Result};
use std::collections::BTreeSet;

fn initial_keys() -> BTreeSet<Vec<u8>> {
    core::iter::once(vec![0x10])
        .chain((0..64u8).map(|index| vec![0x80, index * 2]))
        .chain(core::iter::once(vec![0x80, 254]))
        .collect()
}

fn descendant(edge: u8) -> Vec<u8> {
    let mut key = vec![0x80, 254, edge];
    key.extend_from_slice(&[0xaa; 40]);
    key
}

fn keys<A: Access>(map: &RadixMapView<(), A>) -> Result<Vec<Vec<u8>>> {
    let mut keys = Vec::new();
    for item in map.iter()? {
        let (key, ()) = item?;
        assert_eq!(map.get(&key)?, Some(()));
        keys.push(key);
    }
    assert_eq!(map.len()?, keys.len() as u64);
    Ok(keys)
}

fn check<A: Access>(map: &RadixMapView<(), A>, expected: &BTreeSet<Vec<u8>>) -> Result<()> {
    assert_eq!(keys(map)?, expected.iter().cloned().collect::<Vec<_>>());
    Ok(())
}

impl<A: Access> ProbeView<'_, A> {
    pub fn radix_links_verify(&self) -> Result<Vec<Vec<u8>>> {
        keys(&self.memory.inline_unit()?)
    }
}

impl<A: MutAccess> ProbeView<'_, A> {
    pub fn radix_links_prepare(&self) -> Result<u64> {
        let data = self.memory.inline_unit()?;
        if !data.is_empty()? {
            return Err(Error::AlreadyExists);
        }
        let expected = initial_keys();
        for key in &expected {
            data.put(key, ())?;
        }
        check(&data, &expected)?;
        data.len()
    }

    pub fn radix_links_mutate(&self) -> Result<u64> {
        let data = self.memory.inline_unit()?;
        let mut expected = initial_keys();
        check(&data, &expected)?;
        // The parent at [0x80] has 65 children: edge 254 occupies sorted index
        // 64, but its dense slot is addressed by 254. The selected terminal
        // grows 0 -> 4 -> 16 children capacity; the intervening links stay put.
        for edge in 0..5 {
            let key = descendant(edge);
            data.put(&key, ())?;
            expected.insert(key);
            check(&data, &expected)?;
        }
        assert!(data.remove(&[0x80, 254])?);
        expected.remove(&vec![0x80, 254]);
        check(&data, &expected)?;
        for edge in 0..4 {
            let key = descendant(edge);
            assert!(data.remove(&key)?);
            expected.remove(&key);
            check(&data, &expected)?;
        }
        // The last surviving child carries a 41-byte compressed prefix. Its
        // link replaces the former branching child in the same dense slot.
        assert!(data.get(&[0x80, 254])?.is_none());
        data.len()
    }

    pub fn radix_links_clear(&self) -> Result<u64> {
        let data = self.memory.inline_unit()?;
        let removed = data.clear(66)?;
        assert_eq!(removed, 66);
        assert!(data.is_empty()?);
        Ok(removed as u64)
    }
}
