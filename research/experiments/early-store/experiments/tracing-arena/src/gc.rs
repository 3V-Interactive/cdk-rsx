//! Bounded nonmoving tracing. Per-object dirty publication replaces edge accounting.
use crate::{
    arena::{Arena, Error, ObjectId, Result},
    trace::TypeDescriptor,
};
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Idle,
    Roots,
    Mark,
    Sweep,
}

#[derive(Clone, Debug, Default)]
pub struct Counters {
    pub cycles: u64,
    pub work_units: u64,
    pub roots: u64,
    pub dirty_sources: u64,
    pub objects_started: u64,
    pub objects_completed: u64,
    pub references_read: u64,
    pub rescans: u64,
    pub swept_slots: u64,
    pub freed_objects: u64,
    pub freed_payload_bytes: u64,
    pub peak_frontier: usize,
}

#[derive(Clone, Copy, Debug)]
struct Active {
    object: ObjectId,
    cursor: u64,
    descriptor: TypeDescriptor,
    bytes: u64,
}

#[derive(Debug)]
pub struct Collector {
    epoch: u64,
    arena_identity: Option<u64>,
    phase: Phase,
    root_cursor: usize,
    grey: VecDeque<ObjectId>,
    active: Option<Active>,
    sweep_cursor: usize,
    pub counters: Counters,
}

#[derive(Clone, Copy, Debug)]
pub struct Progress {
    pub phase: Phase,
    pub work_units: usize,
    pub frontier: usize,
    pub cycle_complete: bool,
}

