//! Cursor payload windows must amortize copying without broadening authority or
//! fetching payloads for key-only traversal. These are requested-byte contracts,
//! not claims about IC physical-page faults.
use cdk_rsx_collections::cell::Cell as PersistentCell;
use cdk_rsx_collections::map::Map;
use cdk_rsx_store::codec::BoundedBytes;
use cdk_rsx_store::{
    BlockId, Codec, Error, Memory, OwnerId, Result, Store, StoreRead, StoreWrite, VecMemory,
};
use std::cell::{Cell, RefCell};
use std::ops::{Bound::Unbounded, Range};

const OWNER: OwnerId = OwnerId(731);
const TAG: &[u8; 16] = b"cursor-payload!!";
type Value = BoundedBytes<4096>;

struct TracingMemory {
    inner: VecMemory,
    direct: bool,
    enabled: Cell<bool>,
    reads: RefCell<Vec<Range<u64>>>,
}

impl TracingMemory {
    fn new(direct: bool) -> Self {
        Self {
            inner: VecMemory::new(),
            direct,
            enabled: Cell::new(false),
            reads: RefCell::new(Vec::new()),
        }
    }

    fn begin(&self) {
        self.reads.borrow_mut().clear();
        self.enabled.set(true);
    }

    fn record(&self, offset: u64, len: usize) {
        if self.enabled.get() && len != 0 {
            self.reads.borrow_mut().push(offset..offset + len as u64);
        }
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

    fn grow_to(&mut self, len: u64) -> Result<()> {
        self.inner.grow_to(len)
    }

    fn read(&self, offset: u64, out: &mut [u8]) -> Result<()> {
        self.record(offset, out.len());
        self.inner.read(offset, out)
    }

    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {
        self.inner.write(offset, bytes)
    }

    fn with_bytes<T>(
        &self,
        offset: u64,
        len: usize,
        scratch: &mut Vec<u8>,
        f: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        if self.direct {
            self.record(offset, len);
            let start = usize::try_from(offset).map_err(|_| Error::Bounds)?;
            let end = start.checked_add(len).ok_or(Error::Bounds)?;
            f(self.inner.as_bytes().get(start..end).ok_or(Error::Bounds)?)
        } else {
            scratch.resize(len, 0);
            self.read(offset, scratch)?;
            f(scratch)
        }
    }
}

fn value(key: u64, len: usize) -> Value {
    let mut bytes = Vec::with_capacity(len);
    bytes.extend_from_slice(TAG);
    bytes.extend_from_slice(&key.to_le_bytes());
    bytes.extend_from_slice(&(len as u64).to_le_bytes());
    let mut state = key ^ 0x9e37_79b9_7f4a_7c15;
    while bytes.len() < len {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        bytes.push(state as u8);
    }
    Value::new(bytes).unwrap()
}

fn fixture(
    direct: bool,
    entries: u64,
    size: impl Fn(u64) -> usize,
) -> (Store<TracingMemory>, Map<u64, Value>) {
    let mut store = Store::format(TracingMemory::new(direct)).unwrap();
    let map = store.write(OWNER, |tx| Map::new(tx)).unwrap();
    // Insertion order differs from traversal order; 97 entries also require
    // following multiple leaf links.
    store
        .write(OWNER, |tx| {
            for key in (0..entries).rev() {
                map.put(tx, key, value(key, size(key)))?;
            }
            Ok(())
        })
        .unwrap();
    (Store::open(store.into_memory()).unwrap(), map)
}

fn payload_ranges(memory: &TracingMemory) -> Vec<(u64, Range<u64>)> {
    let bytes = memory.inner.as_bytes();
    let mut found = Vec::new();
    for (offset, window) in bytes.windows(TAG.len()).enumerate() {
        if window != TAG {
            continue;
        }
        let Some(identity) = bytes.get(offset + 16..offset + 32) else {
            continue;
        };
        let key = u64::from_le_bytes(identity[..8].try_into().unwrap());
        let len = u64::from_le_bytes(identity[8..].try_into().unwrap()) as usize;
        if !(32..=4096).contains(&len) {
            continue;
        }
        if bytes.get(offset..offset + len) == Some(value(key, len).as_slice()) {
            found.push((key, offset as u64..(offset + len) as u64));
        }
    }
    assert!(!found.is_empty(), "fixture must expose its tagged payloads");
    found
}

fn overlaps(a: &Range<u64>, b: &Range<u64>) -> bool {
    a.start < b.end && b.start < a.end
}

fn payload_reads<'a>(
    reads: &'a [Range<u64>],
    payloads: &[(u64, Range<u64>)],
) -> Vec<&'a Range<u64>> {
    reads
        .iter()
        .filter(|read| payloads.iter().any(|(_, payload)| overlaps(read, payload)))
        .collect()
}

