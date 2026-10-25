//! Access-path regressions: malformed nodes remain checked when decoding borrows
//! retained bytes, and copying backends request only the selected Blob index row.
use cdk_rsx_collections::{blob::Blob, cell::Cell, map::Map};
use cdk_rsx_store::{
    Error, HybridMemory, Memory, OwnerId, Result, Storage, Store, StoreRead, StoreWrite, VecMemory,
};
use std::{cell::RefCell, ops::Bound::Included, ops::Range};

const OWNER: OwnerId = OwnerId(124);

type Image = HybridMemory<VecMemory, VecMemory>;
fn fresh() -> Result<Store<Image>> {
    Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))
}

#[test]
fn map_borrowed_node_decoding_keeps_header_length_and_count_checks() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        let mut store = fresh()?;
        let map = store.write(OWNER, |tx| {
            tx.with_storage(storage, |tx| {
                let map = Map::<u64, u64>::new(tx)?;
                map.put(tx, 7, 70)?;
                Ok(map)
            })
        })?;
        let image = store.into_memory();
        // Corrupt the format's magic, kind, entry count, used length and entry
        // body independently. Raw Store writes are intentional fixture plumbing.
        // Fixed-key search rejects an inconsistent whole leaf extent before
        // parsing entries; the cursor detects the same missing body while
        // decoding its first entry. Keep each path's exact rejection checked.
        let patches: &[(u64, &[u8], &str, &str)] = &[
            (0, &[0, 0, 0, 0], "map node magic", "map node magic"),
            (4, &[2], "map node kind", "map node kind"),
            (5, &[255, 255], "map leaf count", "map leaf count"),
            (24, &[47, 0, 0, 0], "map node length", "map node length"),
            (
                24,
                &[255, 255, 255, 255],
                "map node length",
                "map node length",
            ),
            (
                24,
                &[48, 0, 0, 0],
                "map fixed leaf length",
                "truncated map node",
            ),
        ];
        for &(offset, bytes, search_error, cursor_error) in patches {
            let mut damaged = Store::open(image.clone())?;
            damaged.write(OWNER, |tx| {
                tx.write_block(map.id(), tx.meta(map.id())?.root.unwrap(), offset, bytes)
            })?;
            // Exercise both the search decoder and the owned-node decoder used
            // by cursors; each must reject before slicing malformed data.
            assert_eq!(
                damaged.read(OWNER, |read| map.get(read, &7)),
                Err(Error::Corrupt(search_error))
            );
            assert_eq!(
                damaged
                    .read(OWNER, |read| map.cursor(read, Included(&7)))
                    .err(),
                Some(Error::Corrupt(cursor_error))
            );
        }
        let mut damaged = Store::open(image)?;
        damaged.write(OWNER, |tx| {
            let short = tx.alloc(map.id(), 16)?;
            let mut meta = tx.meta(map.id())?;
            meta.root = Some(short);
            tx.set_meta(map.id(), meta)
        })?;
        assert_eq!(
            damaged.read(OWNER, |read| map.get(read, &7)),
            Err(Error::Corrupt("block allocation length"))
        );
    }
    Ok(())
}

