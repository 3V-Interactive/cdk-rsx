//! Settings control their private stable memory.
pub mod memory;
use cdk_rsx_store::binding::{Access, Memory, MutAccess};
use cdk_rsx_store::codec::BoundedString;
use cdk_rsx_store::{Bindings, Result};
use memory::current as Mem;
#[derive(Bindings)]
pub struct Settings {
    memory: Memory<Mem::SettingsRoot>,
}
impl<A: Access> SettingsView<'_, A> {
    pub fn name(&self) -> Result<String> {
        Ok(self.memory.name()?.into_string())
    }
    pub fn banner(&self) -> Result<String> {
        Ok(self.memory.banner()?.into_string())
    }
}
impl<A: MutAccess> SettingsView<'_, A> {
    pub fn set_banner(&self, banner: &str) -> Result<()> {
        let banner = BoundedString::new(banner)?;
        self.memory.edit(|m| {
            m.banner = banner;
            Ok(())
        })
    }
}