#[test]
fn key_cursor_crosses_leaves_without_fetching_any_payload() {
    for direct in [false, true] {
        let (store, map) = fixture(direct, 97, |key| 48 + key as usize % 311);
        let payloads = payload_ranges(store.memory());
        store.memory().begin();
        store
            .read(OWNER, |read| {
                let mut cursor = map.cursor(read, Unbounded)?;
                for key in 0..97 {
                    assert_eq!(cursor.next_key(read)?, Some(key));
                }
                assert_eq!(cursor.next_key(read)?, None);
                Ok(())
            })
            .unwrap();
        let reads = store.memory().end();
        assert!(!reads.is_empty());
        assert!(payload_reads(&reads, &payloads).is_empty());
    }
}

#[test]
fn value_cursor_reuses_bounded_windows_across_small_values_and_leaf_boundaries() {
    for direct in [false, true] {
        let size = |key| 48 + key as usize % 311;
        let (store, map) = fixture(direct, 97, size);
        let payloads = payload_ranges(store.memory());
        store.memory().begin();
        store
            .read(OWNER, |read| {
                let mut cursor = map.cursor(read, Unbounded)?;
                for key in 0..97 {
                    assert_eq!(cursor.next(read)?, Some((key, value(key, size(key)))));
                }
                assert_eq!(cursor.next(read)?, None);
                Ok(())
            })
            .unwrap();
        let reads = store.memory().end();
        let payload_reads = payload_reads(&reads, &payloads);
        assert!(!payload_reads.is_empty());
        assert!(
            payload_reads.len() < 97 / 2,
            "cursor should amortize payload requests; got {} for 97 values",
            payload_reads.len()
        );
        assert!(
            payload_reads
                .iter()
                .all(|read| read.end - read.start <= 4096)
        );
    }
}

#[test]
fn a_maximum_size_value_does_not_fetch_its_neighbors_or_an_entire_leaf_slab() {
    for direct in [false, true] {
        let (store, map) = fixture(direct, 40, |_| 4096);
        let payloads = payload_ranges(store.memory());
        store.memory().begin();
        store
            .read(OWNER, |read| {
                let mut cursor = map.cursor(read, Unbounded)?;
                assert_eq!(cursor.next(read)?, Some((0, value(0, 4096))));
                Ok(())
            })
            .unwrap();
        let reads = store.memory().end();
        let selected = payload_reads(&reads, &payloads);
        assert_eq!(selected.len(), 1);
        assert_eq!(selected[0].end - selected[0].start, 4096);
        for (key, payload) in &payloads {
            if reads.iter().any(|read| overlaps(read, payload)) {
                assert_eq!(*key, 0, "single cursor step fetched another value");
            }
        }
    }
}

#[test]
fn interleaved_key_and_value_steps_preserve_cursor_position_across_leaves() {
    for direct in [false, true] {
        let size = |key| 48 + key as usize % 311;
        let (store, map) = fixture(direct, 97, size);
        store
            .read(OWNER, |read| {
                let mut cursor = map.cursor(read, Unbounded)?;
                for key in 0..97 {
                    if key % 3 == 0 {
                        assert_eq!(cursor.next_key(read)?, Some(key));
                    } else {
                        assert_eq!(cursor.next(read)?, Some((key, value(key, size(key)))));
                    }
                }
                assert_eq!(cursor.next_key(read)?, None);
                assert_eq!(cursor.next(read)?, None);
                Ok(())
            })
            .unwrap();
    }
}

