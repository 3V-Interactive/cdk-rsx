pub(in crate::root) use super::v1::HYLIX_CONTRACT;
cdk_rsx_store::module_memory! {
    owner = crate::root,
    data = (),
    dependencies = [HYLIX_CONTRACT];
    pub struct Memory;
    pub struct Children {
        pub(in crate::root) fleet: cdk_rsx_ashroot::Memory<crate::fleet::memory::v3::Fleet>,
    }
}

macro_rules! upgrade_from {
    ($name:ident, $source:ident, $migrate:ident) => {
        pub(in crate::root) fn $name(
            source: cdk_rsx_store::Actor<super::$source::Memory>,
            resources: &cdk_rsx_ashroot::backend::Resources,
        ) -> cdk_rsx_ashroot::Result<cdk_rsx_store::Actor<Memory>> {
            Ok(source.upgrade(
                &super::$source::KEY,
                &KEY,
                |_, ()| Ok(()),
                |upgrade, old, new| {
                    let source = old
                        .fleet
                        .take(upgrade.scope())?
                        .ok_or(cdk_rsx_store::Error::NotInstalled)?;
                    let target = crate::fleet::memory::v3::$migrate(upgrade, source, resources);
                    new.fleet.attach(upgrade.scope(), target)?;
                    Ok(())
                },
            )?)
        }
    };
}
upgrade_from!(from_v1, v1, from_v1);
upgrade_from!(from_v2, v2, from_v2);
