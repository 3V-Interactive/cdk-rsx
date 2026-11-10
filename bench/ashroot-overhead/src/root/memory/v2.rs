pub(in crate::root) use super::v1::HYLIX_CONTRACT;
cdk_rsx_store::module_memory! {
    owner = crate::root,
    data = super::Data,
    dependencies = [HYLIX_CONTRACT];
    pub struct Memory;
    pub struct Children {
        pub(in crate::root) domain: crate::domain::implementation::memory::v2::Memory,
        pub(in crate::root) components: crate::components::Memory,
        pub(in crate::root) scratch: crate::domain::implementation::memory::v2::Memory,
    }
}
pub(in crate::root) fn upgrade(
    source: cdk_rsx_store::Actor<super::v1::Memory>,
    resources: &crate::domain::Resources,
) -> cdk_rsx_ashroot::Result<cdk_rsx_store::Actor<Memory>> {
    let config = source.read(|scope, root| Ok(root.read(scope, &super::v1::KEY)?.config))?;
    Ok(source.upgrade(
        &super::v1::KEY,
        &KEY,
        |_, data| Ok(data),
        |upgrade, old, new| {
            let source = old
                .domain
                .take(upgrade.scope())?
                .ok_or(cdk_rsx_store::Error::NotInstalled)?;
            let target = crate::domain::implementation::memory::v2::migrate(
                upgrade, source, resources, config,
            );
            new.domain.attach(upgrade.scope(), target)?;
            let components = old
                .components
                .take(upgrade.scope())?
                .ok_or(cdk_rsx_store::Error::NotInstalled)?;
            new.components.attach(upgrade.scope(), components)?;
            Ok(())
        },
    )?)
}
