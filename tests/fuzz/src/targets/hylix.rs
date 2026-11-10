//! Actual Hylix Arena histories; the oracle owns initialized payload bytes only.
//!
//! Encoding: config byte (bits0..1: 1..4 cache slots, bits2..3: 512..4096-byte
//! segments, bit4: retain clean). Each following opcode is reduced modulo12.
//! Operands below are consumed even when there is no selected live handle.
//! All integers are little-endian; missing bytes are zero (see Input).
//! 0 allocate(tag:u8,raw:u16,fill:u8); 1 write(handle,at,len:u16,fill:u8);
//! 2 read(handle,at,len:u16); 3 copy(source,target,from,to,len:u16);
//! 4 resize(handle:u16,tag:u8,raw:u16,fill:u8); 5 free(handle:u16);
//! 6 stale(index:u16); 7 commit(mode:u8: bit0=reopen, bit1=read-only visit);
//! 8 root(handle:u16); 9 nested read_with(first,second,at,len:u16);
//! 10 bounds(handle:u16,kind:u8); 11 retire/reallocate(tag:u8,raw:u16,fill:u8).
//! Handle selectors use current Vec order, modulo its length. A size tag with
//! bit7 set uses raw modulo8194; otherwise it selects SIZES modulo its length.
//! Range operands select in-bounds starts/counts, including empty/end ranges.
use crate::{MAX_STEPS, input::Input};
use cdk_rsx_engine_hylix::{Arena, Block, Error, Storage, WorkingSetConfig};
use cdk_rsx_platform::memory::VecMemory;

const CONTRACT: [u8; 32] = [0x68; 32];
const MAX_BLOCKS: usize = 16;
const MAX_LEN: usize = 8193;
const MAX_STALE: usize = 32;
// Logical lengths on either side of power-of-two capacities (16-byte headers),
// segment crossings and the transition to a single-slot extent.
const SIZES: &[usize] = &[
    0, 1, 15, 16, 17, 31, 32, 47, 48, 49, 111, 112, 113, 239, 240, 241, 495, 496, 497, 1007, 1008,
    1009, 2031, 2032, 2033, 4079, 4080, 4081, 8175, 8176, 8177, 8192, 8193,
];

struct Live {
    block: Block,
    bytes: Vec<u8>,
}

fn size(input: &mut Input<'_>) -> usize {
    let tag = input.byte();
    let raw = input.word() as usize;
    if tag & 128 != 0 {
        raw % (MAX_LEN + 1)
    } else {
        SIZES[tag as usize % SIZES.len()]
    }
}

fn index(raw: u16, count: usize) -> Option<usize> {
    if count == 0 {
        None
    } else {
        Some(raw as usize % count)
    }
}

fn range(len: usize, at: u16, count: u16) -> (usize, usize) {
    let at = at as usize % (len + 1);
    (at, count as usize % (len - at + 1))
}

fn pattern(len: usize, seed: u8) -> Vec<u8> {
    (0..len)
        .map(|i| seed.wrapping_add((i as u8).wrapping_mul(17)))
        .collect()
}

fn retired(stale: &mut Vec<Block>, block: Block) {
    assert!(!block.is_null());
    if stale.len() == MAX_STALE {
        stale.remove(0);
    }
    stale.push(block);
}

fn new_identity(block: Block, live: &[Live], stale: &[Block]) {
    assert!(!block.is_null());
    assert_ne!(block.generation(), 0);
    assert!(live.iter().all(|row| row.block != block));
    for old in stale {
        if old.offset() == block.offset() {
            assert_ne!(old.generation(), block.generation());
        }
    }
}

fn check(arena: &Arena<VecMemory>, live: &[Live], root: Block, scratch: &mut Vec<u8>) {
    assert!(live.len() <= MAX_BLOCKS);
    assert_eq!(arena.root().unwrap(), root);
    for (i, row) in live.iter().enumerate() {
        assert_eq!(arena.len(row.block).unwrap(), row.bytes.len() as u64);
        scratch.resize(row.bytes.len(), 0);
        arena.read(row.block, 0, scratch).unwrap();
        assert_eq!(
            scratch.as_slice(),
            row.bytes.as_slice(),
            "live payload changed"
        );
        for other in &live[..i] {
            assert_ne!(row.block, other.block);
            assert!(
                row.block.offset() + row.bytes.len() as u64 <= other.block.offset()
                    || other.block.offset() + other.bytes.len() as u64 <= row.block.offset(),
                "live payload intervals overlap"
            );
        }
    }
    assert!(arena.high_water().unwrap() <= arena.capacity_bytes());
    assert!(arena.capacity_bytes().is_multiple_of(65_536));
    // Even without reclamation, 128 requests of <=16KiB extents plus descriptor
    // islands fit this generous bound. This is a harness resource limit.
    assert!(arena.capacity_bytes() <= 4 * 1024 * 1024);
}

