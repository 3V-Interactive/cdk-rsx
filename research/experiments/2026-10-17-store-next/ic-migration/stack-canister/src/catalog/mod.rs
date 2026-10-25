use cdk_rsx_store::{binding::{Access,Memory,MutAccess},Bindings,Error,Result};
pub mod memory;
use memory::current as Mem;
#[derive(Bindings)]
pub struct Catalog {memory:Memory<Mem::Memory>}
impl<A:Access> CatalogView<'_,A> {
    pub fn info(&self)->Result<Vec<u64>> {
        let map=self.memory.values()?;
        let top=map.peek()?.map(Mem::parts);
        Ok(vec![crate::REVISION,map.len()?,top.as_ref().map_or(0,|(_,s)|s.len() as u64),top.map_or(0,|(tag,_)|tag),crate::root::startup()])
    }
}
impl<A:MutAccess> CatalogView<'_,A> {
    pub fn seed(&self,length:u32)->Result<()> {
        let values=self.memory.values()?;
        if !values.is_empty()? {return Err(Error::AlreadyExists);}
        for c in ['a','b','c'] {values.push(Mem::value(c.to_string().repeat(length as usize))?)?;}
        Ok(())
    }
    pub fn drain(&self)->Result<Vec<(u64,String)>> {
        let values=self.memory.values()?;let mut out=Vec::new();
        while let Some(v)=values.pop()? {out.push(Mem::parts(v));}
        Ok(out)
    }
}
