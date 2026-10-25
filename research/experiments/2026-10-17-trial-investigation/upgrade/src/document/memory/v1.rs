use cdk_rsx_collections::blob::{Blob, BlobBuilder};
use cdk_rsx_store::codec::{BoundedBytes, BoundedString, BoundedVec};
use cdk_rsx_store::{MemoryContract, Persistent, module::ModuleRef};

// Exact trial Document layout; private record remains document-owned.
#[derive(Persistent, MemoryContract)]
pub(in crate::document) struct State {
    pub(in crate::document) id: u64,
    pub(in crate::document) title: BoundedString<96>,
    pub(in crate::document) path: BoundedString<256>,
    pub(in crate::document) owner: BoundedBytes<29>,
    pub(in crate::document) editors: BoundedVec<BoundedBytes<29>, 8>,
    pub(in crate::document) version: u64,
    pub(in crate::document) content: Blob,
    pub(in crate::document) pending: Option<BlobBuilder>,
    pub(in crate::document) pending_expected: u64,
}
#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {
    pub(in crate::document) inner: ModuleRef<State>,
}
