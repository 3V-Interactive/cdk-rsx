//! Actual Minima collections and Hylix Arena share one physical VecMemory.
//!
//! Initial config byte selects 1..4 segments and 512..4096-byte segments.
//! Opcodes modulo12, operands consumed even without a selected object:
//! 0 new collection; 1 grow(collection:u16,nodes-tag,fill:u8);
//! 2 truncate(collection:u16,nodes-tag); 3 drop collection(collection:u16);
//! 4 collection write(collection:u16,window-tag,at:u16,count:u8,fill:u8);
//! 5 Hylix allocate(size-tag,fill:u8); 6 Hylix resize(handle:u16,size-tag,fill:u8);
//! 7 Hylix free(handle:u16); 8 Hylix write(handle:u16,at:u16,count:u8,fill:u8);
//! 9 Hylix copy(source:u16,target:u16,from:u16,to:u16,count:u16);
//! 10 finish/release sole virtual lease/reopen both Arenas/reacquire lease;
//! 11 commit/read-only frame/reenter writable frame. NODES is shared with Minima;
//! SIZES includes payloads crossing the virtual/physical 64KiB page boundary.
//!
//! Reopen retains the actual Root and physical image in process; it does not
//! simulate a Wasm upgrade. Hylix virtual pages remain Root-owned after logical
//! blocks are freed. Their retained mapping is counted separately at cleanup.
use crate::{MAX_STEPS, input::Input};
use cdk_rsx_engine_hylix::{Arena as Hylix, Block, Storage as HylixStorage, WorkingSetConfig};
use cdk_rsx_engine_minima::{Arena as Minima, HylixMemory};
use cdk_rsx_platform::memory::{Memory, VecMemory};
#[path = "minima_support.rs"]
mod support;
use support::{NODES, Owned, PAGE, selected};

const CONTRACT: [u8; 32] = [0xa4; 32];
const SIZES: &[usize] = &[0, 1, 17, 239, 4079, 4081, 65530, 65537, 100000];
type Arena = Hylix<HylixMemory<VecMemory>>;
struct Live {
    block: Block,
    bytes: Vec<u8>,
}
fn check(
    minima: &Minima<VecMemory>,
    hylix: &Arena,
    rows: &[Owned],
    live: &[Live],
    stale: &[Block],
) {
    support::check(minima, rows);
    assert!(hylix.capacity_bytes().is_multiple_of(PAGE as u64));
    assert!(hylix.capacity_bytes() <= 32 * 1024 * 1024);
    assert_eq!(
        minima.root().allocated_blocks(),
        support::owned_blocks(rows) as u64 + hylix.capacity_bytes() / PAGE as u64
    );
    for (i, row) in live.iter().enumerate() {
        assert_eq!(hylix.len(row.block).unwrap(), row.bytes.len() as u64);
        let mut bytes = vec![0; row.bytes.len()];
        hylix.read(row.block, 0, &mut bytes).unwrap();
        assert_eq!(bytes, row.bytes, "mixed provider damaged Hylix payload");
        for other in &live[..i] {
            assert_ne!(row.block, other.block);
            assert!(
                row.block.offset() + row.bytes.len() as u64 <= other.block.offset()
                    || other.block.offset() + other.bytes.len() as u64 <= row.block.offset()
            );
        }
    }
    for &block in stale {
        assert!(hylix.len(block).is_err());
        let mut out = [0xa5];
        assert!(hylix.read(block, 0, &mut out).is_err());
        assert_eq!(out, [0xa5]);
    }
}
fn retire(stale: &mut Vec<Block>, block: Block) {
    if !block.is_null() {
        if stale.len() == 32 {
            stale.remove(0);
        }
        stale.push(block);
    }
}

