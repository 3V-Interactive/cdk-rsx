//! Controlled hashes force capacity growth beneath root and private parents.
use cdk_rsx_collections::{HashMap, StableHash};
use cdk_rsx_store::{Codec, Error, Result, StoreWrite};
use std::collections::BTreeSet;

#[derive(PartialEq, Eq)]
struct Directed(u64);
impl Codec for Directed {
    const SCHEMA: u64 = 0x5253_5848_4745_4f31;
    const MAX_SIZE: usize = 8;
    const FIXED_SIZE: Option<usize> = Some(8);
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.0.encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        Ok(Self(u64::decode(bytes)?))
    }
}
impl StableHash for Directed {
    const HASH_SCHEMA: u64 = 0x5253_5848_4745_4f32;
    fn stable_hash(&self) -> Result<u64> {
        Ok(self.0)
    }
}

pub(super) fn run(tx: &mut impl StoreWrite) -> Result<Vec<u64>> {
    let map = HashMap::<Directed, u64>::new(tx)?;
    // Populate prefix zero only once in the initial root leaf. The next
    // phases grow that child and its child beyond both 16- and 64-group limits.
    let nonzero: Vec<u64> = (0..63).map(|i| i / 15 * 16 + i % 15 + 1).collect();
    let keys: Vec<u64> = core::iter::once(0)
        .chain(nonzero.iter().copied())
        .chain(nonzero.iter().map(|hash| 16 * hash))
        .chain(core::iter::once(256))
        .chain(nonzero.iter().skip(1).map(|hash| 256 * hash))
        .chain(core::iter::once(4096))
        .collect();
    assert_eq!(keys.len(), 191);
    for (position, &key) in keys.iter().enumerate() {
        let mut cursor = map.cursor(tx)?;
        map.put(tx, Directed(key), key * 17)?;
        assert!(matches!(cursor.next(tx), Err(Error::StaleCursor)));
        for &saved in &keys[..=position] {
            assert_eq!(map.get(tx, &Directed(saved))?, Some(saved * 17));
        }
    }
    let mut found = BTreeSet::new();
    let mut cursor = map.cursor(tx)?;
    while let Some((key, value)) = cursor.next(tx)? {
        assert_eq!(value, key.0 * 17);
        assert!(found.insert(key.0));
    }
    assert_eq!(found, keys.iter().copied().collect());
    // Prune nested leaves, then refill; key 0 keeps their branch alive.
    for &key in keys.iter().rev().take(64) {
        assert!(map.remove(tx, &Directed(key))?);
    }
    for &key in keys.iter().rev().take(64) {
        map.put(tx, Directed(key), key * 17)?;
    }
    let mut cleared = 0;
    while map.len(tx)? != 0 {
        assert_eq!(map.clear_step(tx, 1)?, 1);
        cleared += 1;
    }
    for &key in &keys {
        map.put(tx, Directed(key), key * 17)?;
    }
    for &key in &keys {
        assert_eq!(map.get(tx, &Directed(key))?, Some(key * 17));
    }
    let refilled = map.len(tx)?;
    map.dispose(tx)?;
    Ok(vec![keys.len() as u64, cleared, refilled])
}
