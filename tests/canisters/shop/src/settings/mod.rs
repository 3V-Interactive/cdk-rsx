pub mod memory;
use cdk_rsx_store::{Access, Result, Scope};
use memory::current as Mem;
#[cdk_rsx::service(memory = Mem, view = View)]
pub struct Settings;
impl<A: Access> View<'_, A> {
    pub fn tax(&self) -> Result<u32> {
        Ok(self.memory.read()?.tax)
    }
}
impl View<'_, Scope<'_>> {
    pub fn set_tax(&self, basis_points: u32) -> Result<bool> {
        if basis_points > 10_000 {
            return Ok(false);
        }
        self.memory.write()?.tax = basis_points;
        Ok(true)
    }
}
