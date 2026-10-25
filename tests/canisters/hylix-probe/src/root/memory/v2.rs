use cdk_rsx_store::{Actor, Result};
cdk_rsx_store::module_children! { pub struct Children {
    pub(in crate::root) counter: cdk_rsx_store::ChildSlot<crate::counter::memory::v2::Memory>,
    pub(in crate::root) records: cdk_rsx_store::ChildSlot<crate::records::memory::v2::Memory>,
} }
#[cdk_rsx_store::memory(owner = crate::root, data = (), children = Children)]
pub struct Memory;
pub(in crate::root) fn upgrade(source: Actor<super::v1::Memory>) -> Result<Actor<Memory>> {
    source.upgrade(
        &super::v1::KEY,
        &KEY,
        |_, ()| Ok(()),
        |upgrade, old, new| {
            if let Some(counter) = old.counter.take(upgrade.scope())? {
                new.counter.attach(
                    upgrade.scope(),
                    crate::counter::memory::v2::upgrade(upgrade, counter)?,
                )?;
            }
            if let Some(records) = old.records.take(upgrade.scope())? {
                new.records.attach(
                    upgrade.scope(),
                    crate::records::memory::v2::upgrade(upgrade, records)?,
                )?;
            }
            Ok(())
        },
    )
}
