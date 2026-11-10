//! A single continuous upgrade; no background migration or published partial root.
pub(in crate::root) use super::v1::HYLIX_CONTRACT;
cdk_rsx_store::module_memory!{
    owner=crate::root,
    data=super::Data,
    dependencies=[HYLIX_CONTRACT,crate::config::POLICY];
    pub struct Memory;
    pub struct Children{pub(in crate::root) database:crate::schema::v2::Memory}
}
pub(in crate::root) fn upgrade(source:cdk_rsx_store::Actor<super::v1::Memory>,resources:&cdk_rsx_ashroot::backend::Resources)->cdk_rsx_ashroot::Result<cdk_rsx_store::Actor<Memory>>{
    Ok(source.upgrade(&super::v1::KEY,&KEY,|_,data|Ok(data),|upgrade,old,new|{
        let source=old.database.take(upgrade.scope())?.ok_or(cdk_rsx_store::Error::NotInstalled)?;
        let target=crate::schema::v2::migrate(upgrade,source,resources);
        new.database.attach(upgrade.scope(),target)?;Ok(())
    })?)
}
