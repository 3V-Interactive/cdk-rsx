use cdk_rsx_collections::blob::{Blob, BlobBuilder};
use cdk_rsx_store::codec::{BoundedBytes, BoundedString, BoundedVec};
use cdk_rsx_store::{MemoryContract, Persistent, Result, module::ModuleRef};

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
    pub(in crate::document) summary_text: Option<BoundedString<256>>,
}
#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {
    pub(in crate::document) inner: ModuleRef<State>,
}

use cdk_rsx_store::module::UpgradeContext;
pub fn upgrade(cx: &mut UpgradeContext<'_>, old: super::v3::MemoryHandle) -> Result<MemoryHandle> {
    Ok(MemoryHandle {
        inner: cx.upgrade_module(old.inner, |_, old| {
            Ok(State {
                id: old.id,
                title: old.title.clone(),
                path: old.path.clone(),
                owner: old.owner.clone(),
                editors: old.editors.clone(),
                version: old.version,
                content: old.content,
                pending: old.pending,
                pending_expected: old.pending_expected,
                summary_text: None,
            })
        })?,
    })
}
