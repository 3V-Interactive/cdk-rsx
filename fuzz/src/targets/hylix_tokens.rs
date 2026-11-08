//! Validating Block identities, read-only frame purity and Plain records.
//!
//! Header: config (bits0..1 slots, bits2..3 512..4096-byte segments, bit4 retain
//! clean). Fixed operations (op,a,b,c), op modulo8:
//! 0 allocate(size=a,fill=b); 1 free(a), keeping its stale token; 2 write(a,at=b,fill=c);
//! 3 forge(selector=a,kind=b,delta=c): mutate a live/stale identity through public
//! Block::decode. Anything other than an exact live token must be refused by every
//! validating call, and every survivor stays byte-identical; 4 commit, then a
//! read-only frame that must not write to the provider; 5 Plain new/write/retire(a,b);
//! 6 commit and reopen with different cache slots; 7 resize(a,size=b,fill=c).
//! Not modeled: tokens aimed at payload bytes crafted as a descriptor and header.
//! Decoding one requires developer code; no caller input can reach Block, which has
//! no Deserialize (see cdk_rsx_collections::identity_boundary).
use crate::{MAX_STEPS, input::Input};
use cdk_rsx_engine_hylix::{
    Arena, Block, Codec, Storage, WorkingSetConfig, decode, plain::Offset,
};
use cdk_rsx_platform::memory::{Memory, MemoryResult, VecMemory};
use std::{cell::Cell, rc::Rc};

const CONTRACT: [u8; 32] = [0x74; 32];
const SIZES: &[u64] = &[1, 15, 16, 17, 112, 113, 497, 1009, 4081, 8193];
const MAX_LIVE: usize = 12;

struct Spy {
    memory: VecMemory,
    writes: Rc<Cell<u64>>,
}
// SAFETY: forwards every operation to the sole VecMemory byte authority.
unsafe impl Memory for Spy {
    fn len(&self) -> u64 {
        self.memory.len()
    }
    fn grow_to(&mut self, len: u64) -> MemoryResult<()> {
        self.writes.set(self.writes.get() + 1);
        self.memory.grow_to(len)
    }
    fn read(&self, at: u64, out: &mut [u8]) -> MemoryResult<()> {
        self.memory.read(at, out)
    }
    fn write(&mut self, at: u64, bytes: &[u8]) -> MemoryResult<()> {
        self.writes.set(self.writes.get() + 1);
        self.memory.write(at, bytes)
    }
}
struct Live {
    block: Block,
    bytes: Vec<u8>,
}
fn pattern(len: usize, fill: u8) -> Vec<u8> {
    (0..len).map(|i| fill.wrapping_add(i as u8)).collect()
}
fn check(arena: &Arena<Spy>, live: &[Live], plain: &[(Offset<[u64; 4]>, [u64; 4])]) {
    for row in live {
        assert_eq!(arena.len(row.block).unwrap(), row.bytes.len() as u64);
        let mut out = vec![0; row.bytes.len()];
        arena.read(row.block, 0, &mut out).unwrap();
        assert_eq!(out, row.bytes);
        let mut visits = 0;
        arena
            .read_with(row.block, 0, row.bytes.len(), &mut |bytes| {
                visits += 1;
                assert_eq!(bytes, row.bytes);
                Ok(())
            })
            .unwrap();
        assert_eq!(visits, 1);
    }
    for (offset, value) in plain {
        assert_eq!(arena.read_plain(*offset, |v| *v).unwrap(), *value);
    }
}
fn token(offset: u64, generation: u64) -> Option<Block> {
    let mut bytes = [0; Block::SIZE];
    bytes[..8].copy_from_slice(&offset.to_le_bytes());
    bytes[8..].copy_from_slice(&generation.to_le_bytes());
    decode(&bytes).ok()
}
fn refused(arena: &mut Arena<Spy>, forged: Block, anchor: Option<Block>) {
    assert!(arena.len(forged).is_err(), "len admitted {forged:?}");
    let mut out = [0x5a; 4];
    assert!(arena.read(forged, 0, &mut out).is_err(), "read admitted {forged:?}");
    assert_eq!(out, [0x5a; 4]);
    let mut visited = false;
    assert!(
        arena
            .read_with(forged, 0, 4, &mut |_| {
                visited = true;
                Ok(())
            })
            .is_err()
    );
    assert!(!visited, "read_with visited {forged:?}");
    assert!(arena.write(forged, 0, &[0xee; 4]).is_err(), "write admitted {forged:?}");
    assert!(arena.set_root(forged).is_err(), "root admitted {forged:?}");
    assert!(arena.resize(forged, 64).is_err(), "resize admitted {forged:?}");
    if let Some(valid) = anchor {
        assert!(arena.copy_bytes(forged, 0, valid, 0, 0).is_err());
        assert!(arena.copy_bytes(valid, 0, forged, 0, 0).is_err());
    }
    assert!(arena.deallocate(forged).is_err(), "free admitted {forged:?}");
}

