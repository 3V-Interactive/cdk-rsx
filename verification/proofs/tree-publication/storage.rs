// Explicit byte-storage and Block-codec lower interface. It is not an Arena
// refinement or a constructor for physical/decoded owning permissions.
use creusot_std::{prelude::*,logic::FMap};
pub type Block=[u8;16];
pub type Result<T>=std::result::Result<T,()>;
#[logic(open)]
pub fn nonnull(block:Block)->bool {pearlite!{exists<i:Int> 0<=i && i<16 && block@[i]!=0u8}}
pub trait EncodeBlock:View<ViewTy=Seq<u8>> {
    #[requires(out@.len()==16)]
    #[ensures((^out)@==self@)]
    fn encode(&self,out:&mut[u8]);
}
impl EncodeBlock for Block {
    #[requires(out@.len()==16)]
    #[ensures((^out)@==self@)]
    fn encode(&self,out:&mut[u8]) {out.copy_from_slice(self);}
}
pub trait Storage {
    #[logic] fn image(self)->FMap<Block,Seq<u8>>;
    #[logic] fn room(self)->Int;
    #[requires(self.room()>0 && len>0u64)]
    #[ensures((^self).room()==self.room()-1)]
    #[ensures(match result {Ok(block)=>nonnull(block) && !self.image().contains(block)
        && (^self).image().get(block)!=None && (^self).image().get(block).unwrap_logic().len()==len@
        && (forall<b:Block> b!=block ==> (^self).image().get(b)==self.image().get(b)),Err(_)=>false})]
    fn allocate(&mut self,len:u64)->Result<Block>;
    #[requires(at==0u64 && self.image().get(block)!=None)]
    #[requires(bytes@.len()<=self.image().get(block).unwrap_logic().len())]
    #[ensures((^self).room()==self.room())]
    #[ensures(result==Ok(()))]
    #[ensures((^self).image().get(block)==Some(bytes@.concat(self.image().get(block).unwrap_logic().subsequence(bytes@.len(),self.image().get(block).unwrap_logic().len()))))]
    #[ensures(forall<b:Block> b!=block ==> (^self).image().get(b)==self.image().get(b))]
    fn write(&mut self,block:Block,at:u64,bytes:&[u8])->Result<()>;
}
