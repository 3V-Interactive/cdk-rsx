pub mod memory;
use cdk_rsx_store::{Access, Result, Scope};
use memory::current as Mem;
#[cdk_rsx::service(memory = Mem, view = View)]
pub struct Sentinels;
impl<A: Access> View<'_, A> {
    pub fn get(&self, key: u64) -> Result<Option<u64>> {
        Ok(self.memory.read()?.values.get(&key).copied())
    }
}
impl View<'_, Scope<'_>> {
    pub fn put(&self, key: u64, value: u64) -> Result<()> {
        self.memory.write()?.values.insert(key, value);
        Ok(())
    }
}
