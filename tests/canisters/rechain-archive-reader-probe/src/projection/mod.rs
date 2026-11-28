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
        Ok(self.memory.read()?.rows.to_vec())
    }
}

impl View<'_, Scope<'_>> {
    pub fn append_prefix(&self, first: u64, prefix: &[u64]) -> Result<()> {
        let mut state = self.memory.write()?;
        if state.rows.len() as u64 != first
            || state.rows.len() + prefix.len() > crate::api::MAX_RECORDS
        {
            return Err(Error::Corrupt("unexpected projected prefix"));
        }
        state.rows.extend_from_slice(prefix);
        Ok(())
    }
}
