//! Behavioral tests for approximate membership, not exact cardinality.
mod support;

use cdk_rsx_collections::{
    bloom::{BloomConfig, BloomFilter},
    cell::Cell,
    hashing::StableHash,
};
use cdk_rsx_store::codec::to_bytes;
use cdk_rsx_store::{
    Codec, Error, HybridMemory, OwnerId, Result, Storage, Store, StoreRead, StoreWrite, VecMemory,
};

const OWNER: OwnerId = OwnerId(4_242);
type Backing = HybridMemory<VecMemory, VecMemory>;

fn store() -> Result<Store<Backing>> {
    Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))
}

fn reopen(store: Store<Backing>) -> Result<Store<Backing>> {
    let (retained, stable) = store.into_memory().into_parts();
    Store::open(HybridMemory::new(
        VecMemory::from_bytes(retained.into_bytes()),
        VecMemory::from_bytes(stable.into_bytes()),
    ))
}

fn key(pattern: u32, index: u64) -> u64 {
    match pattern {
        0 => index,
        1 => (index << 32) | 0xa500_0042,
        // A bijection gives dispersed inputs without accidental duplicates.
        _ => index
            .wrapping_mul(0xd134_2543_de82_ef95)
            .rotate_left(23)
            .wrapping_add(0x6789_abcd_0123_4567),
    }
}

#[test]
fn membership_survives_reopen_across_loads_and_key_distributions() -> Result<()> {
    const CAPACITY: u64 = 1_024;
    const QUERIES: u64 = 1_024;
    for placement in [Storage::Retained, Storage::Stable] {
        for pattern in 0..3 {
            let mut store = store()?;
            let filter = store.write(OWNER, |tx| {
                tx.with_storage(placement, |tx| {
                    BloomFilter::<u64>::with_config(
                        tx,
                        BloomConfig::new(CAPACITY, 12, 0x1234_5678)?,
                    )
                })
            })?;
            let encoded = to_bytes(&filter)?;
            let mut inserted = 0;
            for (population, max_false_positives) in [
                (CAPACITY / 2, QUERIES / 10),
                (CAPACITY, QUERIES / 5),
                (CAPACITY * 2, QUERIES * 2 / 5),
            ] {
                store.write(OWNER, |tx| {
                    filter.extend(tx, (inserted..population).map(|n| key(pattern, n)))?;
                    Ok(())
                })?;
                inserted = population;
                store = reopen(store)?;
                let restored = BloomFilter::<u64>::decode(&encoded)?;
                assert_eq!(restored, filter);
                store.read(OWNER, |read| {
                    assert_eq!(read.storage(filter.id())?, placement);
                    assert_eq!(BloomFilter::<u64>::open(read, filter.id())?, filter);
                    let info = restored.info(read)?;
                    assert_eq!(info.capacity, CAPACITY);
                    assert_eq!(info.seed, 0x1234_5678);
                    assert_eq!(info.bit_capacity, u64::from(info.blocks) * 256);
                    assert!(info.set_bits > 0 && info.set_bits <= info.bit_capacity);
                    for n in 0..population {
                        assert!(
                            restored.contains(read, &key(pattern, n))?,
                            "false negative: {placement:?}, pattern {pattern}, n {n}, load {population}"
                        );
                    }
                    let mut false_positives = 0;
                    for n in 100_000..100_000 + QUERIES {
                        false_positives += u64::from(restored.contains(read, &key(pattern, n))?);
                    }
                    eprintln!(
                        "Bloom {placement:?} pattern={pattern} items={population} capacity={CAPACITY}: {false_positives}/{QUERIES} false positives"
                    );
                    // Deliberately broad gross-regression bounds. Split-block
                    // occupancy is not the textbook independent-bit model,
                    // and capacity is not a promised false-positive rate.
                    assert!(false_positives < max_false_positives);
                    Ok(())
                })?;
            }
        }
    }
    Ok(())
}

