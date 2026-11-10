cdk_rsx_store::module_children! {
    pub struct Children {
        pub(in crate::root) payloads: cdk_rsx_store::ChildSlot<crate::payloads::memory::v2::Memory>,
        pub(in crate::root) records: cdk_rsx_store::ChildSlot<crate::records::memory::v2::Memory>,
    }
}
#[cdk_rsx_store::memory(owner = crate::root, data = (), children = Children)]
pub struct Memory;

pub(in crate::root) fn upgrade(
    source: cdk_rsx_store::Actor<super::v1::Memory>,
) -> cdk_rsx_store::Result<cdk_rsx_store::Actor<Memory>> {
    source.upgrade(
        &super::v1::KEY,
        &KEY,
        |_, ()| Ok(()),
        |upgrade, old, new| {
            let payloads = old
                .payloads
                .take(upgrade.scope())?
                .ok_or(cdk_rsx_store::Error::NotInstalled)?;
            new.payloads.attach(
                upgrade.scope(),
                crate::payloads::memory::v2::upgrade(upgrade, payloads)?,
            )?;
            let records = old
                .records
                .take(upgrade.scope())?
                .ok_or(cdk_rsx_store::Error::NotInstalled)?;
            new.records.attach(
                upgrade.scope(),
                crate::records::memory::v2::upgrade(upgrade, records)?,
            )?;
            Ok(())
        },
    )
}
