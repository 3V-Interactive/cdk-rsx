//! Requested-byte locality contracts, independent of the map's on-disk format.
//!
//! These tests do not claim anything about OS faults or IC physical pages. They
//! record the exact byte ranges requested from `Memory` and ensure a key-only
//! operation does not request values, even when several maps grow interleaved.
use cdk_rsx_store::codec::BoundedBytes;
use cdk_rsx_store::collections::map::Map;
use cdk_rsx_store::{Memory, OwnerId, Result, Store, VecMemory};
use std::cell::{Cell, RefCell};
use std::ops::{Bound::*, Range};

const OWNER: OwnerId = OwnerId(916);
const VALUE_TAG: &[u8; 16] = b"map-value-probe!";
type Value = BoundedBytes<1024>;

#[derive(Default)]
struct TracingMemory {
    inner: VecMemory,
    enabled: Cell<bool>,
    reads: RefCell<Vec<Range<u64>>>,
}

impl TracingMemory {
    fn begin(&self) {
        self.reads.borrow_mut().clear();
        self.enabled.set(true);
    }

    fn end(&self) -> Vec<Range<u64>> {
        self.enabled.set(false);
        std::mem::take(&mut *self.reads.borrow_mut())
    }
}

impl Memory for TracingMemory {
    fn len(&self) -> u64 {
        self.inner.len()
    }

    fn grow_to(&mut self, new_len: u64) -> Result<()> {
        self.inner.grow_to(new_len)
    }

    fn read(&self, offset: u64, out: &mut [u8]) -> Result<()> {
        if self.enabled.get() && !out.is_empty() {
            self.reads
                .borrow_mut()
                .push(offset..offset + out.len() as u64);
        }
        self.inner.read(offset, out)
    }

    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {
        self.inner.write(offset, bytes)
    }
}

fn value(map: usize, key: u64) -> Value {
    // A unique long pattern avoids treating an ordinary index/header integer
    // as a value. Different lengths exercise offsets within a packed slab.
    let length = 257 + ((map * 127 + key as usize * 19) % 700);
    let mut state = 0x243f_6a88_85a3_08d3u64 ^ ((map as u64 + 1) << 48) ^ key;
    let mut bytes = Vec::with_capacity(length);
    bytes.extend_from_slice(VALUE_TAG);
    bytes.extend_from_slice(&(map as u64).to_le_bytes());
    bytes.extend_from_slice(&key.to_le_bytes());
    while bytes.len() < length {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        bytes.push(state as u8);
    }
    Value::new(bytes).unwrap()
}

struct Payload {
    map: usize,
    key: u64,
    range: Range<u64>,
}

fn payload_ranges(memory: &TracingMemory, maps: usize, entries: u64) -> Vec<Payload> {
    let bytes = memory.inner.as_bytes();
    let mut ranges = Vec::new();
    let mut occurrences = vec![vec![0; entries as usize]; maps];
    for (offset, window) in bytes.windows(VALUE_TAG.len()).enumerate() {
        if window != VALUE_TAG {
            continue;
        }
        let Some(identity) = bytes.get(offset + 16..offset + 32) else {
            continue;
        };
        let map = u64::from_le_bytes(identity[..8].try_into().unwrap()) as usize;
        let key = u64::from_le_bytes(identity[8..].try_into().unwrap());
        if map >= maps || key >= entries * 2 || !key.is_multiple_of(2) {
            continue;
        }
        let payload = value(map, key);
        if bytes.get(offset..offset + payload.len()) == Some(payload.as_slice()) {
            ranges.push(Payload {
                map,
                key,
                range: offset as u64..(offset + payload.len()) as u64,
            });
            occurrences[map][key as usize / 2] += 1;
        }
    }
    for (map, counts) in occurrences.iter().enumerate() {
        for (entry, count) in counts.iter().enumerate() {
            assert!(
                *count > 0,
                "missing payload for map {map}, key {}",
                entry * 2
            );
        }
    }
    ranges
}

fn overlaps(a: &Range<u64>, b: &Range<u64>) -> bool {
    a.start < b.end && b.start < a.end
}

fn assert_payload_reads(
    memory: &TracingMemory,
    payloads: &[Payload],
    selected: Option<(usize, u64)>,
) {
    let reads = memory.end();
    assert!(!reads.is_empty(), "operation must exercise backing reads");
    let mut selected_read = false;
    for payload in payloads {
        for read in &reads {
            if overlaps(&payload.range, read) {
                assert_eq!(
                    selected,
                    Some((payload.map, payload.key)),
                    "unexpected read {read:?} touches map {} key {} value at {:?}",
                    payload.map,
                    payload.key,
                    payload.range,
                );
                selected_read = true;
            }
        }
    }
    assert_eq!(
        selected_read,
        selected.is_some(),
        "a successful value lookup must read its requested payload"
    );
}

