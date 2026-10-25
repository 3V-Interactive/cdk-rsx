//! Reverse navigation is checked against independent ordered fixtures, including
//! tree heights requiring multiple saved ancestors and both Store placements.
use cdk_rsx_collections::Map;
use cdk_rsx_store::StoreWrite;
use cdk_rsx_store::codec::BoundedBytes;
use cdk_rsx_store::{Codec, Error, HybridMemory, OwnerId, Result, Storage, Store, VecMemory};
use core::cmp::Ordering;
use core::ops::Bound::{self, Excluded, Included, Unbounded};

const OWNER: OwnerId = OwnerId(744);
type Backing = HybridMemory<VecMemory, VecMemory>;

fn store() -> Store<Backing> {
    Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new())).unwrap()
}

#[test]
fn empty_and_singleton_reverse_cursors_respect_equal_endpoints() {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store();
        let map = store
            .write(OWNER, |tx| tx.with_storage(placement, Map::<u64, u64>::new))
            .unwrap();
        store
            .read(OWNER, |read| {
                assert_eq!(map.reverse_cursor(read, Unbounded)?.next(read)?, None);
                assert!(map.reverse_range(read, Unbounded, Unbounded, 1)?.is_empty());
                assert!(
                    map.reverse_keys(read, Included(&1), Included(&1), 1)?
                        .is_empty()
                );
                assert_eq!(map.get_key_value(read, &1)?, None);
                Ok(())
            })
            .unwrap();
        store.write(OWNER, |tx| map.put(tx, 1, 99)).unwrap();
        store
            .read(OWNER, |read| {
                for lower in [Included(&1), Excluded(&1)] {
                    for upper in [Included(&1), Excluded(&1)] {
                        let expected =
                            if matches!(lower, Included(_)) && matches!(upper, Included(_)) {
                                vec![(1, 99)]
                            } else {
                                Vec::new()
                            };
                        assert_eq!(map.reverse_range(read, lower, upper, 1)?, expected);
                    }
                }
                let mut cursor = map.reverse_cursor(read, Unbounded)?;
                assert_eq!(cursor.next_bounded(read, Excluded(&1))?, None);
                assert_eq!(cursor.next_bounded(read, Included(&1))?, Some((1, 99)));
                assert_eq!(cursor.next_bounded(read, Unbounded)?, None);
                Ok(())
            })
            .unwrap();
        store.write(OWNER, |tx| map.remove(tx, &1)).unwrap();
        store = Store::open(store.into_memory()).unwrap();
        assert_eq!(
            store
                .read(OWNER, |read| map
                    .reverse_cursor(read, Unbounded)?
                    .next(read))
                .unwrap(),
            None
        );
    }
}

#[test]
fn reverse_cursor_crosses_ten_thousand_entries_and_reopens_in_both_placements() {
    const COUNT: u64 = 10_003;
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store();
        let map = store
            .write(OWNER, |tx| {
                tx.with_storage(placement, |tx| {
                    let map = Map::new(tx)?;
                    for key in (0..COUNT).rev() {
                        map.put(tx, key, key * 17)?;
                    }
                    Ok(map)
                })
            })
            .unwrap();
        store = Store::open(store.into_memory()).unwrap();
        store
            .read(OWNER, |read| {
                let mut cursor = map.reverse_cursor(read, Unbounded)?;
                for key in (0..COUNT).rev() {
                    // Switching between key and entry steps must keep the same
                    // tree path and payload-window position.
                    if key % 3 == 0 {
                        assert_eq!(cursor.next_key(read)?, Some(key));
                    } else {
                        assert_eq!(cursor.next(read)?, Some((key, key * 17)));
                    }
                }
                assert_eq!(cursor.next(read)?, None);
                assert_eq!(cursor.next_key(read)?, None);
                for end in [0, 1, 15, 16, 32, 511, 512, 4_999, COUNT - 1, COUNT] {
                    for inclusive in [false, true] {
                        let bound = if inclusive {
                            Included(&end)
                        } else {
                            Excluded(&end)
                        };
                        let mut cursor = map.reverse_cursor(read, bound)?;
                        for key in (0..COUNT)
                            .filter(|key| *key < end || (inclusive && *key == end))
                            .rev()
                            .take(71)
                        {
                            assert_eq!(cursor.next(read)?, Some((key, key * 17)));
                        }
                    }
                }
                Ok(())
            })
            .unwrap();
        store
            .write(OWNER, |tx| {
                for key in (0..COUNT).step_by(3) {
                    assert!(map.remove(tx, &key)?);
                }
                Ok(())
            })
            .unwrap();
        store = Store::open(store.into_memory()).unwrap();
        assert_eq!(
            store
                .read(OWNER, |read| map.reverse_keys(
                    read,
                    Unbounded,
                    Unbounded,
                    usize::MAX
                ))
                .unwrap(),
            (0..COUNT)
                .filter(|key| key % 3 != 0)
                .rev()
                .collect::<Vec<_>>()
        );
    }
}