#[test]
fn maximum_reference_values_keep_windows_bounded_and_keys_skip_values_and_ledgers() {
    for direct in [false, true] {
        let mut store = Store::format(TracingMemory::new(direct)).unwrap();
        let (map, cell) = store
            .write(OWNER, |write| {
                let cell = PersistentCell::new(write, 42u64)?;
                let map = Map::<u64, [PersistentCell<u64>; 128]>::new(write)?;
                for key in 0..3 {
                    map.put(write, key, [cell; 128])?;
                }
                Ok((map, cell))
            })
            .unwrap();
        let mut identity = Vec::new();
        cell.encode(&mut identity).unwrap();
        assert_eq!(identity.len() * 128, 4096);
        // A reference identity appears in its value and its reference ledger.
        // Neither is part of the searchable key index.
        let payloads = store
            .memory()
            .inner
            .as_bytes()
            .windows(identity.len())
            .enumerate()
            .filter_map(|(offset, bytes)| {
                (bytes == identity).then_some((0, offset as u64..(offset + identity.len()) as u64))
            })
            .collect::<Vec<_>>();
        assert!(!payloads.is_empty());

        store.memory().begin();
        store
            .read(OWNER, |read| {
                let mut cursor = map.cursor(read, Unbounded)?;
                for key in 0..3 {
                    assert_eq!(cursor.next_key(read)?, Some(key));
                }
                Ok(())
            })
            .unwrap();
        assert!(payload_reads(&store.memory().end(), &payloads).is_empty());

        store.memory().begin();
        store
            .read(OWNER, |read| {
                let mut cursor = map.cursor(read, Unbounded)?;
                for key in 0..3 {
                    assert_eq!(cursor.next(read)?, Some((key, [cell; 128])));
                }
                Ok(())
            })
            .unwrap();
        let reads = store.memory().end();
        let payload_reads = payload_reads(&reads, &payloads);
        assert!(!payload_reads.is_empty());
        assert!(
            payload_reads
                .iter()
                .all(|read| read.end - read.start <= 4096)
        );
        assert_eq!(store.read(OWNER, |read| cell.get(read)).unwrap(), 42);
    }
}

#[test]
fn cached_window_does_not_bypass_owner_store_revision_or_retirement_checks() {
    for direct in [false, true] {
        let (mut store, map) = fixture(direct, 40, |_| 64);
        let mut cursor = store
            .read(OWNER, |read| map.cursor(read, Unbounded))
            .unwrap();
        assert_eq!(
            store.read(OWNER, |read| cursor.next(read)).unwrap(),
            Some((0, value(0, 64)))
        );
        assert_eq!(
            store.read(OwnerId(OWNER.0 + 1), |read| cursor.next(read)),
            Err(Error::WrongOwner)
        );
        let other = Store::format(TracingMemory::new(direct)).unwrap();
        assert_eq!(
            other.read(OWNER, |read| cursor.next(read)),
            Err(Error::WrongStore)
        );
        // Authority failures did not consume the next cached value.
        assert_eq!(
            store.read(OWNER, |read| cursor.next(read)).unwrap(),
            Some((1, value(1, 64)))
        );
        store
            .write(OWNER, |write| {
                let unrelated = Map::<u64, u64>::new(write)?;
                unrelated.put(write, 1, 99)
            })
            .unwrap();
        assert_eq!(
            store.read(OWNER, |read| cursor.next_key(read)).unwrap(),
            Some(2)
        );
        store.write(OWNER, |write| map.remove(write, &3)).unwrap();
        assert_eq!(
            store.read(OWNER, |read| cursor.next(read)),
            Err(Error::StaleCursor)
        );
        assert_eq!(
            store.read(OWNER, |read| cursor.next_key(read)),
            Err(Error::StaleCursor)
        );

        let mut fresh = store
            .read(OWNER, |read| map.cursor(read, Unbounded))
            .unwrap();
        store.read(OWNER, |read| fresh.next(read)).unwrap();
        store
            .write(OWNER, |write| map.put(write, 1, value(1, 128)))
            .unwrap();
        assert_eq!(
            store.read(OWNER, |read| fresh.next(read)),
            Err(Error::StaleCursor)
        );

        let mut retired = store
            .read(OWNER, |read| map.cursor(read, Unbounded))
            .unwrap();
        store.read(OWNER, |read| retired.next(read)).unwrap();
        store.write(OWNER, |write| write.retire(map.id())).unwrap();
        assert_eq!(
            store.read(OWNER, |read| retired.next(read)),
            Err(Error::Retired)
        );
        assert_eq!(
            store.read(OWNER, |read| retired.next_key(read)),
            Err(Error::Retired)
        );
    }
}

