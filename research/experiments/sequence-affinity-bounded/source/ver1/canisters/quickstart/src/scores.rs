//! Score operations; root only attaches the map and wires this service.
use cdk_rsx_store::binding::{Access, MutAccess};
use cdk_rsx_store::collections::map::Map;
use cdk_rsx_store::{Bindings, Error, Result};
#[derive(Bindings)]
pub struct Scores {
    players: Map<u64, u32>,
}
impl Scores {
    pub fn bind(players: Map<u64, u32>) -> Self {
        Self { players }
    }
}
pub const MAX_PLAYERS: u64 = 4096;

impl<A: Access> ScoresView<'_, A> {
    pub fn get(&self, player: u64) -> Result<Option<u32>> {
        self.players().get(&player)
    }
    pub fn count(&self) -> Result<u64> {
        self.players().len()
    }
}
impl<A: MutAccess> ScoresView<'_, A> {
    pub fn put(&self, player: u64, score: u32) -> Result<()> {
        let players = self.players();
        if players.len()? >= MAX_PLAYERS && !players.contains_key(&player)? {
            return Err(Error::Capacity);
        }
        players.put(player, score)
    }
    pub fn remove(&self, player: u64) -> Result<bool> {
        self.players().remove(&player)
    }
}
