pub mod v1;
use cdk_rsx_store::{Detached, Result, Scope};
pub use v1 as current;
pub(crate) fn new<'s>(
    scope: &Scope<'s>,
    (player, score): (u64, u32),
) -> Result<Detached<'s, current::Memory>> {
    let mut scores = cdk_rsx_collections::nyxus::Map::new();
    scores.insert(player, score);
    scope.create(&current::KEY, current::Data { scores })
}
