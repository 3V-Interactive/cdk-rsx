pub(in crate::records) use super::v1::{Row, RowFields};
use cdk_rsx_collections::hylix::{Blob, Cell, Map, Queue, Shared};
use cdk_rsx_store::{Detached, Result, Upgrade, hylix};
#[derive(cdk_rsx_engine_hylix::Codec, cdk_rsx_engine_hylix::HylixValue)]
pub struct Data {
    pub(in crate::records) entries: Map<u64, Row>,
    pub(in crate::records) pending: Queue<Shared<Blob>>,
    pub(in crate::records) edits: u64,
    pub(in crate::records) watch: Shared<Cell<u64>>,
    pub(in crate::records) version: u64,
}
#[cdk_rsx_store::memory(owner = crate::records, hylix)]
pub struct Memory;
pub(crate) fn upgrade<'s>(
    upgrade: &Upgrade<'s>,
    source: Detached<'s, super::v1::Memory>,
) -> Result<Detached<'s, Memory>> {
    upgrade.convert(
        source,
        &super::v1::KEY,
        &KEY,
        |_, source| {
            let source = source.into_value()?;
            hylix::Record::new(Data {
                entries: source.entries,
                pending: source.pending,
                edits: source.edits,
                watch: source.watch,
                version: 2,
            })
        },
        |_, (), ()| Ok(()),
    )
}
