//! Exact Minima collections against std models, over one real Arena.
//!
//! Fixed operations (op,a,b,c), op modulo19:
//! 0..7 FixedVec<u64>: push, pop, set, extend(a*5), set_slice, scan(range, stop),
//! get_many (sorted with duplicates), get including out of bounds; 8 FixedVec of
//! 37-byte values, whose width leaves unused node tails; 9..12 SlotArena: allocate,
//! batch allocate, remove or remove_discard, then reads through live and stale ids,
//! with exact LIFO free-list reuse and generations;
//! 13..15 BitmapSet: scalar, grouped and paged range. Bits 5 and 7 of the ID
//! selector choose the original small IDs, either half of a 20-bit domain, or
//! explicit node, block and rejection boundaries. 16..18 build, query and retire
//! FrozenPrefixSums, FrozenSortedMap and FrozenHashMap sized by a. Full checks run at
//! FULL_CHECK_INTERVAL and at the end; every operation asserts its own result.
use crate::{MAX_STEPS, input::Input};
use cdk_rsx_collections_minima::{
    Arena, BitmapSet, Error, FixedBytes, FixedVec, FrozenHashMap, FrozenPrefixSums,
    FrozenSortedMap, HashBuildConfig, NodeBuffer, SlotArena, SlotId, SortedBuildConfig, Workspace,
};
use cdk_rsx_platform::memory::{Memory, MemoryResult, VecMemory};
use std::collections::{BTreeMap, BTreeSet};

type Wide = FixedBytes<37>;
const ID_BOUND: u64 = 600_000;
const BLOCK_BITS: u64 = cdk_rsx_collections_minima::BLOCK_BYTES * 8;
const NODE_BITS: u64 = cdk_rsx_collections_minima::NODE_BYTES as u64 * 8;
const MAX_VALUES: usize = 12_000;

// A rejected insert must never touch the provider, even if a later write
// would restore its original contents or allocation reused a free block.
struct Observed {
    memory: VecMemory,
    mutations: usize,
}
// SAFETY: this wrapper owns the only VecMemory and forwards all byte operations.
unsafe impl Memory for Observed {
    fn len(&self) -> u64 {
        self.memory.len()
    }
    fn grow_to(&mut self, len: u64) -> MemoryResult<()> {
        self.mutations += 1;
        self.memory.grow_to(len)
    }
    fn read(&self, at: u64, out: &mut [u8]) -> MemoryResult<()> {
        self.memory.read(at, out)
    }
    fn write(&mut self, at: u64, bytes: &[u8]) -> MemoryResult<()> {
        self.mutations += 1;
        self.memory.write(at, bytes)
    }
}
fn snapshot(arena: &Arena<Observed>, set: &BitmapSet) -> (usize, u64, usize, u64) {
    (arena.with_memory(|m| m.mutations), arena.root().allocated_blocks(), set.block_count(), set.len())
}

#[derive(Default)]
struct Coverage {
    rejected_scalar: bool,
    rejected_suffix: bool,
    second_block: bool,
}