#[test]
fn map_owned_cursor_and_reference_values_survive_both_storage_routes() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        let mut store = fresh()?;
        let child_storage = match storage {
            Storage::Retained => Storage::Stable,
            Storage::Stable => Storage::Retained,
        };
        let (map, child, replacement) = store.write(OWNER, |tx| {
            let child = tx.with_storage(child_storage, |tx| Cell::new(tx, 42u64))?;
            let replacement = tx.with_storage(child_storage, |tx| Cell::new(tx, 99u64))?;
            let map = tx.with_storage(storage, |tx| Map::<u64, Cell<u64>>::new(tx))?;
            for key in 0..80 {
                map.put(tx, key, child)?;
            }
            Ok((map, child, replacement))
        })?;
        let (snapshot, mut cursor) = store.read(OWNER, |read| {
            assert_eq!(read.inbound_refs(child.resource())?, 80);
            let snapshot = map.get(read, &65)?.unwrap();
            assert_eq!(snapshot.get(read)?, 42);
            Ok((snapshot, map.cursor(read, Included(&65))?))
        })?;
        assert_eq!(
            store.read(OWNER, |read| {
                let (key, value) = cursor.next(read)?.unwrap();
                Ok((key, value.get(read)?))
            })?,
            (65, 42)
        );
        store.write(OWNER, |tx| map.put(tx, 65, replacement))?;
        assert_eq!(
            store.read(OWNER, |read| cursor.next(read)).err(),
            Some(Error::StaleCursor)
        );
        let store = Store::open(store.into_memory())?;
        store.read(OWNER, |read| {
            assert_eq!(snapshot.get(read)?, 42);
            assert_eq!(read.inbound_refs(child.resource())?, 79);
            assert_eq!(read.inbound_refs(replacement.resource())?, 1);
            assert_eq!(map.get(read, &65)?.unwrap().get(read)?, 99);
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn blob_selected_index_read_checks_header_child_identity_and_block_length() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        let mut store = fresh()?;
        let blob = store.write(OWNER, |tx| {
            tx.with_storage(storage, |tx| Blob::from_bytes(tx, b"abc", 1))
        })?;
        let image = store.into_memory();
        // Blob radix rows are { offset: u64, incarnation: u64 } after the
        // 16-byte magic/height header. Damage the selected row only.
        let patches: &[(u64, &[u8], &str)] = &[
            (0, b"INVALID!", "blob index header"),
            (8, &[1, 0, 0, 0, 0, 0, 0, 0], "blob index header"),
            (24, &[0; 8], "blob index identity"),
            (16, &[0; 16], "missing blob chunk"),
        ];
        for &(offset, bytes, expected) in patches {
            let mut damaged = Store::open(image.clone())?;
            damaged.write(OWNER, |tx| {
                tx.write_block(
                    blob.resource_id(),
                    tx.meta(blob.resource_id())?.root.unwrap(),
                    offset,
                    bytes,
                )
            })?;
            assert_eq!(
                damaged.read(OWNER, |read| blob.read_range(read, 0, &mut [0; 1])),
                Err(Error::Corrupt(expected))
            );
            if offset >= 16 {
                // An unrelated row remains usable, while a malformed header
                // rejects every row in that index.
                let mut out = [0];
                damaged.read(OWNER, |read| blob.read_range(read, 2, &mut out))?;
                assert_eq!(&out, b"c");
            }
        }
        let mut damaged = Store::open(image)?;
        damaged.write(OWNER, |tx| {
            let short = tx.alloc(blob.resource_id(), 16)?;
            let mut meta = tx.meta(blob.resource_id())?;
            meta.root = Some(short);
            tx.set_meta(blob.resource_id(), meta)
        })?;
        assert_eq!(
            damaged.read(OWNER, |read| blob.read_range(read, 0, &mut [0; 1])),
            Err(Error::Corrupt("blob index size"))
        );
    }
    Ok(())
}

#[derive(Default)]
struct Trace {
    reads: Vec<Range<u64>>,
    lends: usize,
    copies: usize,
}
struct Backend {
    bytes: VecMemory,
    direct: bool,
    trace: RefCell<Trace>,
}
impl Backend {
    fn new(direct: bool) -> Self {
        Self {
            bytes: VecMemory::new(),
            direct,
            trace: RefCell::default(),
        }
    }
    fn reset(&self) {
        *self.trace.borrow_mut() = Trace::default();
    }
}
impl Memory for Backend {
    fn len(&self) -> u64 {
        self.bytes.len()
    }
    fn grow_to(&mut self, len: u64) -> Result<()> {
        self.bytes.grow_to(len)
    }
    fn read(&self, offset: u64, out: &mut [u8]) -> Result<()> {
        self.trace
            .borrow_mut()
            .reads
            .push(offset..offset + out.len() as u64);
        self.bytes.read(offset, out)
    }
    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {
        self.bytes.write(offset, bytes)
    }
    fn with_bytes<T>(
        &self,
        offset: u64,
        len: usize,
        scratch: &mut Vec<u8>,
        f: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        if self.direct {
            self.trace.borrow_mut().lends += 1;
            self.bytes.with_bytes(offset, len, scratch, f)
        } else {
            self.trace.borrow_mut().copies += 1;
            scratch.resize(len, 0);
            self.read(offset, scratch)?;
            f(scratch)
        }
    }
}

#[test]
fn map_search_uses_backend_lending_or_copying_without_reading_values() -> Result<()> {
    let mut store = Store::format(HybridMemory::new(Backend::new(true), Backend::new(false)))?;
    for storage in [Storage::Retained, Storage::Stable] {
        let map = store.write(OWNER, |tx| {
            tx.with_storage(storage, |tx| {
                let map = Map::<u64, u64>::new(tx)?;
                for key in 0..100 {
                    map.put(tx, key, key * 7)?;
                }
                Ok(map)
            })
        })?;
        let backend = match storage {
            Storage::Retained => store.memory().retained(),
            Storage::Stable => store.memory().stable(),
        };
        backend.reset();
        store.read(OWNER, |read| {
            assert!(map.contains_key(read, &75)?);
            assert!(!map.contains_key(read, &101)?);
            Ok(())
        })?;
        let trace = backend.trace.borrow();
        match storage {
            Storage::Retained => assert!(trace.lends > 0, "search must lend index bytes"),
            Storage::Stable => assert!(trace.copies > 0, "search must use the copying route"),
        }
    }
    Ok(())
}

