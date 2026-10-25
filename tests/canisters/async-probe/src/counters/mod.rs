pub mod memory;
use cdk_rsx_store::{Access, Result, Scope};
use memory::current as Mem;
#[cdk_rsx::service(memory = Mem, view = View)]
pub struct Counters;
impl<A: Access> View<'_, A> {
    pub fn stats(&self) -> Result<crate::api::Stats> {
        let data = self.memory.read()?;
        Ok(crate::api::Stats {
            started: data.started,
            completed: data.completed,
            rejected: data.rejected,
            value: data.value,
        })
    }
}
impl View<'_, Scope<'_>> {
    pub fn begin(&self, value: u64) -> Result<()> {
        let mut data = self.memory.write()?;
        data.started += 1;
        data.value = value;
        Ok(())
    }
    pub fn complete(&self, rejected: bool) -> Result<()> {
        let mut data = self.memory.write()?;
        data.completed += 1;
        data.rejected += u64::from(rejected);
        Ok(())
    }
    pub fn increment(&self) -> Result<()> {
        self.memory.write()?.value += 1;
        Ok(())
    }
}
