//! Recoverable read failures through the actual Arena/cache, never write aborts.
//!
//! Header selects cache slots1..4, segments512..4096 and clean retention.
//! Fixed objects span several allocation classes and cache segments. Opcodes%6:
//! 0 rewrite(handle:u8,fill:u8); 1 faulted read(handle:u8,skip:u8,at:u16,len:u16);
//! 2 nested read(first:u8,second:u8,skip:u8); 3 cold reopen;
//! 4 repeated reads(handle:u8); 5 faulted full read(handle:u8,skip:u8).
//! Only lower reads can fail, optionally after copying an initialized prefix.
//! Disarming precedes every retry/audit/mutation, and no failed mutation is reused.
use crate::{MAX_STEPS, input::Input};
use cdk_rsx_engine_hylix::{Arena, Block, Error, Storage, WorkingSetConfig};
use cdk_rsx_platform::memory::{Memory, MemoryResult, VecMemory};
use std::{cell::Cell, rc::Rc};

const CONTRACT: [u8; 32] = [0xf1; 32];
const SIZES: [usize; 5] = [31, 112, 497, 1009, 8193];
#[derive(Default)]
struct Control {
    armed: Cell<bool>,
    skip: Cell<usize>,
    failures: Cell<usize>,
    partial: Cell<bool>,
}
impl Control {
    fn arm(&self, skip: u8) {
        self.skip.set((skip & 3) as usize);
        self.partial.set(skip & 4 != 0);
        self.armed.set(true);
    }
    fn disarm(&self) {
        self.armed.set(false);
    }
}
struct Faulted {
    memory: VecMemory,
    control: Rc<Control>,
}
// SAFETY: one VecMemory owns all bytes exclusively. Shared controls affect only
// read refusal and counters, never saved bytes. Mutations forward faithfully;
// failed reads can change their caller's initialized destination, not the image.
unsafe impl Memory for Faulted {
    fn len(&self) -> u64 {
        self.memory.len()
    }
    fn grow_to(&mut self, len: u64) -> MemoryResult<()> {
        self.memory.grow_to(len)
    }
    fn write(&mut self, at: u64, bytes: &[u8]) -> MemoryResult<()> {
        self.memory.write(at, bytes)
    }
    fn read(&self, at: u64, out: &mut [u8]) -> MemoryResult<()> {
        if self.control.armed.get() {
            let skip = self.control.skip.get();
            if skip == 0 {
                self.control.disarm();
                self.control.failures.set(self.control.failures.get() + 1);
                if self.control.partial.get() {
                    let prefix = out.len() / 2;
                    self.memory.read(at, &mut out[..prefix])?;
                }
                return Err(Error::Capacity);
            }
            self.control.skip.set(skip - 1);
        }
        self.memory.read(at, out)
    }
}
struct Row {
    block: Block,
    bytes: Vec<u8>,
}
fn pattern(len: usize, fill: u8) -> Vec<u8> {
    (0..len)
        .map(|at| fill.wrapping_add((at as u8).wrapping_mul(37)))
        .collect()
}
fn audit(arena: &Arena<Faulted>, rows: &[Row]) {
    arena.frame_begin(false).unwrap();
    for row in rows {
        assert_eq!(arena.len(row.block).unwrap(), row.bytes.len() as u64);
        let mut got = vec![0xa5; row.bytes.len()];
        arena.read(row.block, 0, &mut got).unwrap();
        assert_eq!(got, row.bytes);
    }
    arena.frame_discard();
}
fn probe(arena: &Arena<Faulted>, control: &Control, row: &Row, at: usize, len: usize, skip: u8) {
    arena.frame_begin(false).unwrap();
    control.arm(skip);
    let mut got = vec![0xa5; len];
    let result = arena.read(row.block, at as u64, &mut got);
    control.disarm();
    match result {
        Ok(()) => assert_eq!(got, row.bytes[at..at + len]),
        Err(error) => assert_eq!(error, Error::Capacity),
    }
    // Retry inside the same live frame: partially filled cache storage must not
    // publish partial contents, stale identities or a leaked pinned slot.
    arena.read(row.block, at as u64, &mut got).unwrap();
    assert_eq!(got, row.bytes[at..at + len]);
    arena.frame_discard();
}

