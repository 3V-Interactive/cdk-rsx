//! Packed point operations preserve ordering, slots and ordinary fallbacks.
use cdk_rsx_collections::{Map, Set};
use cdk_rsx_store::{
    Codec, Error, HybridMemory, OwnerId, Result, Storage, Store, StoreWrite, VecMemory,
};
use std::{cell::Cell, cmp::Ordering, collections::BTreeMap, ops::Bound::Unbounded};

const OWNER: OwnerId = OwnerId(751);
thread_local! {
    static KEY_DECODES: Cell<usize> = const { Cell::new(0) };
    static VALUE_DECODES: Cell<usize> = const { Cell::new(0) };
}

// Neither Copy nor Clone. Ordering ignores presentation, and reverses the
// integer's order; little-endian encoding is not an ordered byte encoding.
#[derive(Debug)]
struct Key {
    rank: u64,
    presentation: u64,
}
impl PartialEq for Key {
    fn eq(&self, other: &Self) -> bool {
        self.rank == other.rank
    }
}
impl Eq for Key {}
impl PartialOrd for Key {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Key {
    fn cmp(&self, other: &Self) -> Ordering {
        other.rank.cmp(&self.rank)
    }
}
impl Codec for Key {
    const SCHEMA: u64 = 0x4c45_4146_4b45_5936;
    const MAX_SIZE: usize = 24;
    const FIXED_SIZE: Option<usize> = Some(16);
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.rank.encode(out)?;
        self.presentation.encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        KEY_DECODES.with(|count| count.set(count.get() + 1));
        Ok(Self {
            rank: u64::decode(&bytes[..8])?,
            presentation: u64::decode(&bytes[8..])?,
        })
    }
    fn compare_encoded(bytes: &[u8], other: &Self) -> Result<Ordering> {
        Ok(other.rank.cmp(&u64::decode(&bytes[..8])?))
    }
}
#[derive(Debug, PartialEq, Eq)]
struct Value(u64);
impl Codec for Value {
    const SCHEMA: u64 = 0x4c45_4146_5641_4c36;
    const MAX_SIZE: usize = 8;
    const FIXED_SIZE: Option<usize> = Some(8);
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.0.encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        VALUE_DECODES.with(|count| count.set(count.get() + 1));
        Ok(Self(u64::decode(bytes)?))
    }
}
fn reset_decodes() {
    KEY_DECODES.with(|c| c.set(0));
    VALUE_DECODES.with(|c| c.set(0));
}
fn decodes() -> (usize, usize) {
    (KEY_DECODES.with(Cell::get), VALUE_DECODES.with(Cell::get))
}

