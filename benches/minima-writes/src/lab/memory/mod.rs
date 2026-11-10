pub mod v1;
use cdk_rsx_collections_minima::{FixedVec, NodeBuffer, Storage};
use cdk_rsx_store::{Detached, Result, Scope};
pub use v1 as current;
pub(crate) fn new<'s>(
    scope: &Scope<'s>,
    storage: &mut dyn Storage,
) -> Result<Detached<'s, current::Memory>> {
    let mut marker = FixedVec::new(storage).expect("marker owner");
    marker
        .push(storage, &7, &mut NodeBuffer::new().workspace())
        .expect("initial marker");
    scope.create(
        &current::KEY,
        current::Data {
            root: storage.root(),
            marker,
            calls: 0,
            last_checksum: 0,
        },
    )
}