#[test]
fn reverse_pages_obey_both_bounds_limits_and_empty_ranges() {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store();
        let map = store
            .write(OWNER, |tx| {
                tx.with_storage(placement, |tx| {
                    let map = Map::new(tx)?;
                    for key in (0..257u64).map(|n| n * 2) {
                        map.put(tx, key, key + 7)?;
                    }
                    Ok(map)
                })
            })
            .unwrap();
        let bounds = [
            Unbounded,
            Included(0),
            Excluded(0),
            Included(31),
            Excluded(32),
            Included(257),
            Excluded(512),
            Included(900),
        ];
        store
            .read(OWNER, |read| {
                for lower in &bounds {
                    for upper in &bounds {
                        for limit in [0, 1, 17, usize::MAX] {
                            let expected: Vec<_> = (0..257u64)
                                .map(|n| n * 2)
                                .filter(|key| allowed(*key, lower.as_ref(), upper.as_ref()))
                                .rev()
                                .take(limit)
                                .map(|key| (key, key + 7))
                                .collect();
                            assert_eq!(
                                map.reverse_range(read, lower.as_ref(), upper.as_ref(), limit)?,
                                expected
                            );
                            assert_eq!(
                                map.reverse_keys(read, lower.as_ref(), upper.as_ref(), limit)?,
                                expected.iter().map(|&(key, _)| key).collect::<Vec<_>>()
                            );
                        }
                    }
                }
                Ok(())
            })
            .unwrap();
    }
}

fn allowed(key: u64, lower: Bound<&u64>, upper: Bound<&u64>) -> bool {
    let after = match lower {
        Included(start) => key >= *start,
        Excluded(start) => key > *start,
        Unbounded => true,
    };
    let before = match upper {
        Included(end) => key <= *end,
        Excluded(end) => key < *end,
        Unbounded => true,
    };
    after && before
}

#[test]
fn reverse_payload_windows_cover_variable_values_and_mutations_invalidate_cursors() {
    type Bytes = BoundedBytes<4096>;
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store();
        let map = store
            .write(OWNER, |tx| {
                tx.with_storage(placement, |tx| {
                    let map = Map::<u64, Bytes>::new(tx)?;
                    for key in 0..301u64 {
                        map.put(tx, key, bytes(key))?;
                    }
                    Ok(map)
                })
            })
            .unwrap();
        store
            .read(OWNER, |read| {
                let mut cursor = map.reverse_cursor(read, Unbounded)?;
                for key in (0..301).rev() {
                    assert_eq!(cursor.next(read)?, Some((key, bytes(key))));
                }
                assert_eq!(cursor.next(read)?, None);
                Ok(())
            })
            .unwrap();
        let mut cursor = store
            .read(OWNER, |read| map.reverse_cursor(read, Unbounded))
            .unwrap();
        store
            .write(OWNER, |tx| map.put(tx, 300, bytes(45)))
            .unwrap();
        assert_eq!(
            store.read(OWNER, |read| cursor.next(read)),
            Err(Error::StaleCursor)
        );
        assert_eq!(
            store.read(OWNER, |read| cursor.next_key(read)),
            Err(Error::StaleCursor)
        );
        let mut cursor = store
            .read(OWNER, |read| map.reverse_cursor(read, Excluded(&100)))
            .unwrap();
        store.write(OWNER, |tx| map.remove(tx, &10)).unwrap();
        assert_eq!(
            store.read(OWNER, |read| cursor.next(read)),
            Err(Error::StaleCursor)
        );
    }

    fn bytes(key: u64) -> Bytes {
        let len = match key % 5 {
            0 => 0,
            1 => 1,
            2 => 37,
            3 => 2_037,
            _ => 4_092,
        };
        Bytes::new(vec![key as u8; len]).unwrap()
    }
}

#[derive(Debug)]
struct LabelledKey {
    order: u64,
    label: u64,
}

impl PartialEq for LabelledKey {
    fn eq(&self, other: &Self) -> bool {
        self.order == other.order
    }
}
impl Eq for LabelledKey {}
impl PartialOrd for LabelledKey {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for LabelledKey {
    fn cmp(&self, other: &Self) -> Ordering {
        self.order.cmp(&other.order)
    }
}
impl Codec for LabelledKey {
    const SCHEMA: u64 = 0x4e41_564b;
    const MAX_SIZE: usize = <(u64, u64)>::MAX_SIZE;
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        (self.order, self.label).encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        let (order, label) = <(u64, u64)>::decode(bytes)?;
        Ok(Self { order, label })
    }
}

#[test]
fn get_key_value_returns_the_stored_representative_of_a_compare_equal_key() {
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = store();
        let map = store
            .write(OWNER, |tx| {
                tx.with_storage(placement, |tx| {
                    let map = Map::new(tx)?;
                    for order in 0..513 {
                        map.put(
                            tx,
                            LabelledKey {
                                order,
                                label: order + 1_000,
                            },
                            order * 3,
                        )?;
                    }
                    Ok(map)
                })
            })
            .unwrap();
        store
            .read(OWNER, |read| {
                for order in [0, 16, 17, 255, 512] {
                    let (key, value) = map
                        .get_key_value(read, &LabelledKey { order, label: 9 })?
                        .unwrap();
                    assert_eq!(
                        (key.order, key.label, value),
                        (order, order + 1_000, order * 3)
                    );
                }
                assert!(
                    map.get_key_value(
                        read,
                        &LabelledKey {
                            order: 513,
                            label: 9
                        }
                    )?
                    .is_none()
                );
                Ok(())
            })
            .unwrap();
    }
}