#[test]
fn fitting_leaf_updates_skip_unrelated_decode_and_preserve_representatives() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
        let map = store.write(OWNER, |write| {
            write.with_storage(placement, |write| {
                Map::from_iter(
                    write,
                    (0..31).map(|n| {
                        (
                            Key {
                                rank: n * 2,
                                presentation: 7,
                            },
                            Value(n * 20),
                        )
                    }),
                )
            })
        })?;
        let mut expected: BTreeMap<_, _> = (0..31).map(|n| (n * 2, (7, n * 20))).collect();
        reset_decodes();
        store.write(OWNER, |write| {
            assert!(map.insert(
                write,
                Key {
                    rank: 1,
                    presentation: 8
                },
                Value(10)
            )?);
            Ok(())
        })?;
        expected.insert(1, (8, 10));
        assert_eq!(decodes(), (0, 0));

        // Remove from the middle, leaving payload slots out of key order.
        store.write(OWNER, |write| {
            assert!(map.remove(
                write,
                &Key {
                    rank: 20,
                    presentation: 0
                }
            )?);
            Ok(())
        })?;
        expected.remove(&20);
        reset_decodes();
        store.write(OWNER, |write| {
            assert!(map.insert(
                write,
                Key {
                    rank: 21,
                    presentation: 9
                },
                Value(210)
            )?);
            assert!(!map.insert(
                write,
                Key {
                    rank: 22,
                    presentation: 99
                },
                Value(2222)
            )?);
            Ok(())
        })?;
        expected.insert(21, (9, 210));
        expected.insert(22, (99, 2222));
        assert_eq!(decodes(), (0, 0));

        let mut stale = store.read(OWNER, |read| map.cursor(read, Unbounded))?;
        reset_decodes();
        store.write(OWNER, |write| {
            assert_eq!(
                map.swap(
                    write,
                    Key {
                        rank: 22,
                        presentation: 101
                    },
                    Value(2223)
                )?,
                Some(Value(2222))
            );
            assert!(matches!(stale.next_key(write), Err(Error::StaleCursor)));
            Ok(())
        })?;
        expected.insert(22, (101, 2223));
        assert_eq!(decodes(), (0, 1));
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |read| {
            for rank in [0, 1, 2, 20, 21, 22, 30, 31, 59, 60, 61, 62] {
                let query = Key {
                    rank,
                    presentation: 0,
                };
                reset_decodes();
                assert_eq!(
                    map.contains_key(read, &query)?,
                    expected.contains_key(&rank)
                );
                assert_eq!(decodes(), (0, 0));
                assert_eq!(
                    map.get(read, &query)?,
                    expected.get(&rank).map(|(_, value)| Value(*value))
                );
                assert_eq!(decodes(), (0, usize::from(expected.contains_key(&rank))));
            }
            for (&rank, &(presentation, value)) in &expected {
                let (stored, actual) = map
                    .get_key_value(
                        read,
                        &Key {
                            rank,
                            presentation: 0,
                        },
                    )?
                    .unwrap();
                assert_eq!(
                    (stored.rank, stored.presentation, actual.0),
                    (rank, presentation, value)
                );
            }
            let entries = map.range(read, Unbounded, Unbounded, usize::MAX)?;
            assert_eq!(
                entries
                    .into_iter()
                    .map(|(k, v)| (k.rank, (k.presentation, v.0)))
                    .collect::<Vec<_>>(),
                expected
                    .iter()
                    .rev()
                    .map(|(&rank, &value)| (rank, value))
                    .collect::<Vec<_>>()
            );
            Ok(())
        })?;
        // A full leaf still takes the ordinary split path, then remains editable.
        store.write(OWNER, |write| {
            assert!(map.insert(
                write,
                Key {
                    rank: 63,
                    presentation: 11
                },
                Value(630)
            )?);
            map.put(
                write,
                Key {
                    rank: 61,
                    presentation: 12,
                },
                Value(610),
            )?;
            Ok(())
        })?;
        expected.insert(63, (11, 630));
        expected.insert(61, (12, 610));
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |read| {
            for (&rank, &(_, value)) in &expected {
                assert_eq!(
                    map.get(
                        read,
                        &Key {
                            rank,
                            presentation: 0
                        }
                    )?,
                    Some(Value(value))
                );
            }
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn set_zero_values_and_zero_width_keys_keep_the_same_semantics() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
        let (set, empty_key) = store.write(OWNER, |write| {
            write.with_storage(placement, |write| {
                let set = Set::new(write)?;
                for rank in 0..80 {
                    assert!(set.insert(write, rank * 2)?);
                }
                let map = Map::new(write)?;
                assert!(map.insert(write, (), [1u8; 13])?);
                assert!(!map.insert(write, (), [2u8; 13])?);
                Ok((set, map))
            })
        })?;
        store.write(OWNER, |write| {
            assert!(set.remove(write, &20u64)?);
            assert!(set.insert(write, 21)?);
            assert!(!set.insert(write, 22)?);
            assert_eq!(empty_key.swap(write, (), [3u8; 13])?, Some([2u8; 13]));
            Ok(())
        })?;
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |read| {
            for rank in 0..161u64 {
                assert_eq!(
                    set.contains(read, &rank)?,
                    (rank < 160 && rank % 2 == 0 && rank != 20) || rank == 21
                );
            }
            assert_eq!(empty_key.get(read, &())?, Some([3u8; 13]));
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn fixed_payload_growth_falls_back_before_publication_and_preserves_every_slot() -> Result<()> {
    fn value(rank: u64, revision: u8) -> [u8; 257] {
        std::array::from_fn(|index| (rank as u8).wrapping_add(index as u8) ^ revision)
    }
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
        let map = store.write(OWNER, |write| {
            write.with_storage(placement, |write| Map::new(write))
        })?;
        let mut expected = BTreeMap::new();
        for rank in (0..113).map(|n| n * 37 % 113) {
            store.write(OWNER, |write| {
                assert!(map.insert(write, rank, value(rank, 0))?);
                Ok(())
            })?;
            expected.insert(rank, value(rank, 0));
        }
        store.write(OWNER, |write| {
            for rank in (0..113).step_by(3) {
                assert!(map.remove(write, &rank)?);
                expected.remove(&rank);
            }
            for rank in (0..113).filter(|rank| rank % 3 == 0).rev() {
                assert!(map.insert(write, rank, value(rank, 1))?);
                expected.insert(rank, value(rank, 1));
            }
            for rank in (0..113).step_by(7) {
                let old = expected.insert(rank, value(rank, 2));
                assert_eq!(map.swap(write, rank, value(rank, 2))?, old);
            }
            Ok(())
        })?;
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |read| {
            assert_eq!(
                map.range(read, Unbounded, Unbounded, usize::MAX)?,
                expected.into_iter().collect::<Vec<_>>()
            );
            Ok(())
        })?;
    }
    Ok(())
}
