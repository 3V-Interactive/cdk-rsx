//! Actual Minima collection/detached ownership and physical reuse histories.
//!
//! Opcodes modulo12, fixed operands even when selection is empty:
//! 0 new collection; 1 grow(handle:u16,nodes-tag,fill:u8); 2 truncate(handle:u16,nodes-tag);
//! 3/4 write/read(handle:u16,window-tag,at:u16,count:u8,fill:u8);
//! 5 drop collection(handle:u16,mode:u8: bit0=explicit retire);
//! 6 detached allocate(owner:u16,fill:u8); 7 detached drop(handle:u16);
//! 8 detached window(handle:u16,window-tag,at:u16,count:u8,fill:u8);
//! 9 reopen same physical image with retained Root; 10 foreign-root(handle:u16);
//! 11 node(handle:u16,node:u16,fill:u8,mode:u8: bit0=write).
//! Node tags select the shared NODES boundary list; owner/block identities are
//! obtained only from actual allocations. A detached Block can outlive its
//! Collection: safe access must then refuse, while its physical slot stays held.
use crate::{MAX_STEPS, input::Input};
use cdk_rsx_engine_minima::{
    Arena, Block, CollectionId, Error, NODE_BYTES, NodeBuffer, Storage, Workspace,
};
use cdk_rsx_platform::memory::VecMemory;
#[path = "minima_support.rs"]
mod support;
use support::{NODES, Owned, PAGE, selected};

const BUDGET: usize = 24;
struct Detached {
    block: Block,
    owner: CollectionId,
    bytes: Vec<u8>,
}
fn owner_live(rows: &[Owned], owner: CollectionId) -> bool {
    rows.iter().any(|r| r.collection.identity() == owner)
}
fn check(arena: &Arena<VecMemory>, rows: &[Owned], detached: &[Detached], stale: &[CollectionId]) {
    support::check(arena, rows);
    assert_eq!(
        arena.root().allocated_blocks(),
        (support::owned_blocks(rows) + detached.len()) as u64
    );
    let mut scratch = vec![0; PAGE];
    for (i, row) in detached.iter().enumerate() {
        assert!(row.block.offset().is_multiple_of(PAGE as u64));
        assert_ne!(row.block.generation(), 0);
        for other in &detached[..i] {
            assert_ne!(row.block.offset(), other.block.offset());
        }
        if owner_live(rows, row.owner) {
            arena.read(row.block.borrow(), 0, &mut scratch).unwrap();
            assert_eq!(scratch, row.bytes, "detached survivor bytes changed");
        } else {
            let mut out = [0xa5; 7];
            assert!(arena.read(row.block.borrow(), 0, &mut out).is_err());
            assert_eq!(out, [0xa5; 7]);
        }
    }
    for &id in stale {
        assert!(arena.validate(id).is_err(), "retired owner revived");
    }
}

