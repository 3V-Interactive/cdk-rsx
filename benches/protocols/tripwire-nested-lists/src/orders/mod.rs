pub mod memory;
use crate::model::{Snapshot, Tally};
use cdk_rsx_store::{Access, Error, Result, Scope};
use memory::current as Mem;

#[cdk_rsx::service(memory = Mem, view = View)]
pub(crate) struct Orders;
impl<A: Access> View<'_, A> {
    pub(crate) fn authorized(&self, caller: cdk_rsx::Principal) -> Result<bool> {
        Ok(self.memory.read()?.owner == caller)
    }
    pub(crate) fn snapshot(&self) -> Result<Snapshot> {
        let data = self.memory.read()?;
        Ok(Snapshot {
            revision: data.revision,
            units: data.units,
            total: data.total,
            digest: data.digest,
        })
    }
}
impl View<'_, Scope<'_>> {
    pub(crate) fn commit(&self, tally: &Tally) -> Result<Snapshot> {
        let mut data = self.memory.write()?;
        // Prove every aggregate before the single mutation group.
        let revision = data.revision.checked_add(1).ok_or(Error::Arena)?;
        let units = data.units.checked_add(tally.units).ok_or(Error::Arena)?;
        let total = data.total.checked_add(tally.total).ok_or(Error::Arena)?;
        data.revision = revision;
        data.units = units;
        data.total = total;
        data.digest = tally.digest;
        Ok(Snapshot {
            revision,
            units,
            total,
            digest: tally.digest,
        })
    }
}