fn fixture(entries: u64) -> (Store<TracingMemory>, [Map<u64, Value>; 3], Vec<Payload>) {
    let mut store = Store::format(TracingMemory::default()).unwrap();
    let maps = store
        .write(OWNER, |tx| {
            Ok([Map::new(tx)?, Map::new(tx)?, Map::new(tx)?])
        })
        .unwrap();
    // Deliberately alternate maps for every insertion: their allocator traffic
    // is interleaved rather than constructing each tree as one isolated batch.
    for key in (0..entries).map(|n| n * 2) {
        for (index, map) in maps.iter().enumerate() {
            store
                .write(OWNER, |tx| map.put(tx, key, value(index, key)))
                .unwrap();
        }
    }
    let store = Store::open(store.into_memory()).unwrap();
    let payloads = payload_ranges(store.memory(), maps.len(), entries);
    (store, maps, payloads)
}

fn check_searches(entries: u64) {
    let (store, maps, payloads) = fixture(entries);
    for (index, map) in maps.iter().enumerate() {
        for key in [0, (entries / 2) * 2, (entries - 1) * 2] {
            store.memory().begin();
            assert!(
                store
                    .read(OWNER, |read| map.contains_key(read, &key))
                    .unwrap()
            );
            assert_payload_reads(store.memory(), &payloads, None);

            store.memory().begin();
            assert_eq!(
                store.read(OWNER, |read| map.get(read, &key)).unwrap(),
                Some(value(index, key))
            );
            assert_payload_reads(store.memory(), &payloads, Some((index, key)));
        }
        // Misses between and after existing keys stop at index data alone.
        for key in [1, (entries / 2) * 2 + 1, entries * 2 + 1] {
            store.memory().begin();
            assert!(
                !store
                    .read(OWNER, |read| map.contains_key(read, &key))
                    .unwrap()
            );
            assert_payload_reads(store.memory(), &payloads, None);

            store.memory().begin();
            assert_eq!(store.read(OWNER, |read| map.get(read, &key)).unwrap(), None);
            assert_payload_reads(store.memory(), &payloads, None);
        }
    }
}

#[test]
fn compact_map_searches_read_only_the_selected_value() {
    check_searches(6);
}

#[test]
fn interleaved_tree_searches_read_only_the_selected_value() {
    check_searches(97);
}

#[test]
fn value_ranges_do_not_fetch_the_first_value_beyond_the_upper_bound() {
    let (store, maps, payloads) = fixture(33);
    for (index, map) in maps.iter().enumerate() {
        for (lower, upper) in [
            (Included(&1), Excluded(&2)),
            (Included(&1), Included(&1)),
            (Included(&40), Included(&20)),
        ] {
            store.memory().begin();
            assert!(
                store
                    .read(OWNER, |read| map.range(read, lower, upper, usize::MAX))
                    .unwrap()
                    .is_empty()
            );
            assert_payload_reads(store.memory(), &payloads, None);
        }

        store.memory().begin();
        assert_eq!(
            store
                .read(OWNER, |read| {
                    map.range(read, Included(&18), Included(&18), usize::MAX)
                })
                .unwrap(),
            vec![(18, value(index, 18))]
        );
        assert_payload_reads(store.memory(), &payloads, Some((index, 18)));
    }
}

#[test]
fn key_ranges_and_resumable_key_cursors_do_not_read_values() {
    let entries = 97;
    let (mut store, maps, payloads) = fixture(entries);
    for map in maps {
        store.memory().begin();
        assert_eq!(
            store
                .read(OWNER, |read| map.keys(
                    read,
                    Unbounded,
                    Unbounded,
                    usize::MAX
                ))
                .unwrap(),
            (0..entries).map(|n| n * 2).collect::<Vec<_>>()
        );
        assert_payload_reads(store.memory(), &payloads, None);

        store.memory().begin();
        assert_eq!(
            store
                .read(OWNER, |read| map.keys(
                    read,
                    Excluded(&18),
                    Included(&38),
                    5
                ))
                .unwrap(),
            vec![20, 22, 24, 26, 28]
        );
        assert_payload_reads(store.memory(), &payloads, None);

        store.memory().begin();
        let mut cursor = store
            .read(OWNER, |read| map.cursor(read, Included(&22)))
            .unwrap();
        assert_eq!(
            store.read(OWNER, |read| cursor.next_key(read)).unwrap(),
            Some(22)
        );
        assert_payload_reads(store.memory(), &payloads, None);

        // The cursor contains identities and encoded keys, not a storage borrow.
        store = Store::open(store.into_memory()).unwrap();
        store.memory().begin();
        let remaining = store
            .read(OWNER, |read| {
                let mut keys = Vec::new();
                while let Some(key) = cursor.next_key(read)? {
                    keys.push(key);
                }
                Ok(keys)
            })
            .unwrap();
        assert_eq!(remaining, (12..entries).map(|n| n * 2).collect::<Vec<_>>());
        assert_payload_reads(store.memory(), &payloads, None);
    }
}
