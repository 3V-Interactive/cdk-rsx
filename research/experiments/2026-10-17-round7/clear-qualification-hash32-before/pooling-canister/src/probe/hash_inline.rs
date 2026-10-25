//! Persisted zero singleton, exact-hash collision promotion and deep group split.
use super::{Mem, ProbeView};
use cdk_rsx_collections::binding::HashMapView;
use cdk_rsx_store::binding::{Access, MutAccess};
use cdk_rsx_store::{Error, Result};

fn key(id: u64) -> Mem::DirectedInline {
    Mem::DirectedInline { id }
}

fn rows<A: Access>(map: &HashMapView<Mem::DirectedInline, u64, A>) -> Result<Vec<(u64, u64)>> {
    let mut rows = Vec::new();
    for entry in map.iter()? {
        let (key, value) = entry?;
        assert_eq!(map.get_key_value(&key)?, Some((key, value)));
        rows.push((key.id, value));
    }
    rows.sort_unstable();
    assert_eq!(map.len()?, rows.len() as u64);
    assert!(rows.windows(2).all(|pair| pair[0].0 != pair[1].0));
    assert!(map.get(&key(65))?.is_none());
    Ok(rows)
}

fn initial() -> Vec<(u64, u64)> {
    (0..64).map(|rank| (rank, rank)).collect()
}

fn promoted() -> Vec<(u64, u64)> {
    (0..65)
        .map(|rank| (rank, rank))
        .chain([(256, 1000)])
        .collect()
}

impl<A: Access> ProbeView<'_, A> {
    pub fn hash_inline_verify(&self) -> Result<Vec<u64>> {
        Ok(rows(&self.memory.hash_inline()?)?
            .into_iter()
            .flat_map(|(id, value)| [id, value])
            .collect())
    }
}

impl<A: MutAccess> ProbeView<'_, A> {
    pub fn hash_inline_prepare(&self) -> Result<u64> {
        let data = self.memory.hash_inline()?;
        if !data.is_empty()? {
            return Err(Error::AlreadyExists);
        }
        // Appending the zero pair last exercises the high inline-mask bit when
        // the selected leaf geometry holds all 64 distinct full hashes.
        for rank in (1..64).chain(core::iter::once(0)) {
            assert!(data.insert(key(rank), rank)?);
        }
        assert_eq!(rows(&data)?, initial());
        data.len()
    }

    pub fn hash_inline_mutate(&self) -> Result<u64> {
        let data = self.memory.hash_inline()?;
        assert_eq!(rows(&data)?, initial());
        let mut stale = data.iter()?;
        // identity 1, rank 0 collides with the existing all-zero key. Its group
        // becomes an external chain while the other singleton groups stay live.
        assert!(data.insert(key(256), 1000)?);
        assert_eq!(stale.try_next(), Err(Error::StaleCursor));
        assert_eq!(data.get(&key(0))?, Some(0));
        assert_eq!(data.get(&key(256))?, Some(1000));
        let mut expected = initial();
        expected.push((256, 1000));
        assert_eq!(rows(&data)?, expected);

        let mut stale = data.iter()?;
        assert!(data.insert(key(64), 64)?);
        assert_eq!(stale.try_next(), Err(Error::StaleCursor));
        assert_eq!(rows(&data)?, promoted());
        data.len()
    }

    pub fn hash_inline_collapse(&self) -> Result<u64> {
        let data = self.memory.hash_inline()?;
        assert_eq!(rows(&data)?, promoted());
        assert_eq!(data.take(&key(0))?, Some(0));
        assert!(data.get(&key(0))?.is_none());
        assert_eq!(data.get(&key(256))?, Some(1000));
        let mut expected = promoted();
        expected.remove(0);
        assert_eq!(rows(&data)?, expected);
        assert_eq!(data.take(&key(256))?, Some(1000));
        assert!(data.get(&key(256))?.is_none());
        assert!(data.insert(key(0), 0)?);
        assert_eq!(
            rows(&data)?,
            (0..65).map(|rank| (rank, rank)).collect::<Vec<_>>()
        );
        data.len()
    }

    pub fn hash_inline_clear(&self, budget: u64) -> Result<Vec<u64>> {
        let data = self.memory.hash_inline()?;
        let before = data.len()?;
        let limit = usize::try_from(budget).map_err(|_| Error::Bounds)?;
        let removed = data.clear(limit)? as u64;
        assert_eq!(removed, before.min(budget));
        Ok(vec![removed, data.len()?])
    }
}
