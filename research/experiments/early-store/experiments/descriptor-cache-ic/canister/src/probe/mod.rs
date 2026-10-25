//! Test operations and diagnostic copies stay inside the memory-owning module.
pub mod memory;
use crate::api::Snapshot;
use cdk_rsx_store::{
    Bindings, Error, Native, ResourceId, Result, Retained, StoreRead, StoreWrite,
    binding::{Access, Memory, MutAccess},
    retained::{Cell, ValueSlot},
};
use memory::current as Mem;
use std::cell::RefCell;

// These copies deliberately do not retain persistent state. They exercise the
// documented stale-handle boundary and are reset with ordinary Rust startup.
thread_local! {
    static CACHE_STALE: RefCell<Option<Cell<u64>>> = const { RefCell::new(None) };
    static DETACHED: RefCell<Option<(Mem::DocumentSlot, Mem::LargeSlot)>> = const { RefCell::new(None) };
}

fn references<T: Retained>(value: &T) -> Vec<ResourceId> {
    let mut ids = Vec::new();
    value.visit_references(&mut |id| ids.push(id));
    ids
}
fn identity(id: ResourceId) -> (u64, u64) {
    (id.slot(), id.serial())
}
fn stale<T>(result: Result<T>) -> bool {
    matches!(
        result,
        Err(Error::Retired | Error::StaleHandle | Error::NotFound)
    )
}

#[derive(Bindings)]
pub struct Probe {
    memory: Memory<Mem::Memory>,
}

impl<A: Access> ProbeView<'_, A> {
    pub fn snapshot(&self) -> Result<Snapshot> {
        let head = self.memory.head()?.get()?;
        let document = head
            .documents()
            .iter()
            .flatten()
            .next()
            .copied()
            .map(|slot| self.memory.service(&slot).get())
            .transpose()?;
        let child_values = document
            .as_ref()
            .map(|doc| {
                doc.children
                    .iter()
                    .map(|child| self.memory.bind(*child).get())
                    .collect::<Result<Vec<_>>>()
            })
            .transpose()?
            .unwrap_or_default();
        let fallback = head
            .large()
            .iter()
            .flatten()
            .next()
            .copied()
            .map(|slot| self.memory.service(&slot).get())
            .transpose()?;
        let scalar = self.memory.scalar()?.get()?;
        Ok(Snapshot {
            document_bytes: document
                .as_ref()
                .map(|doc| doc.bytes.as_slice().to_vec())
                .unwrap_or_default(),
            document_counter: document.as_ref().map(|doc| doc.counter as u64),
            child_values,
            child_ids: document
                .as_ref()
                .map(|doc| {
                    doc.children
                        .iter()
                        .map(|child| identity(child.id()))
                        .collect()
                })
                .unwrap_or_default(),
            document_copies: head.documents().iter().flatten().count() as u32,
            fallback_copies: head.large().iter().flatten().count() as u32,
            fallback_sum: fallback
                .map(|bytes| bytes.iter().map(|byte| *byte as u64).sum())
                .unwrap_or(0),
            fallback_edges: head
                .large()
                .iter()
                .flatten()
                .flat_map(references)
                .map(identity)
                .collect(),
            scalar: self.memory.service(&scalar).get()?,
        })
    }
    pub fn stale_copies_reject(&self) -> Result<(bool, bool)> {
        DETACHED.with_borrow(|saved| {
            let (document, large) = saved.ok_or(Error::NotFound)?;
            Ok((
                stale(self.memory.service(&document).get()),
                stale(self.memory.service(&large).get()),
            ))
        })
    }
}
impl<A: MutAccess> ProbeView<'_, A> {
    pub fn populate(&self, seed: u64) -> Result<()> {
        let (document, large, scalar) = self.memory.create(|tx| {
            let child = Cell::new(tx, seed + 100)?;
            let document = ValueSlot::new(
                tx,
                Mem::Document {
                    bytes: vec![seed as u8; 4096].try_into()?,
                    children: [child; 2],
                    counter: seed as _,
                },
            )?;
            Ok((
                document,
                ValueSlot::new(tx, [seed as u8; 65536])?,
                ValueSlot::new(tx, seed)?,
            ))
        })?;
        self.memory.head()?.set(Mem::Head {
            document_left: Some(document),
            document_right: Some(document),
            large_left: Some(large),
            large_right: Some(large),
        })?;
        self.memory.scalar()?.set(scalar)
    }
    pub fn detach_one(&self) -> Result<()> {
        self.memory.head()?.edit(|head| {
            head.document_left = None;
            head.large_left = None;
            Ok(())
        })
    }
    pub fn move_last(&self) -> Result<()> {
        let mut head = self.memory.head()?.get()?;
        let document = head.document_right.take().ok_or(Error::NotFound)?;
        let large = head.large_right.take().ok_or(Error::NotFound)?;
        self.memory.head()?.set(head)?;
        // Last owning occurrences are detached but valid until Write finalizes.
        self.memory.service(&document).get()?;
        self.memory.service(&large).get()?;
        head.document_left = Some(document);
        head.large_left = Some(large);
        self.memory.head()?.set(head)
    }
    pub fn set_scalar(&self, value: u64) -> Result<()> {
        let slot = self.memory.create(|tx| ValueSlot::new(tx, value))?;
        self.memory.scalar()?.set(slot)
    }
    pub fn audit(&self) -> Result<(u64, u64)> {
        let head = self.memory.head()?.get()?;
        let document = head
            .documents()
            .iter()
            .flatten()
            .next()
            .copied()
            .ok_or(Error::NotFound)?;
        let document = self.memory.service(&document).get()?;
        let large = head
            .large()
            .iter()
            .flatten()
            .next()
            .copied()
            .ok_or(Error::NotFound)?;
        let fallback = references(&large)[0];
        self.memory.create(|tx| {
            Ok((
                tx.inbound_refs(document.children[0].id())?,
                tx.inbound_refs(fallback)?,
            ))
        })
    }
    pub fn drop_all(&self) -> Result<()> {
        let head = self.memory.head()?.get()?;
        let document = head
            .documents()
            .iter()
            .flatten()
            .next()
            .copied()
            .ok_or(Error::NotFound)?;
        let large = head
            .large()
            .iter()
            .flatten()
            .next()
            .copied()
            .ok_or(Error::NotFound)?;
        DETACHED.with_borrow_mut(|saved| *saved = Some((document, large)));
        self.memory.head()?.set(Mem::Head::default())
    }
    pub fn discard_batch(&self, count: u32) -> Result<()> {
        if count > 32 {
            return Err(Error::Bounds);
        }
        self.memory.create(|tx| {
            for byte in 0..count {
                let payload = Mem::LargeSlot::new(tx, [byte as u8; 65536])?;
                let holder = Cell::new(tx, payload)?;
                // Trusted fixture disposal of a just-created detached root;
                // outgoing ValueSlot payload work remains ordinary bounded reclaim.
                tx.dispose(holder.id())?;
            }
            Ok(())
        })
    }
}