impl Collector {
    pub fn new() -> Self {
        Self {
            epoch: 0,
            arena_identity: None,
            phase: Phase::Idle,
            root_cursor: 0,
            grey: VecDeque::new(),
            active: None,
            sweep_cursor: 0,
            counters: Counters::default(),
        }
    }
    pub fn phase(&self) -> Phase {
        self.phase
    }
    pub fn epoch(&self) -> u64 {
        self.epoch
    }
    pub fn start(&mut self, arena: &mut Arena) -> Result<()> {
        if self.phase != Phase::Idle {
            return Err(Error::Corrupt("collector already active"));
        }
        let (identity, epoch) = arena.gc_begin_cycle()?;
        self.arena_identity = Some(identity);
        self.epoch = epoch;
        self.phase = Phase::Roots;
        self.root_cursor = 0;
        self.sweep_cursor = 0;
        self.grey.clear();
        self.active = None;
        Ok(())
    }
    fn enqueue(&mut self, id: ObjectId) {
        self.grey.push_back(id);
        self.counters.peak_frontier = self
            .counters
            .peak_frontier
            .max(self.grey.len() + usize::from(self.active.is_some()));
    }
    /// Marking an ordinary child does not dirty an already grey object.
    fn shade(&mut self, arena: &mut Arena, id: ObjectId) -> Result<()> {
        if id.is_null() {
            return Ok(());
        }
        let (epoch, _) = arena.gc_mark(id)?;
        if epoch != self.epoch {
            arena.gc_set_mark(id, self.epoch, false)?;
            arena.gc_set_rescan(id, false)?;
            self.enqueue(id);
        }
        Ok(())
    }
    fn dirty(&mut self, arena: &mut Arena, id: ObjectId) -> Result<()> {
        if id.is_null() {
            return Ok(());
        }
        let (epoch, black) = match arena.gc_mark(id) {
            Ok(value) => value,
            Err(Error::Stale) => return Ok(()),
            Err(error) => return Err(error),
        };
        if epoch != self.epoch || black {
            arena.gc_set_mark(id, self.epoch, false)?;
            arena.gc_set_rescan(id, false)?;
            self.enqueue(id);
        } else {
            // A write may have changed an earlier field of the active grey object.
            arena.gc_set_rescan(id, true)?;
        }
        if self.phase == Phase::Sweep {
            self.phase = Phase::Mark;
        }
        Ok(())
    }
    pub fn step(&mut self, arena: &mut Arena, budget: usize) -> Result<Progress> {
        if self.phase != Phase::Idle {
            arena.gc_check_cycle(
                self.arena_identity
                    .ok_or(Error::Corrupt("missing collector claim"))?,
                self.epoch,
            )?;
        }
        let mut spent = 0;
        while self.phase != Phase::Idle && spent < budget {
            // Do not free while any published mutation awaits its barrier processing.
            if let Some(id) = arena.gc_pop_dirty() {
                self.dirty(arena, id)?;
                self.counters.dirty_sources += 1;
                spent += 1;
                continue;
            }
            match self.phase {
                Phase::Idle => unreachable!(),
                Phase::Roots => {
                    if self.root_cursor < arena.gc_root_count() {
                        if let Some(root) = arena.gc_root_at(self.root_cursor) {
                            self.shade(arena, root)?;
                        }
                        self.root_cursor += 1;
                        self.counters.roots += 1;
                        spent += 1;
                    } else {
                        self.phase = Phase::Mark;
                    }
                }
                Phase::Mark => {
                    if let Some(mut active) = self.active {
                        if let Some(offset) =
                            active.descriptor.link_offset(active.cursor, active.bytes)?
                        {
                            let child = arena.gc_read_link(active.object, offset)?;
                            self.shade(arena, child)?;
                            active.cursor = active.cursor.checked_add(1).ok_or(Error::Capacity)?;
                            self.active = Some(active);
                            self.counters.references_read += 1;
                        } else if arena.gc_rescan(active.object)? {
                            arena.gc_set_rescan(active.object, false)?;
                            active.cursor = 0;
                            self.active = Some(active);
                            self.counters.rescans += 1;
                        } else {
                            arena.gc_set_mark(active.object, self.epoch, true)?;
                            self.active = None;
                            self.counters.objects_completed += 1;
                        }
                        spent += 1;
                    } else if let Some(id) = self.grey.pop_front() {
                        let (epoch, black) = arena.gc_mark(id)?;
                        if epoch == self.epoch && !black {
                            let descriptor = arena.gc_descriptor(arena.gc_type(id)?)?;
                            let bytes = arena.gc_payload_len(id)?;
                            descriptor.validate_payload(bytes)?;
                            self.active = Some(Active {
                                object: id,
                                cursor: 0,
                                descriptor,
                                bytes,
                            });
                            self.counters.objects_started += 1;
                        }
                        spent += 1;
                    } else {
                        self.phase = Phase::Sweep;
                    }
                }
                Phase::Sweep => {
                    if self.sweep_cursor < arena.gc_slot_count() {
                        if let Some(id) = arena.gc_object_at(self.sweep_cursor) {
                            if arena.gc_mark(id)?.0 != self.epoch {
                                let bytes = arena.gc_payload_len(id)?;
                                arena.gc_free(id)?;
                                self.counters.freed_objects += 1;
                                self.counters.freed_payload_bytes += bytes;
                            }
                        }
                        self.sweep_cursor += 1;
                        self.counters.swept_slots += 1;
                        spent += 1;
                    } else {
                        arena.gc_end_cycle(
                            self.arena_identity
                                .ok_or(Error::Corrupt("missing collector claim"))?,
                            self.epoch,
                        )?;
                        self.phase = Phase::Idle;
                        self.counters.cycles += 1;
                        spent += 1;
                    }
                }
            }
        }
        self.counters.work_units += spent as u64;
        Ok(Progress {
            phase: self.phase,
            work_units: spent,
            frontier: self.grey.len() + usize::from(self.active.is_some()),
            cycle_complete: self.phase == Phase::Idle,
        })
    }
    /// Native comparison convenience: all slices remain charged in counters/timing.
    pub fn complete(&mut self, arena: &mut Arena, budget: usize) -> Result<()> {
        if budget == 0 {
            return Err(Error::Corrupt("zero collector progress budget"));
        }
        if self.phase == Phase::Idle {
            self.start(arena)?;
        }
        while !self.step(arena, budget)?.cycle_complete {}
        Ok(())
    }
}