#[test]
fn blob_height_two_ranges_preserve_contents_and_copy_only_selected_index_rows() -> Result<()> {
    let mut store = Store::format(HybridMemory::new(Backend::new(true), Backend::new(false)))?;
    // Cross radix-64^2 root growth and exercise a final partial payload chunk.
    let expected: Vec<u8> = (0..12_290).map(|n| (n * 73 % 251) as u8).collect();
    for storage in [Storage::Retained, Storage::Stable] {
        let blob = store.write(OWNER, |tx| {
            tx.with_storage(storage, |tx| Blob::from_bytes(tx, &expected, 3))
        })?;
        assert_eq!(store.read(OWNER, |read| blob.stats(read))?.index_height, 2);
        store = Store::open(store.into_memory())?;
        let backend = match storage {
            Storage::Retained => store.memory().retained(),
            Storage::Stable => store.memory().stable(),
        };
        let index_rows: Vec<Range<u64>> = backend
            .bytes
            .as_bytes()
            .windows(8)
            .enumerate()
            .filter_map(|(offset, bytes)| {
                (bytes == b"ICBIDX01").then_some((offset + 16) as u64..(offset + 1040) as u64)
            })
            .collect();
        assert!(!index_rows.is_empty());
        backend.reset();
        for offset in [
            0, 1, 190, 191, 192, 193, 12_285, 12_287, 12_288, 12_289, 12_290,
        ] {
            let mut out = [0xa5; 11];
            let n = store.read(OWNER, |read| blob.read_range(read, offset, &mut out))?;
            let start = offset as usize;
            assert_eq!(
                &out[..n],
                &expected[start..expected.len().min(start + out.len())]
            );
            assert!(out[n..].iter().all(|b| *b == 0xa5));
        }
        if storage == Storage::Stable {
            let trace = backend.trace.borrow();
            let mut row_reads = 0;
            for read in &trace.reads {
                for rows in &index_rows {
                    let overlap = read
                        .end
                        .min(rows.end)
                        .saturating_sub(read.start.max(rows.start));
                    if overlap != 0 {
                        row_reads += 1;
                        assert!(
                            overlap <= 16,
                            "index lookup copied unrelated rows: {read:?}"
                        );
                    }
                }
            }
            assert!(row_reads > 0);
        }
        let mut all = vec![0; expected.len()];
        assert_eq!(
            store.read(OWNER, |read| blob.read_range(read, 0, &mut all))?,
            expected.len()
        );
        assert_eq!(all, expected);
    }
    Ok(())
}

fn oversized_tree_node_rejects_before_decoding(spatial: bool) -> Result<()> {
    use cdk_rsx_collections::spatial::{RTree, Rect};

    for storage in [Storage::Retained, Storage::Stable] {
        let mut store = Store::format(HybridMemory::new(Backend::new(true), Backend::new(false)))?;
        let (map, tree) = store.write(OWNER, |tx| {
            tx.with_storage(storage, |tx| {
                let map = Map::<u64, u64>::new(tx)?;
                map.put(tx, 1, 2)?;
                let tree = RTree::create(tx)?;
                tree.insert(tx, Rect::point(1, 1), 2)?;
                for id in [map.id(), tree.id()] {
                    // The allocator accepts this size, but neither collection does.
                    // Corrupt only the root pointer to a valid owned allocation.
                    let oversized = tx.alloc(id, 65_537)?;
                    let mut meta = tx.meta(id)?;
                    meta.root = Some(oversized);
                    tx.set_meta(id, meta)?;
                }
                Ok((map, tree))
            })
        })?;
        let backend = match storage {
            Storage::Retained => store.memory().retained(),
            Storage::Stable => store.memory().stable(),
        };
        backend.reset();
        let error = if spatial {
            store
                .read(OWNER, |read| {
                    tree.search_page(read, Rect::point(1, 1), 1, 1, None)
                })
                .err()
        } else {
            store.read(OWNER, |read| map.get(read, &1)).err()
        };
        // The zero-filled payload would fail the collection's magic/header
        // decoder. Allocation admission must reject before that decoder runs.
        assert_eq!(error, Some(Error::Corrupt("block allocation length")));
        let trace = backend.trace.borrow();
        assert!(
            trace
                .reads
                .iter()
                .all(|range| range.end - range.start <= 4_032),
            "invalid tree allocation exceeded the bounded header/payload preflight"
        );
        match storage {
            Storage::Stable => {
                assert_eq!(trace.copies, 1, "one bounded private preflight is allowed");
                assert_eq!(trace.lends, 0);
            }
            Storage::Retained => {
                assert_eq!(trace.copies, 0);
                assert_eq!(trace.lends, 0, "invalid retained payload must not be lent");
            }
        }
    }
    Ok(())
}

#[test]
fn oversized_map_node_rejects_before_decoding() -> Result<()> {
    oversized_tree_node_rejects_before_decoding(false)
}

#[test]
fn oversized_rtree_node_rejects_before_decoding() -> Result<()> {
    oversized_tree_node_rejects_before_decoding(true)
}
