use cdk_rsx_store::binding::{Access, MutAccess};
use cdk_rsx_store::collections::map::Map;
use cdk_rsx_store::{Bindings, Result, Storage};

#[derive(Bindings)]
pub struct Bench {
    entries: Map<u64, u64>,
}
impl Bench {
    pub fn bind(entries: Map<u64, u64>) -> Self {
        Self { entries }
    }
}
impl<A: Access> BenchView<'_, A> {
    pub fn get(&self, key: &u64) -> Result<Option<u64>> {
        self.entries().get(key)
    }
    pub fn len(&self) -> Result<u64> {
        self.entries().len()
    }
    pub fn storage(&self) -> Result<Storage> {
        self.entries().storage()
    }
}
impl<A: MutAccess> BenchView<'_, A> {
    pub fn put(&self, key: u64, value: u64) -> Result<()> {
        self.entries().put(key, value)
    }
    pub fn remove(&self, key: &u64) -> Result<bool> {
        self.entries().remove(key)
    }
}