fn value(seed: u64, i: u64) -> u64 {
    seed.wrapping_mul(0x9e37_79b9_7f4a_7c15).wrapping_add(i.wrapping_mul(0xbf58_476d_1ce4_e5b9))
}
struct State {
    vec: FixedVec<u64>,
    mv: Vec<u64>,
    wide: FixedVec<Wide>,
    mw: Vec<Wide>,
    slots: SlotArena<u32>,
    live: Vec<(SlotId, u32)>,
    stale: Vec<SlotId>,
    // Exact allocation policy: a LIFO free list, then the next fresh index.
    free: Vec<(u64, u64)>,
    high_water: u64,
    foreign: SlotArena<u32>,
    bits: BitmapSet,
    mb: BTreeSet<u64>,
}
impl State {
    fn next_slot(&mut self) -> (u64, u64) {
        self.free.pop().unwrap_or_else(|| {
            self.high_water += 1;
            (self.high_water - 1, 1)
        })
    }
    fn check(&self, arena: &Arena<Observed>, w: &mut Workspace) {
        assert_eq!(self.vec.len(), self.mv.len() as u64);
        let mut seen = 0;
        let count = self
            .vec
            .scan(
                arena,
                0..self.vec.len(),
                |i, v| {
                    assert_eq!(v, self.mv[i as usize]);
                    seen += 1;
                    true
                },
                w,
            )
            .unwrap();
        assert_eq!((count, seen), (self.mv.len() as u64, self.mv.len()));
        assert_eq!(self.wide.len(), self.mw.len() as u64);
        self.wide
            .scan(
                arena,
                0..self.wide.len(),
                |i, v| {
                    assert_eq!(v, self.mw[i as usize]);
                    true
                },
                w,
            )
            .unwrap();
        assert_eq!(self.slots.len(), self.live.len() as u64);
        assert_eq!(self.slots.high_water(), self.high_water);
        for (id, v) in &self.live {
            assert_eq!(self.slots.get(arena, *id, w).unwrap(), Some(*v));
        }
        for id in &self.stale {
            assert_eq!(self.slots.get(arena, *id, w).unwrap(), None);
            assert!(!self.slots.contains(arena, *id).unwrap());
        }
        assert_eq!(self.bits.len(), self.mb.len() as u64);
        self.range(arena, 0, ID_BOUND, 256, 8, w);
    }
    fn range(
        &self,
        arena: &Arena<Observed>,
        mut start: u64,
        end: u64,
        mut width: usize,
        mut budget: usize,
        w: &mut Workspace,
    ) {
        let mut out = [0; 256];
        // After the first call each page must consume an ID or finish a node.
        for _ in 0..self.mb.len() + ID_BOUND.div_ceil(NODE_BITS) as usize + 2 {
            let result = self.bits.range(arena, start, end, &mut out[..width], budget, w);
            if start > end || end > ID_BOUND {
                assert_eq!(result, Err(Error::Bounds));
                return;
            }
            let page = result.unwrap();
            assert!(page.nodes_read <= budget && page.written <= width);
            let stop = page.next.unwrap_or(end);
            assert!((start..=end).contains(&stop));
            assert!(out[..page.written].iter().eq(self.mb.range(start..stop)), "bitmap page");
            let Some(next) = page.next else { return };
            assert!(next < end && (next > start || width == 0 || budget == 0));
            start = next;
            width = out.len();
            budget = 8;
        }
        panic!("bitmap pagination made no progress");
    }
}
fn id(a: u8, b: u8, c: u8) -> u64 {
    ((a as u64) << 8 | b as u64) * (1 + (c as u64 & 7))
}
fn bitmap_id(a: u8, b: u8, c: u8) -> u64 {
    const EDGES: &[u64] = &[
        0,
        7,
        8,
        NODE_BITS - 1,
        NODE_BITS,
        BLOCK_BITS - 1,
        BLOCK_BITS,
        BLOCK_BITS + 1,
        ID_BOUND - 1,
        ID_BOUND,
        ID_BOUND + 1,
        u64::MAX,
    ];
    let low = id(a, b, 0) | (u64::from(c & 7) << 16);
    match c & 0xa0 {
        0x20 => low,
        0x80 => low | (1 << 19),
        0xa0 => EDGES[b as usize % EDGES.len()],
        _ => id(a, b, c),
    }
}
fn sorted_ids(a: u8, b: u8, c: u8, n: usize) -> Vec<u64> {
    let mut ids: Vec<u64> = (0..n as u64)
        .map(|i| bitmap_id(a.wrapping_add((i / 3) as u8), b.wrapping_add(i as u8), c))
        .collect();
    ids.sort_unstable();
    ids
}
pub fn run(data: &[u8]) {
    exercise(data);
}
pub fn check_bitmap_seed(data: &[u8]) {
    let coverage = exercise(data);
    assert!(coverage.rejected_scalar && coverage.rejected_suffix && coverage.second_block);
}
fn exercise(data: &[u8]) -> Coverage {
    let mut coverage = Coverage::default();
    let mut input = Input::new(data);
    let mut arena = Arena::format(Observed { memory: VecMemory::new(), mutations: 0 }).unwrap();
    let mut buffer = NodeBuffer::new();
    let w = &mut buffer.workspace();
    let mut s = State {
        vec: FixedVec::new(&mut arena).unwrap(),
        mv: Vec::new(),
        wide: FixedVec::new(&mut arena).unwrap(),
        mw: Vec::new(),
        slots: SlotArena::new(&mut arena).unwrap(),
        live: Vec::new(),
        stale: Vec::new(),
        free: Vec::new(),
        high_water: 0,
        foreign: SlotArena::new(&mut arena).unwrap(),
        bits: BitmapSet::new(&mut arena, ID_BOUND).unwrap(),
        mb: BTreeSet::new(),
    };
    let foreign_id = s.foreign.allocate(&mut arena, &7, w).unwrap();
    for step in 0..MAX_STEPS {
        let Some(op) = input.next() else { break };
        let (a, b, c) = (input.byte(), input.byte(), input.byte());
        match op % 19 {
            0 => {
                let v = value(a as u64, b as u64);
                assert_eq!(s.vec.push(&mut arena, &v, w).unwrap(), s.mv.len() as u64);
                s.mv.push(v);
            }
            1 => assert_eq!(s.vec.pop(&mut arena, w).unwrap(), s.mv.pop()),
            2 => {
                let i = id(a, b, 0) as usize;
                let v = value(c as u64, 3);
                let result = s.vec.set(&mut arena, i as u64, &v, w);
                if i < s.mv.len() {
                    result.unwrap();
                    s.mv[i] = v;
                } else {
                    assert_eq!(result, Err(Error::Bounds));
                }
            }
            3 if s.mv.len() < MAX_VALUES => {
                let more: Vec<u64> = (0..a as u64 * 5).map(|i| value(b as u64, i)).collect();
                let at = s.mv.len() as u64;
                let range = s.vec.extend_from_slice(&mut arena, &more, w).unwrap();
                assert_eq!(range, at..at + more.len() as u64);
                s.mv.extend_from_slice(&more);
            }
            4 => {
                let start = id(a, 0, 0) as usize + b as usize;
                let new: Vec<u64> = (0..c as u64 * 7).map(|i| value(c as u64, i)).collect();
                let result = s.vec.set_slice(&mut arena, start as u64, &new, w);
                if start + new.len() <= s.mv.len() {
                    result.unwrap();
                    s.mv[start..start + new.len()].copy_from_slice(&new);
                } else {
                    assert_eq!(result, Err(Error::Bounds));
                }
            }
            5 => {
                let len = s.mv.len() as u64;
                let start = (id(a, b, 0)) % (len + 2);
                let end = (id(b, c, 0)) % (len + 2);
                let stop = c as u64 * 3;
                let mut seen = Vec::new();
                let result = s.vec.scan(
                    &arena,
                    start..end,
                    |i, v| {
                        seen.push((i, v));
                        (seen.len() as u64) <= stop
                    },
                    w,
                );
                if start > end || end > len {
                    assert_eq!(result, Err(Error::Bounds));
                    assert!(seen.is_empty());
                } else {
                    let span = end - start;
                    let want = span.min(stop + 1);
                    assert_eq!(result, Ok(want));
                    assert_eq!(seen.len() as u64, want);
                    for (i, v) in seen {
                        assert_eq!(v, s.mv[i as usize]);
                    }
                }
            }
            6 if !s.mv.is_empty() => {
                let len = s.mv.len() as u64;
                let mut ids: Vec<u64> = (0..1 + a as u64 % 90)
                    .map(|i| value(b as u64, i / (1 + c as u64 % 3)) % len)
                    .collect();
                ids.sort_unstable();
                let mut at = 0;
                let count = s
                    .vec
                    .get_many(
                        &arena,
                        &ids,
                        |i, v| {
                            assert_eq!(i, ids[at]);
                            assert_eq!(v, s.mv[i as usize]);
                            at += 1;
                            true
                        },
                        w,
                    )
                    .unwrap();
                assert_eq!(count, ids.len());
                if ids.len() > 1 && ids[0] != *ids.last().unwrap() {
                    let mut unsorted = ids.clone();
                    unsorted.reverse();
                    assert!(s.vec.get_many(&arena, &unsorted, |_, _| true, w).is_err());
                }
                assert_eq!(s.vec.get_many(&arena, &[len], |_, _| true, w), Err(Error::Bounds));
            }
            7 => {
                let i = id(a, b, 0);
                assert_eq!(s.vec.get(&arena, i, w).unwrap(), s.mv.get(i as usize).copied());
            }
            8 => {
                if c & 1 == 0 && s.mw.len() < MAX_VALUES {
                    let more: Vec<Wide> =
                        (0..a as u8 / 2).map(|i| FixedBytes([b.wrapping_add(i); 37])).collect();
                    s.wide.extend_from_slice(&mut arena, &more, w).unwrap();
                    s.mw.extend_from_slice(&more);
                } else {
                    for _ in 0..a % 40 {
                        assert_eq!(s.wide.pop(&mut arena, w).unwrap(), s.mw.pop());
                    }
                }
            }
            9 if s.live.len() < MAX_VALUES => {
                let v = (a as u32) << 8 | b as u32;
                let slot = s.slots.allocate(&mut arena, &v, w).unwrap();
                assert_eq!((slot.index(), slot.generation()), s.next_slot());
                s.live.push((slot, v));
            }
            10 if s.live.len() < MAX_VALUES => {
                let values: Vec<u32> = (0..a as u32 % 200).map(|i| i ^ b as u32).collect();
                let ids = s.slots.allocate_from_slice(&mut arena, &values, w).unwrap();
                assert_eq!(ids.len(), values.len());
                for id in &ids {
                    assert_eq!((id.index(), id.generation()), s.next_slot(), "batch slot order");
                }
                s.live.extend(ids.into_iter().zip(values));
            }
            11 if !s.live.is_empty() => {
                for n in 0..1 + b % 8 {
                    if s.live.is_empty() {
                        break;
                    }
                    let i = (a as usize + n as usize) % s.live.len();
                    let (slot, v) = s.live.swap_remove(i);
                    if c & 1 == 0 {
                        assert_eq!(s.slots.remove(&mut arena, slot, w).unwrap(), Some(v));
                        assert_eq!(s.slots.remove(&mut arena, slot, w).unwrap(), None);
                    } else {
                        assert!(s.slots.remove_discard(&mut arena, slot).unwrap());
                        assert!(!s.slots.remove_discard(&mut arena, slot).unwrap());
                    }
                    s.free.push((slot.index(), slot.generation() + 1));
                    if s.stale.len() < 64 {
                        s.stale.push(slot);
                    }
                }
            }
            12 => {
                if !s.stale.is_empty() {
                    let dead = s.stale[a as usize % s.stale.len()];
                    assert!(!s.slots.set(&mut arena, dead, &9, w).unwrap());
                }
                if !s.live.is_empty() {
                    let i = a as usize % s.live.len();
                    let new = (b as u32) << 8 | c as u32;
                    assert!(s.slots.set(&mut arena, s.live[i].0, &new, w).unwrap());
                    s.live[i].1 = new;
                    let mut rows: Vec<(SlotId, Option<u32>)> =
                        s.live.iter().take(64).map(|(id, v)| (*id, Some(*v))).collect();
                    rows.extend(s.stale.iter().take(16).map(|id| (*id, None)));
                    rows.sort_by_key(|(id, _)| id.index());
                    let ids: Vec<SlotId> = rows.iter().map(|r| r.0).collect();
                    let mut at = 0;
                    s.slots
                        .get_many(
                            &arena,
                            &ids,
                            |id, v| {
                                assert_eq!(id, rows[at].0);
                                // A stale id whose slot was reused still reads None.
                                assert_eq!(v, rows[at].1);
                                at += 1;
                                true
                            },
                            w,
                        )
                        .unwrap();
                    assert_eq!(at, ids.len());
                }
                assert!(s.slots.get(&arena, foreign_id, w).is_err(), "foreign slot admitted");
            }
            13 => {
                let target = bitmap_id(a, b, c);
                match c >> 3 & 3 {
                    0 | 1 => {
                        let before = (target >= ID_BOUND).then(|| snapshot(&arena, &s.bits));
                        let result = s.bits.insert(&mut arena, target, w);
                        if let Some(before) = before {
                            assert_eq!(result, Err(Error::Bounds));
                            assert_eq!(snapshot(&arena, &s.bits), before);
                            coverage.rejected_scalar = true;
                        } else {
                            assert_eq!(result.unwrap(), s.mb.insert(target));
                            if target >= BLOCK_BITS {
                                assert_eq!(s.bits.block_count(), 2);
                                coverage.second_block = true;
                            }
                        }
                    }
                    2 => assert_eq!(s.bits.remove(&mut arena, target, w).unwrap(), s.mb.remove(&target)),
                    _ => assert_eq!(s.bits.contains(&arena, target, w).unwrap(), s.mb.contains(&target)),
                }
            }
            14 => {
                let ids = sorted_ids(a, b, c, 1 + a as usize % 60);
                if c & 64 == 0 {
                    let before = ids.iter().any(|id| *id >= ID_BOUND).then(|| snapshot(&arena, &s.bits));
                    let result = s.bits.insert_grouped(&mut arena, &ids, w);
                    if let Some(before) = before {
                        assert_eq!(result, Err(Error::Bounds));
                        assert_eq!(snapshot(&arena, &s.bits), before);
                        coverage.rejected_suffix |= ids.len() > 1
                            && ids[ids.len() - 2] < ID_BOUND
                            && !s.mb.contains(&ids[ids.len() - 2]);
                    } else {
                        let fresh = ids.iter().filter(|i| s.mb.insert(**i)).count();
                        assert_eq!(result.unwrap(), fresh as u64);
                    }
                } else {
                    let gone = ids.iter().filter(|i| s.mb.remove(*i)).count();
                    assert_eq!(s.bits.remove_grouped(&mut arena, &ids, w).unwrap(), gone as u64);
                }
                let mut out = vec![true; ids.len()];
                s.bits.contains_grouped(&arena, &ids, &mut out, w).unwrap();
                for (i, present) in ids.iter().zip(out) {
                    assert_eq!(present, s.mb.contains(i));
                }
            }
            15 => s.range(
                &arena, bitmap_id(a, b, c), bitmap_id(b, c, a), a as usize % 40, b as usize % 5, w,
            ),
            16 => {
                let n = a as u64 * 11;
                let scale = if c & 1 == 0 { 0xffff } else { u64::MAX / 512 };
                let values: Vec<u64> = (0..n).map(|i| value(b as u64, i) % scale).collect();
                let total = values.iter().try_fold(0u64, |t, v| t.checked_add(*v));
                match FrozenPrefixSums::from_slice(&mut arena, &values, w) {
                    Ok(sums) => {
                        let total = total.expect("overflow must be refused");
                        assert_eq!((sums.len(), sums.total()), (n, total));
                        let mut prefix = vec![0u64];
                        for v in &values {
                            prefix.push(prefix.last().unwrap() + v);
                        }
                        let mut ends: Vec<u64> =
                            (0..32).map(|i| value(c as u64, i) % (n + 1)).collect();
                        ends.sort_unstable();
                        let mut out = vec![0; ends.len()];
                        sums.prefix_many(&arena, &ends, &mut out, w).unwrap();
                        for (e, got) in ends.iter().zip(&out) {
                            assert_eq!(*got, prefix[*e as usize]);
                            assert_eq!(sums.prefix(&arena, *e, w).unwrap(), prefix[*e as usize]);
                        }
                        for pair in ends.windows(2) {
                            assert_eq!(
                                sums.sum(&arena, pair[0], pair[1], w).unwrap(),
                                prefix[pair[1] as usize] - prefix[pair[0] as usize]
                            );
                        }
                        assert_eq!(sums.prefix(&arena, n + 1, w), Err(Error::Bounds));
                        assert_eq!(sums.sum(&arena, 0, n + 1, w), Err(Error::Bounds));
                        sums.retire(&mut arena).unwrap();
                    }
                    Err(error) => {
                        assert!(total.is_none(), "valid sums refused: {error:?}");
                        assert_eq!(error, Error::Overflow);
                    }
                }
            }
            17 => {
                let model: BTreeMap<u64, u32> =
                    (0..a as u64 * 23).map(|i| (value(b as u64, i) >> 40, i as u32)).collect();
                let map = FrozenSortedMap::<u64, u32>::build(
                    &mut arena,
                    model.iter().map(|(k, v)| (*k, *v)).collect(),
                    SortedBuildConfig::default(),
                    w,
                )
                .unwrap();
                assert_eq!(map.len(), model.len() as u64);
                let mut seen = Vec::new();
                let limit = c as usize * 9;
                let start = value(c as u64, 1) >> 40;
                let count = map
                    .scan(
                        &arena,
                        Some(&start),
                        limit,
                        |k, v| {
                            seen.push((k, v));
                            true
                        },
                        w,
                    )
                    .unwrap();
                let want: Vec<(u64, u32)> =
                    model.range(start..).take(limit).map(|(k, v)| (*k, *v)).collect();
                assert_eq!(seen, want);
                assert_eq!(count, want.len());
                let mut keys: Vec<u64> = model.keys().copied().take(64).collect();
                keys.extend((0..16).map(|i| value(c as u64, i + 7) >> 40));
                keys.sort_unstable();
                let mut out = vec![None; keys.len()];
                map.get_many(&arena, &keys, &mut out, w).unwrap();
                for (k, got) in keys.iter().zip(&out) {
                    assert_eq!(*got, model.get(k).copied());
                    assert_eq!(map.get(&arena, k, w).unwrap(), model.get(k).copied());
                }
                map.retire(&mut arena).unwrap();
                let duplicate = vec![(1u64, 1u32), (1, 2)];
                assert!(
                    FrozenSortedMap::<u64, u32>::build(&mut arena, duplicate, SortedBuildConfig::default(), w)
                        .is_err()
                );
                let descending = vec![(2u64, 1u32), (1, 2)];
                assert!(
                    FrozenSortedMap::<u64, u32>::from_sorted(&mut arena, descending, SortedBuildConfig::default(), w)
                        .is_err()
                );
            }
            18 => {
                let model: BTreeMap<u64, u32> =
                    (0..a as u64 * 17).map(|i| (value(b as u64, i), i as u32)).collect();
                let config = HashBuildConfig {
                    target_load_percent: 1 + c % 95,
                    seed: c as u64,
                    ..HashBuildConfig::default()
                };
                let map = FrozenHashMap::<u64, u32>::build(
                    &mut arena,
                    model.iter().map(|(k, v)| (*k, *v)).collect(),
                    config,
                    w,
                )
                .unwrap();
                assert_eq!(map.len(), model.len() as u64);
                let mut keys: Vec<u64> = model.keys().copied().take(96).collect();
                keys.extend((0..16).map(|i| value(c as u64 + 1, i)));
                let mut out = vec![None; keys.len()];
                map.get_many(&arena, &keys, &mut out, w).unwrap();
                for (k, got) in keys.iter().zip(&out) {
                    assert_eq!(*got, model.get(k).copied(), "hash get_many");
                    assert_eq!(map.get(&arena, k, w).unwrap(), model.get(k).copied());
                    assert_eq!(map.contains_key(&arena, k, w).unwrap(), model.contains_key(k));
                }
                map.retire(&mut arena).unwrap();
            }
            _ => {}
        }
        if crate::full_check(step) {
            s.check(&arena, w);
        }
    }
    s.check(&arena, w);
    let State { vec, wide, slots, foreign, bits, .. } = s;
    vec.retire(&mut arena).unwrap();
    wide.retire(&mut arena).unwrap();
    slots.retire(&mut arena).unwrap();
    foreign.retire(&mut arena).unwrap();
    bits.retire(&mut arena).unwrap();
    assert_eq!(arena.root().allocated_blocks(), 0);
    coverage
}
