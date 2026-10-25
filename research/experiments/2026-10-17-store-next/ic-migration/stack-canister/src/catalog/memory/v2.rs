use super::v1;
use cdk_rsx_example_collections::{Stack,StackRebuild};
use cdk_rsx_store::{module::{ModuleRef,UpgradeContext},codec::BoundedString,MemoryContract,Persistent,Result,Storage,StoreWrite};
pub(in crate::catalog) type Value=(u64,BoundedString<40_000>);
#[derive(Persistent,MemoryContract)]
pub(in crate::catalog) struct Memory {pub(in crate::catalog) values:Stack<Value>}
#[derive(Clone,Copy,Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {pub(in crate::catalog) inner:ModuleRef<Memory>}
pub fn new(tx:&mut impl StoreWrite,storage:Storage)->Result<MemoryHandle> {
    Ok(MemoryHandle {inner:ModuleRef::new_in(tx,storage,|tx|Ok(Memory{values:Stack::new(tx)?}))?})
}
pub fn upgrade(cx:&mut UpgradeContext<'_>,old:v1::MemoryHandle)->Result<MemoryHandle> {
    Ok(MemoryHandle {inner:cx.upgrade_module(old.inner,|cx,old|Ok(Memory {
        values:cx.rebuild_collection::<StackRebuild<BoundedString<40_000>,Value>>(old.values,|_,v|Ok((77,v)))?
    }))?})
}
pub(in crate::catalog) fn value(s:String)->Result<Value> {Ok((77,BoundedString::new(s)?))}
pub(in crate::catalog) fn parts(v:Value)->(u64,String) {(v.0,v.1.as_str().into())}
