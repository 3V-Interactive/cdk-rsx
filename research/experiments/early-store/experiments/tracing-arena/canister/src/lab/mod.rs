//! Once-bound opaque module; all probe behavior and private publications stay here.
pub mod memory;
use cdk_rsx_store::{
    Bindings, Error, Result,
    binding::{Access, Memory, MutAccess},
};
use memory::current as Mem;
use tracing_arena_experiment::durable::{ArenaHandle, LocalId, Node, Word};
#[derive(Bindings)]
pub struct Lab {
    memory: Memory<Mem::State>,
}
impl<A: Access> LabView<'_, A> {
    pub fn inspect(&self) -> Result<Vec<u64>> {
        let saved = self.memory.get()?;
        self.memory.service(&saved.heap).read(|r| {
            let s = r.snapshot();
            let mut v = vec![
                saved.scenario as u64,
                saved.marker,
                s.phase,
                s.epoch,
                s.live,
                s.allocated_slots,
                s.allocations,
                s.freed,
                s.cycles,
                s.work_units,
                s.references,
                s.rescans,
                s.dirty_sources,
                s.grey,
                s.dirty,
                s.active as u64,
                s.active_cursor,
                s.root_cursor,
                s.sweep_cursor,
                s.roots,
            ];
            v.extend(
                saved
                    .captured
                    .map(|word| u64::from(r.is_allocated_word(word))),
            );
            if s.roots > 0 {
                if let Some(head) = r.root_at::<Node>(0)? {
                    v.extend(r.with(head, |n| {
                        [n.value, n.left.diagnostic_word(), n.right.diagnostic_word()]
                    })?);
                } else {
                    v.extend([0; 3]);
                }
            } else {
                v.extend([0; 3]);
            }
            Ok(v)
        })
    }
    pub fn digest(&self) -> Result<u64> {
        self.memory.heap()?.read(|r| Ok(r.audit_digest()))
    }
    pub fn target_value(&self) -> Result<u64> {
        let saved = self.memory.get()?;
        self.memory.service(&saved.heap).read(|r| {
            if !r.is_allocated_word(saved.captured[2]) {
                return Ok(u64::MAX);
            }
            // SAFETY: slot2 was captured from a Word of this exact heap by setup;
            // replacing the heap also replaces these private diagnostics.
            let id = unsafe { LocalId::from_saved_word(saved.captured[2]) };
            let target = unsafe { r.resolve::<Word>(id) }?;
            r.with(target, |w| w.0)
        })
    }
}
impl<A: MutAccess> LabView<'_, A> {
    pub fn setup(&self, scenario: u8) -> Result<()> {
        if !(1..=3).contains(&scenario) {
            return Err(Error::InvalidInput("tracing scenario"));
        }
        let heap = self.memory.create(|w| ArenaHandle::new(w))?;
        let captured = self.memory.service(&heap).command(|f| {
            if scenario == 1 {
                let shared = f.allocate_word(41)?;
                let sid = f.link(shared)?;
                // SAFETY: all pointer words are checked same-heap links.
                let a = unsafe {
                    f.allocate(Node {
                        value: 1,
                        left: LocalId::NULL,
                        right: sid,
                    })
                }?;
                let b = unsafe {
                    f.allocate(Node {
                        value: 2,
                        left: f.link(a)?,
                        right: sid,
                    })
                }?;
                let bid = f.link(b)?;
                unsafe { f.edit(a, |n| n.left = bid) }?;
                f.add_root(a)?;
                Ok([
                    f.link(a)?.diagnostic_word(),
                    bid.diagnostic_word(),
                    sid.diagnostic_word(),
                    0,
                ])
            } else {
                let head = unsafe {
                    f.allocate(Node {
                        value: 7,
                        left: LocalId::NULL,
                        right: LocalId::NULL,
                    })
                }?;
                let dead = if scenario == 3 {
                    Some(f.allocate_word(0)?)
                } else {
                    None
                };
                let target = f.allocate_word(77)?;
                f.add_root(head)?;
                Ok([
                    f.link(head)?.diagnostic_word(),
                    dead.map(|d| f.link(d).unwrap().diagnostic_word())
                        .unwrap_or(0),
                    f.link(target)?.diagnostic_word(),
                    0,
                ])
            }
        })?;
        self.memory.set_heap(heap)?;
        self.memory.set_captured(captured)?;
        self.memory.set_scenario(scenario)?;
        self.memory.set_marker(0)
    }
    pub fn start(&self) -> Result<()> {
        self.memory.heap()?.start_cycle()
    }
    pub fn collect(&self, budget: u32) -> Result<u64> {
        self.memory
            .heap()?
            .collect(budget.min(128) as usize)
            .map(|n| n as u64)
    }
    pub fn link_target(&self) -> Result<()> {
        let saved = self.memory.get()?;
        self.memory.service(&saved.heap).command(|f| {
            let head = f.root_at::<Node>(0)?.ok_or(Error::NotFound)?;
            // SAFETY: captured target was constructed by this same heap setup.
            let target = unsafe {
                f.reader()
                    .resolve::<Word>(LocalId::from_saved_word(saved.captured[2]))
            }?;
            let id = f.link(target)?;
            unsafe { f.edit(head, |n| n.left = id) }?;
            Ok(())
        })
    }
    pub fn clear(&self) -> Result<()> {
        self.memory.heap()?.command(|f| {
            f.clear_roots();
            Ok(())
        })
    }
    pub fn replace(&self) -> Result<()> {
        let id = self.memory.heap()?.command(|f| {
            let head = unsafe {
                f.allocate(Node {
                    value: 999,
                    left: LocalId::NULL,
                    right: LocalId::NULL,
                })
            }?;
            f.set_root_at(0, Some(head))?;
            Ok(f.link(head)?.diagnostic_word())
        })?;
        let mut captured = self.memory.captured()?;
        captured[3] = id;
        self.memory.set_captured(captured)
    }
    pub fn late_mutations(&self) -> Result<()> {
        self.clear()?;
        for _ in 0..3 {
            if self.memory.heap()?.read(|r| Ok(r.snapshot().idle()))? {
                self.start()?;
            }
            for _ in 0..1024 {
                self.collect(128)?;
                if self.memory.heap()?.read(|r| Ok(r.snapshot().idle()))? {
                    break;
                }
            }
            if self.memory.heap()?.read(|r| Ok(r.snapshot().live == 0))? {
                break;
            }
        }
        if self.memory.heap()?.read(|r| Ok(r.snapshot().live != 0))? {
            return Err(Error::Corrupt("tracing late-trap drain"));
        }
        self.replace()?;
        self.start()?;
        self.collect(3)?;
        self.memory.set_marker(1234)
    }
}
