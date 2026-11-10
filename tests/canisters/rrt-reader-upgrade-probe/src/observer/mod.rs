pub mod memory;
use cdk_rsx_reactor::Result;
use cdk_rsx_store::{Access, Detached, Scope};

#[cdk_rsx::service(memory = memory::current, view = View)]
pub struct Observer;

pub fn create<'s>(
    scope: &Scope<'s>,
) -> cdk_rsx_store::Result<Detached<'s, memory::current::Memory>> {
    scope.create(&memory::current::KEY, memory::current::Data::default())
}
impl<A: Access> View<'_, A> {
    pub fn snapshot(&self) -> Result<(u64, Vec<u8>, Vec<u8>, u64)> {
        let saved = self.memory.read()?;
        Ok((
            saved.deliveries,
            saved.body.to_vec(),
            saved.operation.to_vec(),
            saved.promoted,
        ))
    }
    pub fn packet(&self) -> Result<Vec<u8>> {
        Ok(self.memory.read()?.packet.to_vec())
    }
}
impl View<'_, Scope<'_>> {
    pub fn controls(&self, trap_restore: bool) -> Result<()> {
        self.memory.write()?.trap_restore = trap_restore;
        Ok(())
    }
    pub fn restored(&self, promoted: u64) -> Result<()> {
        let mut saved = self.memory.write()?;
        saved.promoted = promoted;
        if saved.trap_restore {
            cdk_rsx::trap("intentional reader restore rollback");
        }
        Ok(())
    }
    pub fn prepared(&self, packet: &[u8]) -> Result<()> {
        let mut saved = self.memory.write()?;
        saved.packet.clear();
        saved.packet.extend_from_slice(packet);
        Ok(())
    }
    pub fn delivered(&self, body: &[u8], operation: &[u8]) -> Result<()> {
        let mut saved = self.memory.write()?;
        saved.deliveries += 1;
        saved.body.clear();
        saved.body.extend_from_slice(body);
        saved.operation.clear();
        saved.operation.extend_from_slice(operation);
        Ok(())
    }
}
