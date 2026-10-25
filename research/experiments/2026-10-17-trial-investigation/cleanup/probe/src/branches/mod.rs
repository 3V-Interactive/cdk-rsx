pub mod memory;
use cdk_rsx_collections::blob::Blob;
use cdk_rsx_store::binding::{Access, Memory, MutAccess};
use cdk_rsx_store::{Bindings, ResourceId, Result};
use memory::current as Mem;

#[derive(Bindings)]
pub struct Branches {
    memory: Memory<Mem::State>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum DomainError {
    Forbidden,
}

impl<A: Access> BranchesView<'_, A> {
    pub fn payload_identity(&self) -> Result<Vec<u8>> {
        cdk_rsx_store::codec::to_bytes(&self.memory.child()?)
    }

    pub fn blob_snapshot(&self) -> Result<(ResourceId, Vec<u8>, u64)> {
        let blob = self.memory.get()?.blob.expect("probe initialized the blob");
        let view = self.memory.bind(blob);
        let mut bytes = vec![0; view.len()? as usize];
        view.read_range(0, &mut bytes)?;
        Ok((blob.resource_id(), bytes, self.memory.revision()?))
    }
}

impl<A: MutAccess> BranchesView<'_, A> {
    pub fn attach_payload(&self, bytes: &[u8]) -> Result<()> {
        let child = self
            .memory
            .create(|tx| crate::payload::memory::v1::new(tx, bytes))?;
        self.memory.set_child(Some(child))
    }

    pub fn detach_payload(&self) -> Result<()> {
        self.memory.set_child(None)
    }

    pub fn detach_reclaim_reattach_payload(&self) -> Result<usize> {
        let child = self.memory.child()?;
        self.memory.set_child(None)?;
        let units = self.memory.reclaim(64)?;
        self.memory.set_child(child)?;
        Ok(units)
    }

    pub fn replace_blob(&self, bytes: &[u8]) -> Result<()> {
        let blob = self.memory.create(|tx| Blob::new(tx, bytes))?;
        self.memory.set_blob(Some(blob))?;
        self.memory.set_revision(self.memory.revision()? + 1)
    }

    pub fn forbidden_edit(&self) -> Result<std::result::Result<(), DomainError>> {
        Ok(Err(DomainError::Forbidden))
    }

    pub fn reclaim(&self, budget: usize) -> Result<usize> {
        self.memory.reclaim(budget)
    }
}
