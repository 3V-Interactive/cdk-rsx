pub mod memory;
use cdk_rsx_store::{Access, Result, Scope};
use memory::v1::{self as Mem, LastScoreKey};

#[cdk_rsx::service(memory = Mem, view = View)]
pub struct Scores;
impl<A: Access> View<'_, A> {
    pub fn get(&self, key: u64) -> Result<Option<u64>> {
        Ok(self.memory.read()?.values.get(&key).copied())
    }

    pub fn last_score_key(&self) -> Result<Option<u64>> {
        Ok(match &self.memory.read()?.last_score_key {
            LastScoreKey::Unset => None,
            LastScoreKey::Recorded(key) => Some(*key),
        })
    }
}
impl View<'_, Scope<'_>> {
    pub fn put(&self, key: u64, value: u64) -> Result<()> {
        let mut data = self.memory.write()?;
        data.values.insert(key, value);
        data.last_score_key = LastScoreKey::Recorded(key);
        Ok(())
    }
}