#[test]
fn duplicate_insert_is_no_change_and_clear_reuses_pages_without_reviving_bits() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let (filter, fresh) = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| {
                let config = BloomConfig::new(20_000, 12, 29)?;
                Ok((
                    BloomFilter::<u64>::with_config(tx, config)?,
                    BloomFilter::<u64>::with_config(tx, config)?,
                ))
            })
        })?;
        store.write(OWNER, |tx| {
            assert!(filter.is_empty(tx)?);
            assert!(!filter.contains(tx, &0)?);
            filter.extend(tx, 0..4_096)?;
            let before = filter.info(tx)?;
            let revision = tx.meta(filter.id())?.revision;
            assert!(!filter.insert(tx, &0)?);
            assert_eq!(filter.info(tx)?, before);
            assert_eq!(tx.meta(filter.id())?.revision, revision);
            Ok(())
        })?;
        let allocated = store.stats()?;
        store.write(OWNER, |tx| filter.clear(tx))?;
        let cleared = store.stats()?;
        assert_eq!(cleared.allocated_blocks, allocated.allocated_blocks);
        assert_eq!(cleared.allocated_bytes, allocated.allocated_bytes);
        assert_eq!(cleared.private_slots, allocated.private_slots);
        store = reopen(store)?;
        store.write(OWNER, |tx| {
            assert!(filter.is_empty(tx)?);
            assert_eq!(filter.info(tx)?.set_bits, 0);
            assert_eq!(filter.capacity(tx)?, 20_000);
            for n in 0..4_096 {
                assert!(!filter.contains(tx, &n)?);
            }
            assert!(filter.insert(tx, &0)?);
            assert!(fresh.insert(tx, &0)?);
            Ok(())
        })?;
        store = reopen(store)?;
        store.read(OWNER, |read| {
            // The old directory and pages remain allocated. Reusing one block
            // must neither revive its old bits nor activate old sibling blocks.
            for n in 0..4_096 {
                assert_eq!(filter.contains(read, &n)?, fresh.contains(read, &n)?);
            }
            assert_eq!(filter.info(read)?, fresh.info(read)?);
            Ok(())
        })?;
        store.write(OWNER, |tx| {
            fresh.dispose(tx)?;
            Ok(())
        })?;
        let before_reuse = store.stats()?;
        store.write(OWNER, |tx| {
            filter.extend(tx, 0..4_096)?;
            Ok(())
        })?;
        let after_reuse = store.stats()?;
        assert_eq!(after_reuse.allocated_blocks, before_reuse.allocated_blocks);
        assert_eq!(after_reuse.private_slots, before_reuse.private_slots);
        store.write(OWNER, |tx| filter.retire(tx))?;
        for _ in 0..2_048 {
            if store.stats()?.retired_resources == 0 {
                break;
            }
            assert!(store.write(OWNER, |tx| tx.reclaim_step(8))? <= 8);
        }
        assert_eq!(store.stats()?.retired_resources, 0);
        assert_eq!(store.stats()?.live_resources, 0);
        assert_eq!(store.stats()?.private_slots, 0);
        assert!(store.read(OWNER, |read| filter.contains(read, &0)).is_err());
    }
    Ok(())
}

/// Same codec, independently versioned hash contracts. Mode zero deliberately
/// collides; mode one exposes a varying hash; mode two can reject a key.
#[derive(Clone, Copy)]
struct TestKey<const MODE: u64>(u64);
impl<const MODE: u64> Codec for TestKey<MODE> {
    const SCHEMA: u64 = 0x424c_4f4f_4d54_4553;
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
impl<const MODE: u64> StableHash for TestKey<MODE> {
    const HASH_SCHEMA: u64 = 0x424c_4f4f_4d48_0000 + MODE;
    fn stable_hash(&self) -> Result<u64> {
        match MODE {
            0 => Ok(7),
            2 if self.0 == u64::MAX => Err(Error::Codec("test hash rejects key")),
            _ => Ok(self.0),
        }
    }
}

#[test]
fn collisions_and_saturation_do_not_turn_bit_changes_into_cardinality() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| {
                let collisions = BloomFilter::<TestKey<0>>::new(tx, 1)?;
                assert!(collisions.insert(tx, &TestKey(1))?);
                assert!(!collisions.insert(tx, &TestKey(2))?);
                assert!(collisions.contains(tx, &TestKey(999))?);
                assert_eq!(collisions.info(tx)?.set_bits, 8);
                assert_eq!(collisions.extend(tx, (3..100).map(TestKey))?, 0);
                let saturated = BloomFilter::<TestKey<1>>::new(tx, 1)?;
                saturated.extend(tx, (0..4_096).map(TestKey))?;
                let info = saturated.info(tx)?;
                assert_eq!(info.set_bits, info.bit_capacity);
                assert_eq!(info.bit_capacity, 256);
                for n in 0..8_192 {
                    assert!(saturated.contains(tx, &TestKey(n))?);
                }
                assert!(!saturated.insert(tx, &TestKey(100_000))?);
                saturated.clear(tx)?;
                assert!(!saturated.contains(tx, &TestKey(0))?);
                Ok(())
            })
        })?;
    }
    Ok(())
}