fn stale_probe(arena: &mut Arena<VecMemory>, block: Block, live: &[Live]) {
    assert!(arena.len(block).is_err());
    let mut out = [0xa5];
    assert!(arena.read(block, 0, &mut out).is_err());
    assert_eq!(out, [0xa5]);
    assert!(arena.write(block, 0, &[0x5a]).is_err());
    assert!(arena.resize(block, 1).is_err());
    assert!(arena.deallocate(block).is_err());
    if let Some(row) = live.first() {
        assert!(arena.copy_bytes(block, 0, row.block, 0, 1).is_err());
        assert!(arena.copy_bytes(row.block, 0, block, 0, 1).is_err());
    }
}

pub fn run(data: &[u8]) {
    let mut input = Input::new(data);
    let config_byte = input.byte();
    let config = WorkingSetConfig {
        segment_bytes: 512 << ((config_byte >> 2) & 3),
        max_segments: 1 + (config_byte & 3) as usize,
        retain_clean: config_byte & 16 != 0,
    };
    let mut arena = Arena::format_with_config(VecMemory::new(), CONTRACT, config).unwrap();
    let mut live: Vec<Live> = Vec::new();
    let mut stale: Vec<Block> = Vec::new();
    let mut scratch = Vec::new();
    let mut root = Block::NULL;
    arena.frame_begin(true).unwrap();
    assert_eq!(arena.allocate(0).unwrap(), Block::NULL);
    assert_eq!(arena.len(Block::NULL).unwrap(), 0);
    arena.read(Block::NULL, 0, &mut []).unwrap();
    arena.write(Block::NULL, 0, &[]).unwrap();
    arena.copy_bytes(Block::NULL, 0, Block::NULL, 0, 0).unwrap();
    arena.deallocate(Block::NULL).unwrap();

    for step in 0..MAX_STEPS {
        let Some(op) = input.next() else { break };
        match op % 12 {
            0 => {
                let len = size(&mut input);
                let fill = input.byte();
                if live.len() < MAX_BLOCKS {
                    let block = arena.allocate(len as u64).unwrap();
                    if len == 0 {
                        assert_eq!(block, Block::NULL);
                    } else {
                        new_identity(block, &live, &stale);
                        let bytes = pattern(len, fill);
                        arena.write(block, 0, &bytes).unwrap();
                        live.push(Live { block, bytes });
                    }
                }
            }
            1 | 2 => {
                let handle = input.word();
                let at = input.word();
                let count = input.word();
                let fill = if op % 12 == 1 { input.byte() } else { 0 };
                if let Some(i) = index(handle, live.len()) {
                    let (at, count) = range(live[i].bytes.len(), at, count);
                    if op % 12 == 1 {
                        let bytes = pattern(count, fill);
                        arena.write(live[i].block, at as u64, &bytes).unwrap();
                        live[i].bytes[at..at + count].copy_from_slice(&bytes);
                    } else {
                        scratch.resize(count, 0);
                        arena.read(live[i].block, at as u64, &mut scratch).unwrap();
                        assert_eq!(scratch.as_slice(), &live[i].bytes[at..at + count]);
                    }
                }
            }
            3 => {
                let source = input.word();
                let target = input.word();
                let from = input.word();
                let to = input.word();
                let count = input.word();
                if let (Some(a), Some(b)) = (index(source, live.len()), index(target, live.len())) {
                    let from = from as usize % (live[a].bytes.len() + 1);
                    let to = to as usize % (live[b].bytes.len() + 1);
                    let count = count as usize
                        % ((live[a].bytes.len() - from).min(live[b].bytes.len() - to) + 1);
                    // Snapshot first: this oracle also covers both overlap directions.
                    let expected = live[a].bytes[from..from + count].to_vec();
                    arena
                        .copy_bytes(
                            live[a].block,
                            from as u64,
                            live[b].block,
                            to as u64,
                            count as u64,
                        )
                        .unwrap();
                    live[b].bytes[to..to + count].copy_from_slice(&expected);
                }
            }
            4 => {
                let handle = input.word();
                let len = size(&mut input);
                let fill = input.byte();
                if let Some(i) = index(handle, live.len()) {
                    let was_root = root == live[i].block;
                    if was_root {
                        arena.set_root(Block::NULL).unwrap();
                        root = Block::NULL;
                    }
                    let mut old = live.remove(i);
                    let block = arena.resize(old.block, len as u64).unwrap();
                    let kept = len.min(old.bytes.len());
                    scratch.resize(kept, 0);
                    arena.read(block, 0, &mut scratch).unwrap();
                    assert_eq!(
                        scratch.as_slice(),
                        &old.bytes[..kept],
                        "resize lost initialized prefix"
                    );
                    if block != old.block {
                        retired(&mut stale, old.block);
                    }
                    if len == 0 {
                        assert_eq!(block, Block::NULL);
                    } else {
                        new_identity(block, &live, &stale);
                        if len > old.bytes.len() {
                            let tail = pattern(len - old.bytes.len(), fill);
                            arena.write(block, old.bytes.len() as u64, &tail).unwrap();
                            old.bytes.extend_from_slice(&tail);
                        } else {
                            old.bytes.truncate(len);
                        }
                        live.insert(
                            i,
                            Live {
                                block,
                                bytes: old.bytes,
                            },
                        );
                        if was_root {
                            arena.set_root(block).unwrap();
                            root = block;
                        }
                    }
                }
            }
            5 => {
                let handle = input.word();
                if let Some(i) = index(handle, live.len()) {
                    let row = live.remove(i);
                    if root == row.block {
                        arena.set_root(Block::NULL).unwrap();
                        root = Block::NULL;
                    }
                    arena.deallocate(row.block).unwrap();
                    retired(&mut stale, row.block);
                }
            }
            6 => {
                let handle = input.word();
                if let Some(i) = index(handle, stale.len()) {
                    stale_probe(&mut arena, stale[i], &live);
                }
            }
            7 => {
                let mode = input.byte();
                arena.frame_finish().unwrap();
                if mode & 2 != 0 {
                    arena.frame_begin(false).unwrap();
                    check(&arena, &live, root, &mut scratch);
                    // Discard only a read-only frame; never simulate native rollback.
                    arena.frame_discard();
                }
                if mode & 1 != 0 {
                    arena = Arena::open_with_config(arena.into_memory(), CONTRACT, config).unwrap();
                }
                arena.frame_begin(true).unwrap();
            }
            8 => {
                let handle = input.word();
                root = index(handle, live.len()).map_or(Block::NULL, |i| live[i].block);
                arena.set_root(root).unwrap();
            }
            9 => {
                let first = input.word();
                let second = input.word();
                let at = input.word();
                let count = input.word();
                if let (Some(a), Some(b)) = (index(first, live.len()), index(second, live.len())) {
                    let (at, count) = range(live[a].bytes.len(), at, count);
                    let expected = &live[a].bytes[at..at + count];
                    let mut outer_calls = 0;
                    let mut inner_calls = 0;
                    arena
                        .read_with(live[a].block, at as u64, count, &mut |outer| {
                            outer_calls += 1;
                            assert_eq!(outer, expected);
                            arena.read_with(
                                live[b].block,
                                0,
                                live[b].bytes.len().min(64),
                                &mut |inner| {
                                    inner_calls += 1;
                                    assert_eq!(inner, &live[b].bytes[..inner.len()]);
                                    Ok(())
                                },
                            )?;
                            assert_eq!(outer, expected, "nested read changed a live byte view");
                            Ok(())
                        })
                        .unwrap();
                    assert_eq!((outer_calls, inner_calls), (1, 1));
                }
            }
            10 => {
                let handle = input.word();
                let kind = input.byte();
                if let Some(i) = index(handle, live.len()) {
                    let block = live[i].block;
                    let len = live[i].bytes.len() as u64;
                    let at = if kind & 1 == 0 { len } else { u64::MAX };
                    let mut out = [0xa5];
                    assert_eq!(arena.read(block, at, &mut out), Err(Error::Bounds));
                    assert_eq!(out, [0xa5]);
                    assert_eq!(arena.write(block, at, &[0x5a]), Err(Error::Bounds));
                    assert_eq!(arena.copy_bytes(block, at, block, 0, 1), Err(Error::Bounds));
                    assert_eq!(arena.copy_bytes(block, 0, block, at, 1), Err(Error::Bounds));
                }
            }
            11 => {
                let len = size(&mut input).max(1);
                let fill = input.byte();
                if live.len() < MAX_BLOCKS {
                    let first = arena.allocate(len as u64).unwrap();
                    new_identity(first, &live, &stale);
                    let bytes = pattern(len, fill);
                    arena.write(first, 0, &bytes).unwrap();
                    live.push(Live {
                        block: first,
                        bytes,
                    });
                    check(&arena, &live, root, &mut scratch);
                    live.pop().unwrap();
                    arena.deallocate(first).unwrap();
                    retired(&mut stale, first);
                    stale_probe(&mut arena, first, &live);
                    let block = arena.allocate(len as u64).unwrap();
                    new_identity(block, &live, &stale);
                    let bytes = pattern(len, fill ^ 0xa5);
                    arena.write(block, 0, &bytes).unwrap();
                    live.push(Live { block, bytes });
                }
            }
            _ => unreachable!(),
        }
        check(&arena, &live, root, &mut scratch);
        if !stale.is_empty() {
            assert!(arena.len(stale[step % stale.len()]).is_err());
        }
    }

    arena.set_root(Block::NULL).unwrap();
    while let Some(row) = live.pop() {
        arena.deallocate(row.block).unwrap();
        retired(&mut stale, row.block);
        check(&arena, &live, Block::NULL, &mut scratch);
    }
    arena.frame_finish().unwrap();
    let mut reopened = Arena::open_with_config(arena.into_memory(), CONTRACT, config).unwrap();
    assert_eq!(reopened.root().unwrap(), Block::NULL);
    for block in stale {
        stale_probe(&mut reopened, block, &[]);
    }
    drop(reopened.into_memory());
}
