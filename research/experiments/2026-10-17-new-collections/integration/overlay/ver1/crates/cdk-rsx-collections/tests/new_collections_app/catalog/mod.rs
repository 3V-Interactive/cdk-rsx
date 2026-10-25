use crate::app::note::{self, Note};
use cdk_rsx_store::binding::{Access, Memory, MutAccess};
use cdk_rsx_store::{Bindings, Error, Result, Storage};
pub mod memory;
use memory::current as Mem;
#[derive(Bindings)]
pub struct Catalog {
    memory: Memory<Mem::Memory>,
}
impl<A: Access> CatalogView<'_, A> {
    pub fn value(&self, id: u64) -> Result<Option<u64>> {
        // A Bloom hit is only a hint. The exact map remains authoritative.
        if !self.memory.seen()?.contains(&id)? {
            return Ok(None);
        }
        self.memory
            .notes()?
            .get(&id)?
            .map(|handle| self.read_note(handle))
            .transpose()
    }
    pub fn path_value(&self, path: &str) -> Result<Option<u64>> {
        self.memory
            .paths()?
            .get(path.as_bytes())?
            .map(|handle| self.read_note(handle))
            .transpose()
    }
    pub fn is_pinned(&self, id: u64) -> Result<bool> {
        self.memory.pinned()?.contains(&id)
    }
    pub fn read_note(&self, handle: note::memory::current::MemoryHandle) -> Result<u64> {
        let note = Note::bind(handle);
        self.memory.service(&note).value()
    }
}
impl<A: MutAccess> CatalogView<'_, A> {
    pub fn add(&self, id: u64, value: u64) -> Result<note::memory::current::MemoryHandle> {
        if self.memory.notes()?.contains_key(&id)? {
            return Err(Error::AlreadyExists);
        }
        let handle = self
            .memory
            .create(|write| note::memory::current::new(write, Storage::Stable, value))?;
        self.memory.notes()?.put(id, handle)?;
        self.memory.pinned()?.insert(id)?;
        self.memory.seen()?.insert(&id)?;
        Ok(handle)
    }
    pub fn set(&self, id: u64, value: u64) -> Result<()> {
        let handle = self.memory.notes()?.get(&id)?.ok_or(Error::NotFound)?;
        let note = Note::bind(handle);
        self.memory.service(&note).set(value)
    }
    pub fn move_to_path(&self, id: u64, path: &str) -> Result<()> {
        if self.memory.paths()?.contains_key(path.as_bytes())? {
            return Err(Error::AlreadyExists);
        }
        let handle = self.memory.notes()?.take(&id)?.ok_or(Error::NotFound)?;
        // The same scope keeps a detached child usable until it is attached again.
        let note = Note::bind(handle);
        let child = self.memory.service(&note);
        child.set(child.value()? + 1)?;
        self.memory.paths()?.put(path.as_bytes(), handle)?;
        self.memory.pinned()?.remove(&id)?;
        Ok(())
    }
    pub fn unlink_path(&self, path: &str) -> Result<bool> {
        self.memory.paths()?.remove(path.as_bytes())
    }
    pub fn reclaim(&self) -> Result<usize> {
        self.memory.reclaim(64)
    }
}