impl Default for Collector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::{ArenaValue, Frame, Handle};
    // SAFETY: these mechanism tests create all pointer words with the same
    // admitted module frame and publish only still-live local objects.
    fn allocate<T: ArenaValue>(f: &mut Frame<'_>, value: T) -> Result<Handle<T>> {
        unsafe { f.allocate(value) }
    }
    fn edit<T: ArenaValue, R>(
        f: &mut Frame<'_>,
        handle: Handle<T>,
        run: impl for<'loan> FnOnce(&'loan mut T) -> R,
    ) -> Result<R> {
        unsafe { f.edit(handle, run) }
    }

    #[repr(C)]
    #[derive(Clone, Copy, Debug)]
    struct Leaf {
        value: u64,
    }
    #[repr(C)]
    #[derive(Clone, Copy, Debug)]
    struct Node {
        left: ObjectId,
        right: ObjectId,
        third: ObjectId,
        value: u64,
    }
    // SAFETY: no padding, pointers or Drop; all words are initialized and the
    // exact table below includes all local object words. Test publications use
    // only this arena/module's currently allocated links.
    unsafe impl ArenaValue for Leaf {
        const TYPE_ID: u32 = 0;
        unsafe fn write(self, target: *mut u8) {
            unsafe { target.cast::<Self>().write(self) }
        }
    }
    unsafe impl ArenaValue for Node {
        const TYPE_ID: u32 = 1;
        unsafe fn write(self, target: *mut u8) {
            unsafe { target.cast::<Self>().write(self) }
        }
    }
    static TYPES: [TypeDescriptor; 4] = [
        TypeDescriptor::leaf("leaf", Some(8), 8),
        TypeDescriptor::record("node", 32, 8, &[0, 8, 16]),
        TypeDescriptor::leaf("blob", None, 8),
        TypeDescriptor::array("link-and-scalar", 16, 8, &[0]),
    ];
    fn node(value: u64) -> Node {
        Node {
            left: ObjectId::NULL,
            right: ObjectId::NULL,
            third: ObjectId::NULL,
            value,
        }
    }
    fn finish(gc: &mut Collector, arena: &mut Arena, budget: usize) {
        let before = gc.counters.work_units;
        let mut turns = 0;
        loop {
            let p = gc.step(arena, budget).unwrap();
            assert!(p.work_units <= budget);
            turns += 1;
            assert!(turns < 100_000, "collector failed to make bounded progress");
            if p.cycle_complete {
                break;
            }
        }
        assert!(gc.counters.work_units >= before);
    }
    #[test]
    fn aliases_survive_and_unreachable_cycle_is_collected() -> Result<()> {
        let mut arena = Arena::new(&TYPES)?;
        let module = arena.new_module()?;
        let (root, a, b, shared) = arena.command(module, |f| {
            let shared = allocate(f, Leaf { value: 41 })?;
            let a = allocate(f, node(1))?;
            let b = allocate(f, node(2))?;
            let sa = f.link(shared)?;
            let ia = f.link(a)?;
            let ib = f.link(b)?;
            edit(f, a, |n| {
                n.left = ib;
                n.third = sa;
            })?;
            edit(f, b, |n| {
                n.right = ia;
                n.third = sa;
            })?;
            Ok((f.add_root(a)?, a, b, shared))
        })?;
        let mut gc = Collector::new();
        gc.complete(&mut arena, 1)?;
        assert_eq!(arena.stats().live_objects, 3);
        arena.command(module, |f| {
            assert_eq!(f.with(shared, |v| v.value)?, 41);
            f.set_root(root, None)
        })?;
        gc.complete(&mut arena, 1)?;
        assert_eq!(arena.stats().live_objects, 0);
        assert_eq!(
            arena.command(module, |f| f.with(a, |_| ())),
            Err(Error::Stale)
        );
        assert_eq!(
            arena.command(module, |f| f.with(b, |_| ())),
            Err(Error::Stale)
        );
        assert_eq!(
            arena.command(module, |f| f.with(shared, |_| ())),
            Err(Error::Stale)
        );
        Ok(())
    }
    #[test]
    fn write_to_scanned_prefix_of_grey_object_replays_it() -> Result<()> {
        let mut arena = Arena::new(&TYPES)?;
        let module = arena.new_module()?;
        let (root, target, target_id) = arena.command(module, |f| {
            let root = allocate(f, node(1))?;
            let target = allocate(f, Leaf { value: 99 })?;
            f.add_root(root)?;
            Ok((root, target, f.link(target)?))
        })?;
        let mut gc = Collector::new();
        gc.start(&mut arena)?;
        while gc.counters.references_read == 0 {
            gc.step(&mut arena, 1)?;
        }
        assert!(gc.active.is_some());
        arena.command(module, |f| edit(f, root, |n| n.left = target_id))?;
        finish(&mut gc, &mut arena, 1);
        assert!(gc.counters.rescans > 0);
        assert_eq!(arena.stats().live_objects, 2);
        assert_eq!(arena.command(module, |f| f.with(target, |n| n.value))?, 99);
        Ok(())
    }
    #[test]
    fn black_source_write_during_sweep_marks_before_more_frees() -> Result<()> {
        let mut arena = Arena::new(&TYPES)?;
        let module = arena.new_module()?;
        let (root, dead, target, target_id) = arena.command(module, |f| {
            let root = allocate(f, node(1))?;
            let dead = allocate(f, Leaf { value: 0 })?;
            let target = allocate(f, Leaf { value: 77 })?;
            f.add_root(root)?;
            Ok((root, dead, target, f.link(target)?))
        })?;
        let mut gc = Collector::new();
        gc.start(&mut arena)?;
        while gc.phase() != Phase::Sweep {
            gc.step(&mut arena, 1)?;
        }
        let saved_cursor = gc.sweep_cursor;
        assert!(saved_cursor <= 1);
        arena.command(module, |f| edit(f, root, |n| n.left = target_id))?;
        gc.step(&mut arena, 1)?;
        assert_eq!(gc.phase(), Phase::Mark);
        assert_eq!(gc.sweep_cursor, saved_cursor);
        finish(&mut gc, &mut arena, 1);
        assert_eq!(arena.stats().live_objects, 2);
        assert_eq!(arena.command(module, |f| f.with(target, |n| n.value))?, 77);
        assert_eq!(
            arena.command(module, |f| f.with(dead, |_| ())),
            Err(Error::Stale)
        );
        Ok(())
    }
    #[test]
    fn stable_root_slots_do_not_skip_survivor_after_removal() -> Result<()> {
        let mut arena = Arena::new(&TYPES)?;
        let module = arena.new_module()?;
        let (first, last, survivor) = arena.command(module, |f| {
            let a = allocate(f, Leaf { value: 1 })?;
            let b = allocate(f, Leaf { value: 2 })?;
            let c = allocate(f, Leaf { value: 3 })?;
            let first = f.add_root(a)?;
            f.add_root(b)?;
            let last = f.add_root(c)?;
            Ok((first, last, c))
        })?;
        let mut gc = Collector::new();
        gc.start(&mut arena)?;
        gc.step(&mut arena, 1)?;
        assert_eq!(gc.root_cursor, 1);
        arena.command(module, |f| f.set_root(first, None))?;
        finish(&mut gc, &mut arena, 1);
        assert_eq!(arena.command(module, |f| f.with(survivor, |n| n.value))?, 3);
        assert!(arena.command(module, |f| f.root(last))?.is_some());
        Ok(())
    }
    #[test]
    fn root_birth_during_sweep_is_not_lost_and_stale_id_cannot_reuse() -> Result<()> {
        let mut arena = Arena::new(&TYPES)?;
        let module = arena.new_module()?;
        let dead = arena.command(module, |f| allocate(f, Leaf { value: 0 }))?;
        let mut gc = Collector::new();
        gc.start(&mut arena)?;
        while gc.phase() != Phase::Sweep {
            gc.step(&mut arena, 1)?;
        }
        let (born, root) = arena.command(module, |f| {
            let born = allocate(f, Leaf { value: 5 })?;
            Ok((born, f.add_root(born)?))
        })?;
        finish(&mut gc, &mut arena, 1);
        assert_eq!(arena.command(module, |f| f.with(born, |n| n.value))?, 5);
        assert_eq!(
            arena.command(module, |f| f.with(dead, |_| ())),
            Err(Error::Stale)
        );
        arena.command(module, |f| f.set_root(root, None))?;
        gc.complete(&mut arena, 1)?;
        assert_eq!(arena.stats().live_objects, 0);
        let replacement = arena.command(module, |f| allocate(f, Leaf { value: 8 }))?;
        assert_eq!(
            arena.command(module, |f| f.with(dead, |_| ())),
            Err(Error::Stale)
        );
        assert_eq!(
            arena.command(module, |f| f.with(replacement, |n| n.value))?,
            8
        );
        Ok(())
    }
    #[test]
    fn variable_array_scans_each_pointer_with_aliases_at_budget_one() -> Result<()> {
        const ELEMENTS: usize = 257;
        const CHILDREN: usize = 7;
        let mut arena = Arena::new(&TYPES)?;
        let module = arena.new_module()?;
        let (root, children) = arena.command(module, |f| {
            let mut children = Vec::new();
            for value in 0..CHILDREN {
                children.push(f.allocate_leaf(Leaf {
                    value: value as u64,
                })?);
            }
            let mut bytes = vec![0xff; ELEMENTS * 16];
            for index in 0..ELEMENTS {
                let id = f.link(children[index % CHILDREN])?;
                // SAFETY: ObjectId is an initialized repr(transparent) u64.
                // The other eight bytes are non-pointer scalars deliberately
                // resembling invalid IDs, and are omitted by this descriptor.
                let encoded =
                    unsafe { std::slice::from_raw_parts((&id as *const ObjectId).cast::<u8>(), 8) };
                bytes[index * 16..index * 16 + 8].copy_from_slice(encoded);
            }
            // SAFETY: exact 16-byte elements, with one live same-module link
            // at offset zero and one fully initialized non-pointer scalar.
            let array = unsafe { f.allocate_raw(3, &bytes) }?;
            Ok((f.add_root(array)?, children))
        })?;
        let mut gc = Collector::new();
        gc.start(&mut arena)?;
        finish(&mut gc, &mut arena, 1);
        assert_eq!(gc.counters.references_read, ELEMENTS as u64);
        assert_eq!(gc.counters.objects_completed, (CHILDREN + 1) as u64);
        assert_eq!(arena.live_object_count(), CHILDREN + 1);
        arena.command(module, |f| {
            for (value, child) in children.iter().copied().enumerate() {
                assert_eq!(f.with(child, |leaf| leaf.value)?, value as u64);
            }
            f.set_root(root, None)
        })?;
        gc.complete(&mut arena, 1)?;
        assert_eq!(arena.live_object_count(), 0);
        assert_eq!(gc.counters.freed_objects, (CHILDREN + 1) as u64);
        assert_eq!(
            arena.command(module, |f| f.with(children[0], |_| ())),
            Err(Error::Stale)
        );
        Ok(())
    }
    #[test]
    fn large_pointer_free_blob_skips_payload_and_fully_collects() -> Result<()> {
        const BYTES: usize = 1024 * 1024 + 1;
        let mut arena = Arena::new(&TYPES)?;
        let module = arena.new_module()?;
        let bytes = vec![0xa5; BYTES];
        let (blob, root) = arena.command(module, |f| {
            let blob = f.allocate_blob(2, &bytes)?;
            Ok((blob, f.add_root(blob)?))
        })?;
        let mut gc = Collector::new();
        gc.complete(&mut arena, 1)?;
        assert_eq!(gc.counters.references_read, 0);
        assert_eq!(gc.counters.objects_completed, 1);
        assert!(
            gc.counters.work_units <= 8,
            "leaf work must not scale with bytes"
        );
        arena.command(module, |f| {
            assert_eq!(
                f.with_blob(blob, |b| (b.len(), b[0], b[BYTES - 1]))?,
                (BYTES, 0xa5, 0xa5)
            );
            f.set_root(root, None)
        })?;
        gc.complete(&mut arena, 1)?;
        assert_eq!(arena.live_object_count(), 0);
        assert_eq!(gc.counters.references_read, 0);
        assert_eq!(gc.counters.freed_payload_bytes, BYTES as u64);
        assert_eq!(
            arena.command(module, |f| f.with_blob(blob, |_| ())),
            Err(Error::Stale)
        );
        Ok(())
    }
}

