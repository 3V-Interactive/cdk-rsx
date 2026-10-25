use cdk_rsx_store::{Memory, VecMemory, StoreId, Result, Store, HybridMemory, OwnerId, Storage, StoreRead, StoreWrite};
use std::{cell::Cell,rc::Rc};
#[derive(Default)]
struct Meter { reads: Cell<u64>, writes: Cell<u64>, read_bytes: Cell<u64>, write_bytes: Cell<u64> }
impl Meter {
 fn reset(&self) {self.reads.set(0); self.writes.set(0); self.read_bytes.set(0); self.write_bytes.set(0);}
 fn report(&self, ranked:bool,phase:&str) {println!("{{\"ranked\":{ranked},\"phase\":\"{phase}\",\"reads\":{},\"writes\":{},\"read_bytes\":{},\"write_bytes\":{}}}",self.reads.get(),self.writes.get(),self.read_bytes.get(),self.write_bytes.get());}
}
struct Counted { memory:VecMemory,meter:Rc<Meter> }
// SAFETY: This wrapper owns its backing; shared observations cannot mutate payload bytes, and I/O delegates.
unsafe impl Memory for Counted {
 fn fresh_store_id(&self)->Result<StoreId>{self.memory.fresh_store_id()}
 fn len(&self)->u64{self.memory.len()}
 fn grow_to(&mut self,len:u64)->Result<()>{self.memory.grow_to(len)}
 fn read(&self,offset:u64,out:&mut[u8])->Result<()>{self.meter.reads.set(self.meter.reads.get()+1);self.meter.read_bytes.set(self.meter.read_bytes.get()+out.len()as u64);self.memory.read(offset,out)}
 fn write(&mut self,offset:u64,bytes:&[u8])->Result<()>{self.meter.writes.set(self.meter.writes.get()+1);self.meter.write_bytes.set(self.meter.write_bytes.get()+bytes.len()as u64);self.memory.write(offset,bytes)}
}
fn run(ranked:bool)->Result<()> {
 let meter=Rc::new(Meter::default());
 let memory=||Counted{memory:VecMemory::new(),meter:meter.clone()};
 let mut store=Store::format(HybridMemory::new(memory(),memory()))?;
 let owner=OwnerId(1191);
 let (parents,child)=store.write(owner,|tx|{
  let child=if ranked{tx.create_ranked(1191,1,0)?}else{tx.create(1191,1)?};
  let mut parents=Vec::new();
  for i in 0..128 {parents.push(tx.with_storage(if i%2==0{Storage::Stable}else{Storage::Retained},|tx| if ranked&&i%3!=0 {tx.create_ranked(1191,1,1)}else{tx.create(1191,1)})?);}
  Ok((parents,child))
 })?;
 meter.reset();
 for parent in &parents {store.write(owner,|tx|tx.retain(*parent,child))?;}
 meter.report(ranked,"attach");
 assert_eq!(store.read(owner,|tx|tx.inbound_refs(child))?,128);
 meter.reset();
 for _ in 0..4 {for parent in &parents {store.write(owner,|tx|tx.retain(*parent,child))?;}}
 meter.report(ranked,"duplicate");
 assert_eq!(store.read(owner,|tx|tx.inbound_refs(child))?,640);
 meter.reset();
 for _ in 0..4 {for parent in &parents {store.write(owner,|tx|tx.release(*parent,child))?;}}
 meter.report(ranked,"release_alias");
 assert_eq!(store.read(owner,|tx|tx.inbound_refs(child))?,128);
 meter.reset();
 for parent in &parents {store.write(owner,|tx|tx.dispose(*parent))?;}
 let mut steps=0;
 loop {let n=store.write(owner,|tx|tx.reclaim_step(1))?;if n==0{break;}steps+=n;}
 meter.report(ranked,"dispose_reclaim");
 println!("{{\"ranked\":{ranked},\"reclaim_steps\":{steps}}}");
 assert!(store.read(owner,|tx|tx.meta(child)).is_err());
 Ok(())
}
fn main()->Result<()>{run(false)?;run(true)}
