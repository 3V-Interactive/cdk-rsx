//! Native causal counters, not IC instructions or physical page counts.
#[path = "../../cdk-rsx-bench/src/counting.rs"]
mod counting;

use cdk_rsx_collections::{HashMap, StableHash};
use cdk_rsx_store::{Codec, HybridMemory, OwnerId, Result, Storage, Store, StoreWrite};
use counting::CountingMemory;
use std::cell::Cell;

thread_local! { static CALLS: Cell<[u64; 3]> = const { Cell::new([0; 3]) }; }
fn count(index: usize) {
    CALLS.with(|counts| {
        let mut c = counts.get();
        c[index] += 1;
        counts.set(c);
    });
}
#[derive(Clone, Debug)]
struct Key(u64);
impl PartialEq for Key {
    fn eq(&self, other: &Self) -> bool {
        count(2);
        self.0 == other.0
    }
}
impl Eq for Key {}
impl Codec for Key {
    const SCHEMA: u64 = u64::SCHEMA;
    const MAX_SIZE: usize = u64::MAX_SIZE;
    const FIXED_SIZE: Option<usize> = u64::FIXED_SIZE;
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.0.encode(out)
    }
    fn encode_fixed(&self, out: &mut [u8]) -> Result<()> {
        self.0.encode_fixed(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        count(1);
        Ok(Self(u64::decode(bytes)?))
    }
}
impl StableHash for Key {
    const HASH_SCHEMA: u64 = u64::HASH_SCHEMA;
    fn stable_hash(&self) -> Result<u64> {
        count(0);
        self.0.stable_hash()
    }
}

#[test]
fn clear_diagnostic() -> Result<()> {
    const SIZE: u64 = 4096;
    const OWNER: OwnerId = OwnerId(859);
    for placement in [Storage::Retained, Storage::Stable] {
        for budget in [1, 32, 1024] {
            let (retained, retained_meter) = CountingMemory::new();
            let (stable, stable_meter) = CountingMemory::new();
            let mut store = Store::format(HybridMemory::new(retained, stable))?;
            let map = store.write(OWNER, |tx| {
                tx.with_storage(placement, HashMap::<Key, u64>::new)
            })?;
            for start in (0..SIZE).step_by(512) {
                store.write(OWNER, |tx| {
                    for ordinal in start..start + 512 {
                        let key = ordinal.wrapping_mul(7919) & (SIZE - 1);
                        map.put(tx, Key(key), key)?;
                    }
                    Ok(())
                })?;
            }
            let before = store.read(OWNER, |r| {
                let mut cursor = map.cursor(r)?;
                let mut keys = Vec::new();
                while let Some(key) = cursor.next_key(r)? {
                    keys.push(key.0);
                }
                Ok(keys)
            })?;
            retained_meter.reset();
            stable_meter.reset();
            CALLS.with(|c| c.set([0; 3]));
            let removed = store.write(OWNER, |tx| map.clear_step(tx, budget))?;
            let calls = CALLS.with(Cell::get);
            let r = retained_meter.snapshot();
            let s = stable_meter.snapshot();
            println!(
                "clear_diagnostic size={SIZE} placement={placement:?} budget={budget} removed={removed} hash={} decode={} eq={} retained={r:?} stable={s:?}",
                calls[0], calls[1], calls[2]
            );
            assert_eq!(removed, budget as u64);
            store.read(OWNER, |r| {
                assert_eq!(map.len(r)?, SIZE - removed);
                let mut cursor = map.cursor(r)?;
                let mut after = Vec::new();
                while let Some(key) = cursor.next_key(r)? {
                    after.push(key.0);
                }
                assert_eq!(after, &before[budget..]);
                Ok(())
            })?;
        }
    }
    Ok(())
}