#[cfg(test)]
mod authority_tests {
    use super::*;
    use crate::arena::ArenaValue;
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Word(u64);
    // SAFETY: one initialized scalar and no links/padding.
    unsafe impl ArenaValue for Word {
        const TYPE_ID: u32 = 0;
        unsafe fn write(self, p: *mut u8) {
            unsafe { p.cast::<Self>().write(self) }
        }
    }
    static TYPES: [TypeDescriptor; 1] = [TypeDescriptor::leaf("word", Some(8), 8)];
    #[test]
    fn collector_claim_is_arena_bound_unique_and_epoch_monotonic() -> Result<()> {
        let mut a = Arena::new(&TYPES)?;
        let mut b = Arena::new(&TYPES)?;
        let module = a.new_module()?;
        let live = a.command(module, |f| {
            let live = f.allocate_leaf(Word(77))?;
            f.add_root(live)?;
            Ok(live)
        })?;
        let mut first = Collector::new();
        let mut second = Collector::new();
        first.start(&mut a)?;
        assert!(second.start(&mut a).is_err());
        assert!(first.step(&mut b, 1).is_err());
        first.complete(&mut a, 1)?;
        let epoch = first.epoch();
        second.start(&mut a)?;
        assert!(second.epoch() > epoch);
        assert!(first.start(&mut a).is_err());
        second.complete(&mut a, 1)?;
        assert_eq!(a.command(module, |f| f.with(live, |v| v.0))?, 77);
        Ok(())
    }
    #[test]
    fn floating_newborn_needs_another_cycle_and_is_counted() -> Result<()> {
        let mut a = Arena::new(&TYPES)?;
        let module = a.new_module()?;
        let mut gc = Collector::new();
        gc.start(&mut a)?;
        let born = a.command(module, |f| f.allocate_leaf(Word(9)))?;
        gc.complete(&mut a, 1)?;
        assert_eq!(
            a.stats().live_objects,
            1,
            "active-cycle newborn floats for this cycle"
        );
        assert_eq!(gc.counters.cycles, 1);
        gc.complete(&mut a, 1)?;
        assert_eq!(a.stats().live_objects, 0);
        assert_eq!(gc.counters.cycles, 2);
        assert_eq!(gc.counters.freed_objects, 1);
        assert_eq!(
            a.command(module, |f| f.with(born, |_| ())),
            Err(Error::Stale)
        );
        Ok(())
    }
}