pub fn run(data: &[u8]) {
    let mut input = Input::new(data);
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let root = arena.root();
    let mut foreign = Arena::format(VecMemory::new()).unwrap();
    let mut rows: Vec<Owned> = Vec::new();
    let mut detached: Vec<Detached> = Vec::new();
    let mut stale = Vec::new();
    let mut prior_physical: Vec<(u64, u64)> = Vec::new();
    for _ in 0..MAX_STEPS {
        let Some(op) = input.next() else { break };
        match op % 12 {
            0 => {
                if rows.len() < 4 {
                    rows.push(support::create(&mut arena));
                }
            }
            1 | 2 => {
                let handle = input.word();
                let nodes = NODES[input.byte() as usize % NODES.len()];
                let fill = if op % 12 == 1 { input.byte() } else { 0 };
                if let Some(i) = selected(handle, rows.len()) {
                    if op % 12 == 2 {
                        support::truncate(&mut rows[i], &mut arena, nodes);
                    } else {
                        let additional =
                            support::block_count(nodes).saturating_sub(rows[i].bytes.len() / PAGE);
                        if support::owned_blocks(&rows) + detached.len() + additional <= BUDGET {
                            support::grow(&mut rows[i], &mut arena, nodes, fill);
                        }
                    }
                }
            }
            3 | 4 => {
                let handle = input.word();
                let tag = input.byte();
                let at = input.word();
                let count = input.byte();
                let fill = input.byte();
                if let Some(i) = selected(handle, rows.len()) {
                    support::window_op(
                        &mut rows[i],
                        &mut arena,
                        tag,
                        at,
                        count,
                        fill,
                        op % 12 == 3,
                    );
                }
            }
            5 => {
                let handle = input.word();
                let mode = input.byte();
                if let Some(i) = selected(handle, rows.len()) {
                    let row = rows.remove(i);
                    stale.push(row.collection.identity());
                    if mode & 1 != 0 {
                        row.collection.retire(&mut arena).unwrap();
                    } else {
                        drop(row);
                    }
                }
            }
            6 => {
                let handle = input.word();
                let fill = input.byte();
                if detached.len() < 4 && support::owned_blocks(&rows) + detached.len() < BUDGET {
                    if let Some(i) = selected(handle, rows.len()) {
                        let owner = rows[i].collection.identity();
                        let block = arena.allocate(owner).unwrap();
                        for &(offset, generation) in &prior_physical {
                            if offset == block.offset() {
                                assert!(block.generation() > generation);
                            }
                        }
                        prior_physical.push((block.offset(), block.generation()));
                        let mut bytes = vec![0xa5; PAGE];
                        arena.read(block.borrow(), 0, &mut bytes).unwrap();
                        assert!(bytes.iter().all(|&v| v == 0));
                        let bytes = support::pattern(PAGE, fill);
                        arena.write(block.borrow(), 0, &bytes).unwrap();
                        detached.push(Detached {
                            block,
                            owner,
                            bytes,
                        });
                    }
                }
            }
            7 => {
                let handle = input.word();
                if let Some(i) = selected(handle, detached.len()) {
                    drop(detached.remove(i));
                }
            }
            8 => {
                let handle = input.word();
                let tag = input.byte();
                let raw = input.word();
                let count = input.byte();
                let fill = input.byte();
                if let Some(i) = selected(handle, detached.len()) {
                    let row = &mut detached[i];
                    let (at, count, valid) = support::window(PAGE, tag, raw, count);
                    let bytes = support::pattern(count, fill);
                    let mut out = vec![0xa5; count];
                    let read = arena.read(row.block.borrow(), at, &mut out);
                    let write = arena.write(row.block.borrow(), at, &bytes);
                    if owner_live(&rows, row.owner) && valid {
                        read.unwrap();
                        assert_eq!(out, row.bytes[at as usize..at as usize + count]);
                        write.unwrap();
                        row.bytes[at as usize..at as usize + count].copy_from_slice(&bytes);
                    } else {
                        assert!(read.is_err());
                        assert!(write.is_err());
                        assert!(out.iter().all(|&b| b == 0xa5));
                    }
                }
            }
            9 => {
                let memory = arena.into_memory().unwrap();
                arena = Arena::open(memory, root.clone()).unwrap();
            }
            10 => {
                let handle = input.word();
                if let Some(i) = selected(handle, rows.len()) {
                    let row = &mut rows[i];
                    assert!(row.collection.validate(&foreign).is_err());
                    assert!(row.collection.ensure_nodes(&mut foreign, 0).is_err());
                    let mut out = [0xa5; 1];
                    assert!(row.collection.read_at(&foreign, 0, &mut out).is_err());
                    assert_eq!(out, [0xa5]);
                    assert!(row.collection.write_at(&mut foreign, 0, &[99]).is_err());
                    assert!(foreign.allocate(row.collection.identity()).is_err());
                }
            }
            _ => {
                let handle = input.word();
                let raw = input.word();
                let fill = input.byte();
                let mode = input.byte();
                if let Some(i) = selected(handle, rows.len()) {
                    let row = &mut rows[i];
                    let nodes = row.bytes.len() / NODE_BYTES;
                    let node = raw as usize % (nodes + 1);
                    let bytes: [u8; NODE_BYTES] =
                        support::pattern(NODE_BYTES, fill).try_into().unwrap();
                    if mode & 1 != 0 {
                        let result = row.collection.write_node(&mut arena, node as u64, &bytes);
                        if node < nodes {
                            result.unwrap();
                            row.bytes[node * NODE_BYTES..(node + 1) * NODE_BYTES]
                                .copy_from_slice(&bytes);
                        } else {
                            assert_eq!(result, Err(Error::Bounds));
                        }
                    } else {
                        let mut buffer = NodeBuffer::new();
                        let mut workspace = Workspace::borrowed(&mut buffer);
                        let result = row
                            .collection
                            .read_node(&arena, node as u64, &mut workspace);
                        if node < nodes {
                            assert_eq!(
                                result.unwrap().as_slice(),
                                &row.bytes[node * NODE_BYTES..(node + 1) * NODE_BYTES]
                            );
                        } else {
                            assert!(matches!(result, Err(Error::Bounds)));
                        }
                    }
                }
            }
        }
        check(&arena, &rows, &detached, &stale);
    }
    while !detached.is_empty() {
        drop(detached.pop());
        check(&arena, &rows, &detached, &stale);
    }
    while let Some(row) = rows.pop() {
        stale.push(row.collection.identity());
        drop(row);
        check(&arena, &rows, &detached, &stale);
    }
    assert_eq!(root.allocated_blocks(), 0);
    assert_eq!(foreign.root().allocated_blocks(), 0);
    drop(arena.into_memory().unwrap());
}
