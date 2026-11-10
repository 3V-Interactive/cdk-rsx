pub mod v1;
use cdk_rsx_collections_minima::Storage;
use cdk_rsx_store::{Detached, Result, Scope};
pub use v1 as current;
pub(crate) fn new<'s>(
    scope: &Scope<'s>,
    storage: &mut dyn Storage,
) -> Result<Detached<'s, current::Memory>> {
    scope.create(
        &current::KEY,
        current::Data {
            root: storage.root(),
            frozen: None,
            packed: None,
            paged: None,
            delta: None,
            bfs: None,
            kind: 255,
        },
    )
}
