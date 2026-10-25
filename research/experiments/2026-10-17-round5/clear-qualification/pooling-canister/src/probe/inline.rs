//! Small persistent profile boundaries; no duplicate large fanout campaign.
use super::ProbeView;
use cdk_rsx_collections::binding::RadixMapView;
use cdk_rsx_store::binding::{Access, MutAccess};
use cdk_rsx_store::codec::BoundedBytes;
use cdk_rsx_store::{Codec, Error, Result};
use std::fmt::Debug;

const KEYS: [&[u8]; 3] = [b"", b"a", b"ab"];

fn insert<V: Codec + Clone, A: MutAccess>(map: RadixMapView<V, A>, value: V) -> Result<u64> {
    if !map.is_empty()? {
        return Err(Error::AlreadyExists);
    }
    for key in KEYS {
        map.put(key, value.clone())?;
    }
    map.len()
}

fn verify<V: Codec + PartialEq + Debug, A: Access>(
    map: RadixMapView<V, A>,
    value: V,
) -> Result<u64> {
    let len = map.len()?;
    assert!(len <= KEYS.len() as u64);
    // clear(1) removes the next lexicographic key. The surviving suffix also
    // checks terminal presence after empty-key removal and prefix compression.
    let remaining = &KEYS[KEYS.len() - len as usize..];
    for (index, key) in KEYS.iter().enumerate() {
        let got = map.get(key)?;
        let expected = if index >= KEYS.len() - len as usize {
            Some(&value)
        } else {
            None
        };
        assert_eq!(got.as_ref(), expected);
        assert_eq!(map.contains_key(key)?, expected.is_some());
    }
    assert!(map.get(b"missing")?.is_none());
    let mut iter = map.iter()?;
    for key in remaining {
        let (got_key, got_value) = iter.try_next()?.ok_or(Error::NotFound)?;
        assert_eq!(got_key.as_slice(), *key);
        assert_eq!(got_value, value);
    }
    assert!(iter.try_next()?.is_none());
    Ok(len)
}

fn clear<V: Codec, A: MutAccess>(map: RadixMapView<V, A>) -> Result<(u64, u64)> {
    let removed = map.clear(1)? as u64;
    assert!(removed <= 1);
    Ok((removed, map.len()?))
}

impl<A: Access> ProbeView<'_, A> {
    pub fn inline_verify(&self) -> Result<Vec<u64>> {
        Ok(vec![
            verify(self.memory.inline_unit()?, ())?,
            verify(self.memory.inline_fixed16()?, [0; 16])?,
            verify(self.memory.inline_fixed17()?, [0; 17])?,
            verify(
                self.memory.inline_variable16()?,
                BoundedBytes::new([0; 16])?,
            )?,
        ])
    }
}

impl<A: MutAccess> ProbeView<'_, A> {
    pub fn inline_insert(&self, kind: u8) -> Result<Vec<u64>> {
        let len = match kind {
            0 => insert(self.memory.inline_unit()?, ())?,
            1 => insert(self.memory.inline_fixed16()?, [0; 16])?,
            2 => insert(self.memory.inline_fixed17()?, [0; 17])?,
            3 => insert(
                self.memory.inline_variable16()?,
                BoundedBytes::new([0; 16])?,
            )?,
            _ => return Err(Error::InvalidInput("unknown inline boundary kind")),
        };
        assert_eq!(len, 3);
        Ok(vec![u64::from(kind), len])
    }

    pub fn inline_clear(&self, kind: u8) -> Result<Vec<u64>> {
        let (removed, remaining) = match kind {
            0 => clear(self.memory.inline_unit()?)?,
            1 => clear(self.memory.inline_fixed16()?)?,
            2 => clear(self.memory.inline_fixed17()?)?,
            3 => clear(self.memory.inline_variable16()?)?,
            _ => return Err(Error::InvalidInput("unknown inline boundary kind")),
        };
        Ok(vec![u64::from(kind), removed, remaining])
    }
}
