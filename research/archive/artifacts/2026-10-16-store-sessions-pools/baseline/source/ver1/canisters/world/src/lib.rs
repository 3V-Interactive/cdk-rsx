//! Typed cdk-rsx endpoints over entity records and a persistent R-tree.
//! The root marker owns installation and upgrades. Queries return bounded owned
//! pages; clients resume a traversal with its opaque continuation.

pub mod api;
pub mod root;
mod world;
pub use world::{EntityView, QueryCursor, QueryPage, World};

use cdk_rsx::{query, update};

#[update(guard = cdk_rsx::guards::controller)]
fn spawn(id: u64, name: String, area: api::Rect) {
    root::with(|world| world.spawn(id, &name, area.try_into()?));
}

#[update(guard = cdk_rsx::guards::controller)]
fn move_entity(id: u64, area: api::Rect) {
    root::with(|world| world.move_entity(id, area.try_into()?));
}

#[update(guard = cdk_rsx::guards::controller)]
fn remove(id: u64) -> bool {
    root::with(|world| world.remove(id))
}

#[update(guard = cdk_rsx::guards::controller)]
fn reclaim(budget: u32) -> u32 {
    root::with(|world| {
        if !(1..=128).contains(&budget) {
            return Err(cdk_rsx_store::Error::InvalidInput(
                "reclaim budget must be 1..=128",
            ));
        }
        Ok(world.reclaim(budget as usize)? as u32)
    })
}

/// Visit at most 32 index nodes and return at most 32 entities per call.
/// Resume with the same rectangle; an index mutation invalidates the cursor.
#[query]
fn search(area: api::Rect, limit: u8, node_budget: u8, cursor: Option<Vec<u8>>) -> api::SearchPage {
    root::read(|world| {
        let cursor = cursor.as_deref().map(QueryCursor::from_bytes).transpose()?;
        world
            .query(area.try_into()?, limit.into(), node_budget.into(), cursor)?
            .try_into()
    })
}

#[query]
fn build_revision() -> u32 {
    if cfg!(feature = "revision-two") { 2 } else { 1 }
}
