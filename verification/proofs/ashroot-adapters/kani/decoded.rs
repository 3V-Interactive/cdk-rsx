// Explicit successful decoded-read seam. This is not SlotArena/Minima storage
// refinement: the actual Context/NodeBuffer operations still execute.
use std::{cell::RefCell,rc::Rc};
#[derive(Clone)]
struct ProviderIdentity(Rc<()>);
impl ProviderIdentity {fn new()->Self{Self(Rc::new(()))}}
trait Provider {fn same_root(&self,root:&ProviderIdentity)->bool;fn decode(&self)->u8;}
struct Bytes {identity:ProviderIdentity,byte:std::boxed::Box<u8>}
impl Provider for Bytes {
 fn same_root(&self,root:&ProviderIdentity)->bool{Rc::ptr_eq(&self.identity.0,&root.0)}
 fn decode(&self)->u8{*self.byte}
}
struct DecodedRows;
impl DecodedRows {
 fn get<T>(_:&Self,_:u8,context:&mut Context<'_>,read:impl FnOnce(Option<&u8>,&mut Context<'_>)->Result<T>)->Result<T>{
  let row=context.with_minima(|storage,workspace|{let byte=storage.decode();workspace.bytes_mut()[0]=byte;Ok(byte)})?;
  read(Some(&row),context)
 }
}
struct ReadState {rows:DecodedRows}
struct TableRead<'a>{state:&'a ReadState,context:Context<'a>}
