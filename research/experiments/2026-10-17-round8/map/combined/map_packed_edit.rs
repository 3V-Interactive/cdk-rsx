//! Packed point operations preserve ordering, slots and ordinary fallbacks.
use cdk_rsx_collections::Map;
use cdk_rsx_store::{
    Codec, Error, HybridMemory, OwnerId, Result, Storage, Store, StoreWrite, VecMemory,
};
use std::{cell::Cell, cmp::Ordering, ops::Bound::Unbounded};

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
fn edits_replace_and_upsert_touch_only_the_selected_value_and_preserve_key_semantics() -> Result<()>
{
    for placement in [Storage::Retained, Storage::Stable] {
        for count in [1, 8, 31, 32, 257, 4_099] {
            let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
            let map = store.write(OWNER, |tx| {
                tx.with_storage(placement, |tx| {
                    Map::from_iter(
                        tx,
                        (0..count).map(|rank| {
                            (
                                Key {
                                    rank,
                                    presentation: 7,
                                },
                                Value(rank),
                            )
                        }),
                    )
                })
            })?;
            let rank = count / 2;
            let query = Key {
                rank,
                presentation: 99,
            };
            reset_decodes();
            store.write(OWNER, |tx| {
                assert_eq!(
                    map.edit(tx, &query, |v| {
                        v.0 += 10;
                        Ok(v.0)
                    })?,
                    Some(rank + 10)
                );
                Ok(())
            })?;
            assert_eq!(decodes(), (0, 1));
            let (key, value) = store
                .read(OWNER, |r| map.get_key_value(r, &query))?
                .unwrap();
            assert_eq!((key.presentation, value.0), (7, rank + 10));
            reset_decodes();
            store.write(OWNER, |tx| {
                assert_eq!(
                    map.replace(
                        tx,
                        Key {
                            rank,
                            presentation: 88
                        },
                        Value(rank + 20)
                    )?,
                    Some(Value(rank + 10))
                );
                Ok(())
            })?;
            assert_eq!(decodes(), (0, 1));
            reset_decodes();
            store.write(OWNER, |tx| {
                assert!(!map.upsert(
                    tx,
                    Key {
                        rank,
                        presentation: 77
                    },
                    |old| Ok(Value(old.unwrap().0 + 10))
                )?);
                Ok(())
            })?;
            assert_eq!(decodes(), (0, 1));
            let mut cursor = store.read(OWNER, |r| map.cursor(r, Unbounded))?;
            store.write(OWNER, |tx| {
                assert_eq!(
                    map.edit(tx, &query, |v| {
                        v.0 = 999;
                        Err::<(), _>(Error::InvalidInput("reject"))
                    }),
                    Err(Error::InvalidInput("reject"))
                );
                assert!(cursor.next(tx)?.is_some());
                assert_eq!(
                    map.edit(
                        tx,
                        &Key {
                            rank: count + 1,
                            presentation: 0
                        },
                        |_| panic!("missing callback")
                    )?,
                    None::<()>
                );
                map.edit(tx, &query, |v| {
                    v.0 += 1;
                    Ok(())
                })?;
                assert!(matches!(cursor.next(tx), Err(Error::StaleCursor)));
                Ok(())
            })?;
            store = Store::open(store.into_memory())?;
            store.read(OWNER, |r| {
                let pairs = map.range(r, Unbounded, Unbounded, usize::MAX)?;
                assert_eq!(pairs.len(), count as usize);
                for (key, value) in pairs {
                    assert_eq!(key.presentation, if key.rank == rank { 77 } else { 7 });
                    assert_eq!(value.0, key.rank + if key.rank == rank { 31 } else { 0 });
                }
                Ok(())
            })?;
        }
    }
    Ok(())
}

#[test]
fn zero_width_slot_edits_publish_revision_without_a_payload_slab() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
        let map = store.write(OWNER, |tx| {
            tx.with_storage(placement, |tx| Map::from_iter(tx, [((), ())]))
        })?;
        let mut cursor = store.read(OWNER, |r| map.cursor(r, Unbounded))?;
        store.write(OWNER, |tx| {
            assert_eq!(map.edit(tx, &(), |_| Ok(5))?, Some(5));
            assert!(matches!(cursor.next(tx), Err(Error::StaleCursor)));
            assert_eq!(map.replace(tx, (), ())?, Some(()));
            Ok(())
        })?;
        store = Store::open(store.into_memory())?;
        assert_eq!(store.read(OWNER, |r| map.get(r, &()))?, Some(()));
    }
    Ok(())
}