#[test]
fn malformed_next_leaf_cannot_publish_partial_entries_after_a_failed_decode() {
    for direct in [false, true] {
        let (mut store, map) = fixture(direct, 40, |_| 64);
        // Deliberately corrupt the second key of the second leaf. This one
        // robustness fixture understands the current index format: a 48-byte
        // header, 16-byte links with low-bit extent/pool tags, and 20-byte u64 entries. The
        // corruption occurs after one valid entry has been decoded.
        let block = |bytes: &[u8]| BlockId {
            offset: u64::from_le_bytes(bytes[..8].try_into().unwrap()),
            incarnation: u64::from_le_bytes(bytes[8..16].try_into().unwrap()),
        };
        let first_count = store
            .write(OWNER, |write| {
                let root = write.meta(map.id())?.root.unwrap();
                let mut root_header = [0; 64];
                write.read_block(map.id(), root, 0, &mut root_header)?;
                assert_eq!(root_header[4], 1, "fixture must have a branch root");
                let mut first = block(&root_header[48..64]);
                assert_eq!(first.offset & 4, 0, "leftmost leaf stays ordinary");
                first.offset &= !7;
                let mut first_header = [0; 48];
                write.read_block(map.id(), first, 0, &mut first_header)?;
                assert_eq!(first_header[4], 0);
                let count = u16::from_le_bytes(first_header[5..7].try_into().unwrap());
                let second = block(&first_header[8..24]);
                assert_ne!(second.offset, 0);
                let mut second_bytes = [0; 88];
                assert_ne!(second.offset & 4, 0, "right leaf uses the private pool");
                let address = second.offset & !7;
                // SAFETY: this controlled fixture found the current live right
                // leaf from the admitted root. Its compiled extent is 688 bytes.
                unsafe {
                    write.read_private_block(map.id(), address, 0, &mut second_bytes)?;
                }
                assert_eq!(second_bytes[4], 0);
                assert!(u16::from_le_bytes(second_bytes[5..7].try_into().unwrap()) >= 2);
                assert_eq!(
                    u16::from_le_bytes(second_bytes[48..50].try_into().unwrap()),
                    8
                );
                assert_eq!(
                    u16::from_le_bytes(second_bytes[68..70].try_into().unwrap()),
                    8
                );
                // Deliberately alter a valid private payload to test its decoder.
                unsafe {
                    write.write_private_blocks(
                        map.id(),
                        &[cdk_rsx_store::storage::PrivateWrite {
                            address,
                            offset: 80,
                            data: &second_bytes[60..68],
                        }],
                        None,
                    )?;
                }
                Ok(count)
            })
            .unwrap();

        store
            .read(OWNER, |read| {
                let mut cursor = map.cursor(read, Unbounded)?;
                for key in 0..u64::from(first_count) {
                    assert_eq!(cursor.next(read)?, Some((key, value(key, 64))));
                }
                let expected = Err(Error::Corrupt("map leaf order"));
                assert_eq!(cursor.next(read), expected);
                assert_eq!(cursor.next(read), expected);
                assert_eq!(cursor.next_key(read), Err(Error::Corrupt("map leaf order")));
                Ok(())
            })
            .unwrap();
    }
}
