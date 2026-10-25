use cdk_rsx_store::{Detached, Result, Upgrade, hylix};
#[derive(cdk_rsx_engine_hylix::Codec, cdk_rsx_engine_hylix::HylixValue)]
pub struct Data {
    pub(in crate::counter) value: u64,
    pub(in crate::counter) doubled: u64,
}
cdk_rsx_store::module_children! { pub struct Children {
    pub(in crate::counter) leaf: cdk_rsx_store::ChildSlot<crate::leaf::memory::v1::Memory>,
} }
#[cdk_rsx_store::memory(owner = crate::counter, hylix, children = Children)]
pub struct Memory;

pub(crate) fn upgrade<'s>(
    upgrade: &Upgrade<'s>,
    source: Detached<'s, super::v1::Memory>,
) -> Result<Detached<'s, Memory>> {
    let original = crate::counter::qualification::dirty_source(upgrade, source.reference())?;
    upgrade.convert(
        source,
        &super::v1::KEY,
        &KEY,
        |_, source| {
            let value = crate::counter::qualification::consume_source(source, original)?;
            hylix::Record::new(Data {
                value,
                doubled: value * 2,
            })
        },
        |upgrade, old, new| {
            if let Some(leaf) = old.leaf.take(upgrade.scope())? {
                new.leaf.attach(upgrade.scope(), leaf)?;
            }
            Ok(())
        },
    )
}
