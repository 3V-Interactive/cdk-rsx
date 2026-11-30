//! Generated views retain the ordinary read/write distinction:
//! ```
//! use quickstart_canister::scores::View;
//! use cdk_rsx_store::{ReadScope, Result};
//! fn query(view: View<'_, ReadScope<'_>>) -> Result<Option<u32>> { view.get(1) }
//! ```
//! ```compile_fail
//! use quickstart_canister::scores::View;
//! use cdk_rsx_store::ReadScope;
//! fn query(view: View<'_, ReadScope<'_>>) { view.put(1, 2).unwrap(); }
//! ```
//! Neither generated views nor guards can leave their actor frame:
//! ```compile_fail
//! use quickstart_canister::{root::memory::v1::Memory, scores::Scores};
//! use cdk_rsx_store::Actor;
//! fn escape(actor: &Actor<Memory>, scores: &Scores) {
//!     let _escaped = actor.read(|scope, _| Ok(scores.view(scope))).unwrap();
//! }
//! ```
//! The service and its owner key remain outside persistent/public data:
//! ```compile_fail
//! use quickstart_canister::scores::Scores;
//! fn data<T: cdk_rsx_store::NyxusData>() {}
//! fn persist_service() { data::<Scores>(); }
//! ```
//! ```compile_fail
//! fn steal() { let _ = quickstart_canister::scores::memory::v1::KEY; }
//! ```
pub mod memory;
use cdk_rsx_store::{Access, Result, Scope};
use memory::current as Mem;

#[cdk_rsx::service(memory = Mem, view = View)]
pub struct Scores;
impl<A: Access> View<'_, A> {
    pub fn get(&self, player: u64) -> Result<Option<u32>> {
        Ok(self.memory.read()?.scores.get(&player).copied())
    }
    pub fn count(&self) -> Result<u64> {
        Ok(self.memory.read()?.scores.len() as u64)
    }

    #[cfg(feature = "wire-evolution")]
    pub(crate) fn page(&self, first_player: u64) -> Result<Vec<(u64, u32)>> {
        Ok(self
            .memory
            .read()?
            .scores
            .range(first_player..)
            .take(8)
            .map(|(&player, &score)| (player, score))
            .collect())
    }
}
impl View<'_, Scope<'_>> {
    pub fn put(&self, player: u64, score: u32) -> Result<()> {
        self.memory.write()?.scores.insert(player, score);
        Ok(())
    }
    pub fn remove(&self, player: u64) -> Result<bool> {
        Ok(self.memory.write()?.scores.remove(&player).is_some())
    }
}