pub fn layout() -> (u64, u64, u64, bool, bool, bool) {
    (
        size_of::<<Mem::Document as Native>::Slot>() as u64,
        size_of::<Mem::DocumentSlot>() as u64,
        size_of::<Mem::LargeSlot>() as u64,
        size_of::<<Mem::Document as Native>::Slot>() <= 128,
        size_of::<<[u8; 65536] as Native>::Slot>() <= 8,
        size_of::<<u64 as Native>::Slot>() <= 8,
    )
}

// Trusted, bounded fixture infrastructure for descriptor coherence. The raw
// replacement keeps Cell<u64>'s exact typed bytes and ordinary Store publication.
impl<A: MutAccess> ProbeView<'_, A> {
    pub fn cache_prepare(&self) -> Result<Vec<u64>> {
        let cells = self.memory.create(|tx| {
            let mut cells = Vec::new();
            for index in 0..128 {
                cells.push(Cell::new(tx, index as u64)?);
            }
            cells
                .try_into()
                .map_err(|_| Error::Corrupt("fixture cell count"))
        })?;
        self.memory
            .cache_cells()?
            .set(Some(Mem::CacheTable { cells }))?;
        for a in 0..128 {
            for b in a + 1..128 {
                let x = cells[a].id();
                let y = cells[b].id();
                if x.slot() & 63 == y.slot() & 63 {
                    return Ok(vec![a as u64, b as u64, x.slot(), y.slot()]);
                }
            }
        }
        Err(Error::Corrupt("fixture lacks descriptor collision"))
    }
    pub fn cache_touch(&self, index: u32) -> Result<Vec<u64>> {
        let cell = self
            .memory
            .cache_cells()?
            .get()?
            .ok_or(Error::NotFound)?
            .cells
            .get(index as usize)
            .copied()
            .ok_or(Error::NotFound)?;
        let value = self.memory.bind(cell).get()?;
        self.memory.create(|tx| {
            let m = tx.meta(cell.id())?;
            let root = m.root.ok_or(Error::NotFound)?;
            Ok(vec![
                value,
                cell.id().slot(),
                cell.id().serial(),
                m.revision,
                root.offset,
                root.incarnation,
            ])
        })
    }
    pub fn cache_replace_root(&self, index: u32, value: u64) -> Result<Vec<u64>> {
        let cell = self
            .memory
            .cache_cells()?
            .get()?
            .ok_or(Error::NotFound)?
            .cells
            .get(index as usize)
            .copied()
            .ok_or(Error::NotFound)?;
        self.memory.create(|tx| {
            let old = tx.meta(cell.id())?.root.ok_or(Error::NotFound)?;
            let next = tx.alloc_initialized(cell.id(), 8, &value.to_le_bytes())?;
            let mut meta = tx.meta(cell.id())?;
            meta.root = Some(next);
            tx.set_meta(cell.id(), meta)?;
            tx.free(cell.id(), old)
        })?;
        self.cache_touch(index)
    }
    pub fn cache_retire(&self, index: u32) -> Result<()> {
        let mut cells = self
            .memory
            .cache_cells()?
            .get()?
            .ok_or(Error::NotFound)?
            .cells;
        let cell = *cells.get(index as usize).ok_or(Error::Bounds)?;
        cells[index as usize] = cells[(index as usize + 1) % 128];
        CACHE_STALE.with_borrow_mut(|saved| *saved = Some(cell));
        self.memory
            .cache_cells()?
            .set(Some(Mem::CacheTable { cells }))
    }
    pub fn cache_reuse(&self, index: u32, value: u64) -> Result<Vec<u64>> {
        let mut cells = self
            .memory
            .cache_cells()?
            .get()?
            .ok_or(Error::NotFound)?
            .cells;
        if index >= 128 {
            return Err(Error::InvalidInput("fixture occupied"));
        }
        cells[index as usize] = self.memory.create(|tx| Cell::new(tx, value))?;
        self.memory
            .cache_cells()?
            .set(Some(Mem::CacheTable { cells }))?;
        self.cache_touch(index)
    }
    pub fn cache_old_rejects(&self) -> Result<bool> {
        CACHE_STALE.with_borrow(|saved| {
            let cell = saved.ok_or(Error::NotFound)?;
            Ok(stale(self.memory.bind(cell).get()))
        })
    }
}
