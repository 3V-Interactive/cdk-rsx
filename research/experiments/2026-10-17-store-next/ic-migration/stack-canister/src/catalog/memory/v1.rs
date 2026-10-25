use cdk_rsx_example_collections::Stack;
use cdk_rsx_store::{module::ModuleRef, codec::BoundedString, MemoryContract, Persistent, Result, Storage, StoreWrite};
pub(in crate::catalog) type Value=BoundedString<40_000>;
#[derive(Persistent,MemoryContract)]
pub(in crate::catalog) struct Memory {pub(in crate::catalog) values:Stack<Value>}
#[derive(Clone,Copy,Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {pub(in crate::catalog) inner:ModuleRef<Memory>}
pub fn new(tx:&mut impl StoreWrite,storage:Storage)->Result<MemoryHandle> {
    Ok(MemoryHandle {inner:ModuleRef::new_in(tx,storage,|tx|Ok(Memory{values:Stack::new(tx)?}))?})
}
pub(in crate::catalog) fn value(s:String)->Result<Value> {BoundedString::new(s)}
pub(in crate::catalog) fn parts(v:Value)->(u64,String) {(0,v.as_str().into())}