#[test]
fn large_sparse_filter_allocates_lazily_and_preserves_multilevel_paths() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let before = store.stats()?;
        let filter = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| BloomFilter::<u64>::new(tx, 2_000_000))
        })?;
        assert_eq!(store.stats()?.private_slots, before.private_slots);
        store.write(OWNER, |tx| {
            for n in 0..128 {
                filter.insert(tx, &key(2, n))?;
            }
            Ok(())
        })?;
        // A large logical filter must not reserve every bitmap page up front.
        assert!(store.stats()?.private_slot_bytes < 256 * 1024);
        store = reopen(store)?;
        store.read(OWNER, |read| {
            for n in 0..128 {
                assert!(filter.contains(read, &key(2, n))?);
            }
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn handles_reject_foreign_owner_store_schema_kind_and_retired_identity() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut left = store()?;
        let right = store()?;
        let (filter, cell, custom) = left.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| {
                let filter = BloomFilter::<u64>::new(tx, 100)?;
                filter.insert(tx, &23)?;
                Ok((
                    filter,
                    Cell::new(tx, 23u64)?,
                    BloomFilter::<TestKey<0>>::new(tx, 100)?,
                ))
            })
        })?;
        assert_eq!(
            left.read(OwnerId(OWNER.0 + 1), |read| filter.contains(read, &23)),
            Err(Error::WrongOwner)
        );
        assert_eq!(
            right.read(OWNER, |read| filter.contains(read, &23)),
            Err(Error::WrongStore)
        );
        assert_eq!(
            left.read(OWNER, |read| BloomFilter::<u32>::open(read, filter.id())),
            Err(Error::SchemaMismatch)
        );
        assert_eq!(
            left.read(OWNER, |read| BloomFilter::<TestKey<1>>::open(
                read,
                custom.id()
            )),
            Err(Error::SchemaMismatch)
        );
        assert_eq!(
            left.read(OWNER, |read| BloomFilter::<u64>::open(
                read,
                cell.resource()
            )),
            Err(Error::WrongKind)
        );
        left.write(OWNER, |tx| filter.dispose(tx))?;
        let replacement = left.write(OWNER, |tx| BloomFilter::<u64>::new(tx, 100))?;
        assert_ne!(replacement.id(), filter.id());
        left = reopen(left)?;
        assert!(left.read(OWNER, |read| filter.contains(read, &23)).is_err());
        assert_eq!(
            left.read(OWNER, |read| replacement.contains(read, &23))?,
            false
        );
    }
    Ok(())
}

#[test]
fn failed_hash_aborts_the_whole_host_message_in_both_arenas() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store()?;
        let (filter, retained, stable) = store.write(OWNER, |tx| {
            let filter =
                tx.with_storage(placement, |tx| BloomFilter::<TestKey<2>>::new(tx, 100))?;
            Ok((
                filter,
                Cell::new(tx, 1u64)?,
                tx.with_storage(Storage::Stable, |tx| Cell::new(tx, 2u64))?,
            ))
        })?;
        let before = store.stats()?;
        assert_eq!(
            support::write(&mut store, OWNER, |tx| {
                retained.set(tx, 11)?;
                stable.set(tx, 22)?;
                filter.extend(tx, [TestKey(42), TestKey(u64::MAX)])
            }),
            Err(Error::Codec("test hash rejects key"))
        );
        assert_eq!(store.stats()?, before);
        store.read(OWNER, |read| {
            assert_eq!(retained.get(read)?, 1);
            assert_eq!(stable.get(read)?, 2);
            assert!(filter.is_empty(read)?);
            assert!(!filter.contains(read, &TestKey(42))?);
            Ok(())
        })?;
    }
    Ok(())
}
