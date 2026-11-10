//! Independent byte-vector model shared by the two actual Minima clients.
//! Public Arena currently acquires exactly ceil(nodes/16) whole blocks. This
//! is intentionally an implementation-policy oracle, stronger than Storage's
//! general "at least" extension contract. Every newly admitted block must be zero.
use cdk_rsx_engine_minima::{BLOCK_BYTES, Collection, Error, NODE_BYTES, NODES_PER_BLOCK, Storage};

pub const PAGE: usize = BLOCK_BYTES as usize;
pub const NODES: &[u64] = &[0, 1, 15, 16, 17, 31, 32, 239, 240, 255, 256, 257, 271, 272];
pub struct Owned {
    pub collection: Collection,
    pub bytes: Vec<u8>,
}
pub fn selected(raw: u16, len: usize) -> Option<usize> {
    (len != 0).then(|| raw as usize % len)
}
pub fn pattern(len: usize, fill: u8) -> Vec<u8> {
    (0..len)
        .map(|i| {
            fill.wrapping_add((i as u8).wrapping_mul(29))
                .wrapping_add((i >> 8) as u8)
        })
        .collect()
}
pub fn block_count(nodes: u64) -> usize {
    nodes.div_ceil(NODES_PER_BLOCK) as usize
}
pub fn owned_blocks(rows: &[Owned]) -> usize {
    rows.iter().map(|r| r.bytes.len() / PAGE).sum()
}
pub fn create(storage: &mut dyn Storage) -> Owned {
    Owned {
        collection: Collection::new(storage).unwrap(),
        bytes: Vec::new(),
    }
}
pub fn grow(row: &mut Owned, storage: &mut dyn Storage, nodes: u64, fill: u8) {
    let old = row.bytes.len();
    let target = (block_count(nodes) * PAGE).max(old);
    row.collection.ensure_nodes(storage, nodes).unwrap();
    assert_eq!(row.collection.block_count() * PAGE, target);
    if target > old {
        let mut fresh = vec![0xa5; target - old];
        row.collection
            .read_at(storage, old as u64, &mut fresh)
            .unwrap();
        assert!(
            fresh.iter().all(|&v| v == 0),
            "fresh/reused Minima block is not zero"
        );
        let fresh = pattern(target - old, fill);
        row.collection
            .write_at(storage, old as u64, &fresh)
            .unwrap();
        row.bytes.extend(fresh);
    }
}
pub fn truncate(row: &mut Owned, storage: &mut dyn Storage, nodes: u64) {
    let target = block_count(nodes) * PAGE;
    let result = row.collection.truncate_nodes(storage, nodes);
    if target > row.bytes.len() {
        assert_eq!(result, Err(Error::Bounds));
    } else {
        result.unwrap();
        row.bytes.truncate(target);
    }
}
pub fn check(storage: &dyn Storage, rows: &[Owned]) {
    let mut scratch = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        row.collection.validate(storage).unwrap();
        storage.validate(row.collection.identity()).unwrap();
        assert_eq!(row.collection.block_count() * PAGE, row.bytes.len());
        assert_eq!(
            row.collection.node_capacity(),
            row.bytes.len() as u64 / NODE_BYTES as u64
        );
        for other in &rows[..i] {
            assert_ne!(row.collection.identity(), other.collection.identity());
        }
        scratch.resize(row.bytes.len(), 0);
        row.collection.read_at(storage, 0, &mut scratch).unwrap();
        assert_eq!(scratch, row.bytes, "unrelated collection payload changed");
    }
}
pub fn window(len: usize, tag: u8, raw: u16, count: u8) -> (u64, usize, bool) {
    let at = match tag % 8 {
        0 => 0,
        1 => len as u64,
        2 => len.saturating_sub(1) as u64,
        3 => PAGE.saturating_sub(3) as u64,
        4 => NODE_BYTES.saturating_sub(3) as u64,
        5 => len as u64 + 1,
        6 => u64::MAX,
        _ => raw as u64 % (len as u64 + 1),
    };
    let count = count as usize % 129;
    let valid = at
        .checked_add(count as u64)
        .is_some_and(|end| end <= len as u64);
    (at, count, valid)
}
pub fn window_op(
    row: &mut Owned,
    storage: &mut dyn Storage,
    tag: u8,
    raw: u16,
    count: u8,
    fill: u8,
    write: bool,
) {
    let (at, count, valid) = window(row.bytes.len(), tag, raw, count);
    if write {
        let bytes = pattern(count, fill);
        let result = row.collection.write_at(storage, at, &bytes);
        if valid {
            result.unwrap();
            row.bytes[at as usize..at as usize + count].copy_from_slice(&bytes);
        } else {
            assert_eq!(result, Err(Error::Bounds));
        }
    } else {
        let mut scratch = vec![0xa5; count];
        let result = row.collection.read_at(storage, at, &mut scratch);
        if valid {
            result.unwrap();
            assert_eq!(scratch, row.bytes[at as usize..at as usize + count]);
        } else {
            assert_eq!(result, Err(Error::Bounds));
            assert!(scratch.iter().all(|&b| b == 0xa5));
        }
    }
}