pub fn run(data: &[u8]) {
    let mut input = Input::new(data);
    let raw = input.byte();
    let config = WorkingSetConfig {
        segment_bytes: 512 << ((raw >> 2) & 3),
        max_segments: 1 + (raw & 3) as usize,
        retain_clean: raw & 16 != 0,
    };
    let mut minima = Minima::format(VecMemory::new()).unwrap();
    let root = minima.root();
    let mut hylix = Hylix::format_with_config(minima.hylix_memory(), CONTRACT, config).unwrap();
    hylix.frame_begin(true).unwrap();
    let mut rows: Vec<Owned> = Vec::new();
    let mut live: Vec<Live> = Vec::new();
    let mut stale = Vec::new();
    for _ in 0..MAX_STEPS {
        let Some(op) = input.next() else { break };
        match op % 12 {
            0 => {
                if rows.len() < 3 {
                    rows.push(support::create(&mut minima));
                }
            }
            1 | 2 => {
                let handle = input.word();
                let nodes = NODES[input.byte() as usize % NODES.len()];
                let fill = if op % 12 == 1 { input.byte() } else { 0 };
                if let Some(i) = selected(handle, rows.len()) {
                    if op % 12 == 2 {
                        support::truncate(&mut rows[i], &mut minima, nodes);
                    } else {
                        let add =
                            support::block_count(nodes).saturating_sub(rows[i].bytes.len() / PAGE);
                        if support::owned_blocks(&rows) + add <= 24 {
                            support::grow(&mut rows[i], &mut minima, nodes, fill);
                        }
                    }
                }
            }
            3 => {
                let handle = input.word();
                if let Some(i) = selected(handle, rows.len()) {
                    drop(rows.remove(i));
                }
            }
            4 => {
                let handle = input.word();
                let tag = input.byte();
                let at = input.word();
                let count = input.byte();
                let fill = input.byte();
                if let Some(i) = selected(handle, rows.len()) {
                    support::window_op(&mut rows[i], &mut minima, tag, at, count, fill, true);
                }
            }
            5 => {
                let len = SIZES[input.byte() as usize % SIZES.len()];
                let fill = input.byte();
                if live.len() < 8 {
                    let block = hylix.allocate(len as u64).unwrap();
                    if len == 0 {
                        assert_eq!(block, Block::NULL);
                    } else {
                        let bytes = support::pattern(len, fill);
                        hylix.write(block, 0, &bytes).unwrap();
                        live.push(Live { block, bytes });
                    }
                }
            }
            6 => {
                let handle = input.word();
                let len = SIZES[input.byte() as usize % SIZES.len()];
                let fill = input.byte();
                if let Some(i) = selected(handle, live.len()) {
                    let mut row = live.remove(i);
                    let block = hylix.resize(row.block, len as u64).unwrap();
                    let kept = len.min(row.bytes.len());
                    let mut prefix = vec![0; kept];
                    hylix.read(block, 0, &mut prefix).unwrap();
                    assert_eq!(prefix, row.bytes[..kept]);
                    if block != row.block {
                        retire(&mut stale, row.block);
                    }
                    if len > row.bytes.len() {
                        let tail = support::pattern(len - row.bytes.len(), fill);
                        // Ordinary Hylix growth promises the old prefix, not a zeroed tail.
                        hylix.write(block, row.bytes.len() as u64, &tail).unwrap();
                        row.bytes.extend(tail);
                    } else {
                        row.bytes.truncate(len);
                    }
                    if len == 0 {
                        assert_eq!(block, Block::NULL);
                    } else {
                        row.block = block;
                        live.insert(i, row);
                    }
                }
            }
            7 => {
                let handle = input.word();
                if let Some(i) = selected(handle, live.len()) {
                    let row = live.remove(i);
                    hylix.deallocate(row.block).unwrap();
                    retire(&mut stale, row.block);
                }
            }
            8 => {
                let handle = input.word();
                let at = input.word();
                let count = input.byte();
                let fill = input.byte();
                if let Some(i) = selected(handle, live.len()) {
                    let row = &mut live[i];
                    let at = at as usize % (row.bytes.len() + 1);
                    let count = count as usize % (row.bytes.len() - at + 1);
                    let bytes = support::pattern(count, fill);
                    hylix.write(row.block, at as u64, &bytes).unwrap();
                    row.bytes[at..at + count].copy_from_slice(&bytes);
                }
            }
            9 => {
                let from = input.word();
                let to = input.word();
                let a = input.word();
                let b = input.word();
                let count = input.word();
                if let (Some(from), Some(to)) =
                    (selected(from, live.len()), selected(to, live.len()))
                {
                    let a = a as usize % (live[from].bytes.len() + 1);
                    let b = b as usize % (live[to].bytes.len() + 1);
                    let count = count as usize
                        % ((live[from].bytes.len() - a).min(live[to].bytes.len() - b) + 1);
                    let bytes = live[from].bytes[a..a + count].to_vec();
                    hylix
                        .copy_bytes(
                            live[from].block,
                            a as u64,
                            live[to].block,
                            b as u64,
                            count as u64,
                        )
                        .unwrap();
                    live[to].bytes[b..b + count].copy_from_slice(&bytes);
                }
            }
            10 => {
                hylix.frame_finish().unwrap();
                let memory = hylix.into_memory();
                // Snapshot initialized physical bytes only after all Hylix views
                // and cache loans end, then release the unique provider lease.
                let mut before = vec![0; memory.len() as usize];
                memory.read(0, &mut before).unwrap();
                drop(memory);
                let physical = minima.into_memory().unwrap();
                minima = Minima::open(physical, root.clone()).unwrap();
                let memory = minima.hylix_memory();
                let mut after = vec![0; memory.len() as usize];
                memory.read(0, &mut after).unwrap();
                assert_eq!(
                    before, after,
                    "lease release/reacquisition changed virtual image"
                );
                hylix = Hylix::open_with_config(memory, CONTRACT, config).unwrap();
                hylix.frame_begin(true).unwrap();
            }
            _ => {
                hylix.frame_finish().unwrap();
                hylix.frame_begin(false).unwrap();
                check(&minima, &hylix, &rows, &live, &stale);
                hylix.frame_discard();
                hylix.frame_begin(true).unwrap();
            }
        }
        check(&minima, &hylix, &rows, &live, &stale);
    }
    while let Some(row) = live.pop() {
        hylix.deallocate(row.block).unwrap();
        retire(&mut stale, row.block);
        check(&minima, &hylix, &rows, &live, &stale);
    }
    while let Some(row) = rows.pop() {
        drop(row);
        check(&minima, &hylix, &rows, &live, &stale);
    }
    hylix.frame_finish().unwrap();
    let virtual_pages = hylix.capacity_bytes() / PAGE as u64;
    assert_eq!(root.allocated_blocks(), virtual_pages);
    drop(hylix.into_memory()); // Release the sole lease before consuming Minima.
    let memory = minima.hylix_memory();
    assert_eq!(memory.len(), virtual_pages * PAGE as u64);
    drop(memory);
    drop(minima.into_memory().unwrap()); // All remaining virtual ownership dies with Root.
}