pub fn run(data: &[u8]) {
    let mut input = Input::new(data);
    let raw = input.byte();
    let config = WorkingSetConfig {
        segment_bytes: 512 << ((raw >> 2) & 3),
        max_segments: 1 + (raw & 3) as usize,
        retain_clean: raw & 16 != 0,
    };
    let writes = Rc::new(Cell::new(0));
    let spy = Spy {
        memory: VecMemory::new(),
        writes: writes.clone(),
    };
    let mut arena = Arena::format_with_config(spy, CONTRACT, config).unwrap();
    let mut live: Vec<Live> = Vec::new();
    let mut stale: Vec<Block> = Vec::new();
    let mut plain: Vec<(Offset<[u64; 4]>, [u64; 4])> = Vec::new();
    let mut plain_stale: Vec<Offset<[u64; 4]>> = Vec::new();
    arena.frame_begin(true).unwrap();
    for _ in 0..MAX_STEPS {
        let Some(op) = input.next() else { break };
        let (a, b, c) = (input.byte(), input.byte(), input.byte());
        match op % 8 {
            0 if live.len() < MAX_LIVE => {
                let len = SIZES[a as usize % SIZES.len()];
                let block = arena.allocate(len).unwrap();
                let bytes = pattern(len as usize, b);
                arena.write(block, 0, &bytes).unwrap();
                live.push(Live { block, bytes });
            }
            1 if !live.is_empty() => {
                let row = live.remove(a as usize % live.len());
                arena.deallocate(row.block).unwrap();
                assert!(arena.len(row.block).is_err());
                stale.push(row.block);
            }
            2 if !live.is_empty() => {
                let i = a as usize % live.len();
                let at = b as usize % live[i].bytes.len();
                live[i].bytes[at] = c;
                arena.write(live[i].block, at as u64, &[c]).unwrap();
            }
            3 => {
                let pool: Vec<Block> = live
                    .iter()
                    .map(|r| r.block)
                    .chain(stale.iter().copied())
                    .chain(plain.iter().map(|p| p.0.block()))
                    .collect();
                if !pool.is_empty() {
                    let base = pool[a as usize % pool.len()];
                    let other = pool[(a as usize + 1 + c as usize) % pool.len()];
                    let (o, g, d) = (base.offset(), base.generation(), c as u64);
                    let forged = match b % 9 {
                        0 => token(o.wrapping_add(32 * (d + 1)), g),
                        1 => token(o.wrapping_sub(32 * (d + 1)), g),
                        2 => token(o, g ^ (1 << (d % 24))),
                        3 => token(o, g.wrapping_add(1)),
                        4 => token(o, g.wrapping_sub(1)),
                        5 => token(o, g ^ (1 << (24 + d % 40))),
                        6 => token(o, other.generation()),
                        7 => token(other.offset(), g),
                        _ => token(o ^ (1 << (32 + d % 32)), g),
                    };
                    if let Some(forged) = forged {
                        let exact = live.iter().any(|r| r.block == forged)
                            || plain.iter().any(|p| p.0.block() == forged);
                        if !forged.is_null() && !exact {
                            let anchor = live.first().map(|r| r.block);
                            refused(&mut arena, forged, anchor);
                            check(&arena, &live, &plain);
                        }
                    }
                }
            }
            4 => {
                arena.frame_finish().unwrap();
                arena.frame_begin(false).unwrap();
                let before = writes.get();
                check(&arena, &live, &plain);
                assert!(arena.high_water().unwrap() <= arena.capacity_bytes());
                arena.frame_discard();
                assert_eq!(writes.get(), before, "read-only frame reached the provider");
                arena.frame_begin(true).unwrap();
            }
            5 => match a % 4 {
                0 if plain.len() < 8 => {
                    let value = [b as u64, c as u64, !(b as u64), (c as u64) << 32];
                    plain.push((arena.new_plain(value).unwrap(), value));
                }
                1 if !plain.is_empty() => {
                    let i = b as usize % plain.len();
                    let new = [c as u64; 4];
                    let old = arena
                        .write_plain(plain[i].0, |v| core::mem::replace(v, new))
                        .unwrap();
                    assert_eq!(old, plain[i].1);
                    plain[i].1 = new;
                }
                2 if !plain.is_empty() => {
                    let (offset, _) = plain.remove(b as usize % plain.len());
                    arena.deallocate(offset.block()).unwrap();
                    plain_stale.push(offset);
                }
                3 if !plain_stale.is_empty() => {
                    let offset = plain_stale[b as usize % plain_stale.len()];
                    assert!(arena.read_plain(offset, |v| *v).is_err());
                    assert!(arena.write_plain(offset, |_| ()).is_err());
                }
                _ => {
                    // A record whose slot cannot fit one segment must be refused.
                    let result = arena.new_plain([0u64; 64]);
                    if config.segment_bytes < 1024 {
                        assert!(result.is_err());
                    } else {
                        arena.deallocate(result.unwrap().block()).unwrap();
                    }
                }
            },
            6 => {
                arena.frame_finish().unwrap();
                // Stable bytes are authoritative: a different cache must see them.
                let reopened = WorkingSetConfig {
                    max_segments: 1 + (a & 3) as usize,
                    retain_clean: a & 4 != 0,
                    ..config
                };
                arena =
                    Arena::open_with_config(arena.into_memory(), CONTRACT, reopened).unwrap();
                arena.frame_begin(true).unwrap();
                for block in &stale {
                    assert!(arena.len(*block).is_err(), "stale token revived by reopen");
                }
            }
            7 if !live.is_empty() => {
                let i = a as usize % live.len();
                let len = SIZES[b as usize % SIZES.len()];
                let old = live[i].block;
                let next = arena.resize(old, len).unwrap();
                let keep = live[i].bytes.len().min(len as usize);
                let mut out = vec![0; keep];
                arena.read(next, 0, &mut out).unwrap();
                assert_eq!(out, live[i].bytes[..keep], "resize prefix");
                let mut bytes = pattern(len as usize, c);
                bytes[..keep].copy_from_slice(&out);
                arena.write(next, 0, &bytes).unwrap();
                if next != old {
                    assert!(arena.len(old).is_err());
                    stale.push(old);
                }
                live[i] = Live { block: next, bytes };
            }
            _ => {}
        }
        check(&arena, &live, &plain);
    }
    arena.frame_finish().unwrap();
    arena = Arena::open_with_config(arena.into_memory(), CONTRACT, config).unwrap();
    arena.frame_begin(true).unwrap();
    check(&arena, &live, &plain);
    for row in live.drain(..) {
        arena.deallocate(row.block).unwrap();
    }
    for (offset, _) in plain.drain(..) {
        arena.deallocate(offset.block()).unwrap();
    }
    arena.frame_finish().unwrap();
}
