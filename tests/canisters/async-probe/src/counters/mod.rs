pub mod memory;
use cdk_rsx::Principal;
use cdk_rsx_store::{Access, Result, Scope};
use memory::current as Mem;
#[cdk_rsx::service(memory = Mem, view = View)]
pub struct Counters;
impl<A: Access> View<'_, A> {
    pub fn guarded_value(&self) -> Result<u64> {
        Ok(self.memory.read()?.guarded_value)
    }

    pub fn epoch(&self, user: Principal) -> Result<Option<u64>> {
        let data = self.memory.read()?;
        Ok((data.grant_epoch != 0 && data.grantee == user).then_some(data.grant_epoch))
    }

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
    pub fn grant_exclusive(&self, user: Principal) -> Result<u64> {
        let mut data = self.memory.write()?;
        data.grant_epoch = data
            .grant_epoch
            .checked_add(1)
            .expect("grant epoch exhausted");
        data.grantee = user;
        Ok(data.grant_epoch)
    }

    pub fn begin_guarded(&self, user: Principal) -> Result<Option<u64>> {
        let epoch = self.epoch(user)?;
        if epoch.is_some() {
            self.memory.write()?.started += 1;
        }
        Ok(epoch)
    }

    pub fn finish_guarded(&self, user: Principal, epoch: u64, value: u64) -> Result<bool> {
        let current = self.epoch(user)? == Some(epoch);
        self.complete(!current)?;
        if current {
            self.memory.write()?.guarded_value = value;
        }
        Ok(current)
    }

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
    pub fn increment(&self) -> Result<u64> {
        let mut data = self.memory.write()?;
        data.value += 1;
        Ok(data.value)
    }
}