pub fn run(data: &[u8]) {
    let mut input = Input::new(data);
    let header = input.byte();
    let config = WorkingSetConfig {
        max_segments: 1 + (header & 3) as usize,
        segment_bytes: 512 << ((header >> 2) & 3),
        retain_clean: header & 16 != 0,
    };
    let control = Rc::new(Control::default());
    let mut arena = Arena::format_with_config(
        Faulted {
            memory: VecMemory::new(),
            control: control.clone(),
        },
        CONTRACT,
        config,
    )
    .unwrap();
    let mut rows = Vec::new();
    arena.frame_begin(true).unwrap();
    for (i, len) in SIZES.into_iter().enumerate() {
        let block = arena.allocate(len as u64).unwrap();
        let bytes = pattern(len, i as u8);
        arena.write(block, 0, &bytes).unwrap();
        rows.push(Row { block, bytes });
    }
    arena.frame_finish().unwrap();
    // Guarantee at least one real provider refusal in every input. Reopen drops
    // all cache/header state and retains the identical committed byte owner.
    arena = Arena::open_with_config(arena.into_memory(), CONTRACT, config).unwrap();
    probe(&arena, &control, &rows[0], 0, rows[0].bytes.len(), 4);
    assert_eq!(control.failures.get(), 1);
    audit(&arena, &rows);
    for _ in 0..MAX_STEPS {
        let Some(op) = input.next() else {
            break;
        };
        match op % 6 {
            0 => {
                let i = input.byte() as usize % rows.len();
                let bytes = pattern(rows[i].bytes.len(), input.byte());
                arena.frame_begin(true).unwrap();
                arena.write(rows[i].block, 0, &bytes).unwrap();
                arena.frame_finish().unwrap();
                rows[i].bytes = bytes;
            }
            1 | 5 => {
                let i = input.byte() as usize % rows.len();
                let skip = input.byte();
                let (at, len) = if op % 6 == 1 {
                    let at = input.word() as usize % (rows[i].bytes.len() + 1);
                    (at, input.word() as usize % (rows[i].bytes.len() - at + 1))
                } else {
                    (0, rows[i].bytes.len())
                };
                probe(&arena, &control, &rows[i], at, len, skip);
            }
            2 => {
                let a = input.byte() as usize % rows.len();
                let b = input.byte() as usize % rows.len();
                let skip = input.byte();
                arena.frame_begin(false).unwrap();
                arena
                    .read_with(
                        rows[a].block,
                        0,
                        rows[a].bytes.len().min(64),
                        &mut |outer| {
                            assert_eq!(outer, &rows[a].bytes[..outer.len()]);
                            control.arm(skip);
                            let mut visits = 0;
                            let result = arena.read_with(
                                rows[b].block,
                                0,
                                rows[b].bytes.len().min(128),
                                &mut |inner| {
                                    visits += 1;
                                    assert_eq!(inner, &rows[b].bytes[..inner.len()]);
                                    Ok(())
                                },
                            );
                            control.disarm();
                            match result {
                                Ok(()) => assert_eq!(visits, 1),
                                Err(error) => {
                                    assert_eq!(error, Error::Capacity);
                                    assert_eq!(visits, 0);
                                }
                            }
                            assert_eq!(
                                outer,
                                &rows[a].bytes[..outer.len()],
                                "inner refill changed pinned outer bytes"
                            );
                            arena.read_with(
                                rows[b].block,
                                0,
                                rows[b].bytes.len().min(128),
                                &mut |inner| {
                                    assert_eq!(inner, &rows[b].bytes[..inner.len()]);
                                    Ok(())
                                },
                            )?;
                            assert_eq!(outer, &rows[a].bytes[..outer.len()]);
                            Ok(())
                        },
                    )
                    .unwrap();
                arena.frame_discard();
            }
            3 => arena = Arena::open_with_config(arena.into_memory(), CONTRACT, config).unwrap(),
            _ => {
                let first = input.byte() as usize % rows.len();
                arena.frame_begin(false).unwrap();
                for i in (0..rows.len())
                    .map(|i| (first + i) % rows.len())
                    .chain((0..rows.len()).rev())
                {
                    let mut got = vec![0; rows[i].bytes.len()];
                    arena.read(rows[i].block, 0, &mut got).unwrap();
                    assert_eq!(got, rows[i].bytes);
                }
                arena.frame_discard();
            }
        }
        control.disarm();
        audit(&arena, &rows);
    }
    while let Some(row) = rows.pop() {
        arena.frame_begin(true).unwrap();
        arena.deallocate(row.block).unwrap();
        arena.frame_finish().unwrap();
        audit(&arena, &rows);
    }
    drop(arena);
    assert_eq!(Rc::strong_count(&control), 1);
}
