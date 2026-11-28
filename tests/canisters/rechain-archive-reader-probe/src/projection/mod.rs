pub mod memory;

use cdk_rsx_reactor::{Error, Result};
use cdk_rsx_store::{Access, Detached, Scope};

#[cdk_rsx::service(memory = memory::current, view = View)]
pub struct Projection;

pub fn create<'s>(
    scope: &Scope<'s>,
) -> cdk_rsx_store::Result<Detached<'s, memory::current::Memory>> {
    scope.create(&memory::current::KEY, memory::current::Data::default())
}

impl<A: Access> View<'_, A> {
    pub fn rows(&self) -> Result<Vec<u64>> {
        Ok(self
            .memory
            .read()?
            .rows
            .iter()
            .filter(|entry| entry.kind == crate::records::TRANSFER)
            .map(|entry| entry.value)
            .collect())
    }

    pub fn entries(&self) -> Result<Vec<(u64, u8, u64)>> {
        Ok(self
            .memory
            .read()?
            .rows
            .iter()
            .map(|entry| (entry.index, entry.kind, entry.value))
            .collect())
    }
}

impl View<'_, Scope<'_>> {
    pub fn append_prefix(&self, first: u64, prefix: &[Option<(u8, u64)>]) -> Result<()> {
        let mut state = self.memory.write()?;
        if state.rows.last().is_some_and(|entry| entry.index >= first)
            || first.saturating_add(prefix.len() as u64) > crate::api::MAX_RECORDS as u64
        {
            return Err(Error::Corrupt("unexpected projected prefix"));
        }
        for (offset, entry) in prefix.iter().enumerate() {
            if let Some((kind, value)) = entry {
                state.rows.push(memory::current::Entry {
                    index: first + offset as u64,
                    kind: *kind,
                    value: *value,
                });
            }
        }
        Ok(())
    }
}
