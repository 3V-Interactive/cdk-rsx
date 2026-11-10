//! One opaque managed database, owned by this root version.
pub(in crate::root)const HYLIX_CONTRACT:[u8;32]=[0xd5;32];
cdk_rsx_store::module_memory!{
    owner=crate::root,
    data=super::Data,
    dependencies=[HYLIX_CONTRACT,crate::config::POLICY];
    pub struct Memory;
    pub struct Children{pub(in crate::root) database:crate::schema::v1::Memory}
}
