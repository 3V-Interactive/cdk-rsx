pub(in crate::root) use super::v1::HYLIX_CONTRACT;
cdk_rsx_store::module_memory! {
    owner = crate::root,
    data = (),
    dependencies = [HYLIX_CONTRACT];
    pub struct Memory;
    pub struct Children {
        pub(in crate::root) fleet: cdk_rsx_ashroot::Memory<crate::fleet::memory::v2::Fleet>,
    }
}

pub(in crate::root) fn upgrade(
    source: cdk_rsx_store::Actor<super::v1::Memory>,
    resources: &cdk_rsx_ashroot::backend::Resources,
) -> cdk_rsx_ashroot::Result<cdk_rsx_store::Actor<Memory>> {
    Ok(source.upgrade(
        &super::v1::KEY,
        &KEY,
        |_, ()| Ok(()),
        |upgrade, old, new| {
            let source = old
                .fleet
                .take(upgrade.scope())?
                .ok_or(cdk_rsx_store::Error::NotInstalled)?;
            let target = crate::fleet::memory::v2::migrate(upgrade, source, resources);
            new.fleet.attach(upgrade.scope(), target)?;
            Ok(())
        },
    )?)
}
