use cdk_rsx_store::{binding::Actor, collections::log::AppendLog, module::Module, HybridMemory, Memory as Backend, Persistent, MemoryContract, Result, Store, StoreId, VecMemory};
use std::{cell::{Cell,RefCell},rc::Rc,collections::BTreeSet};
mod v1 {
    use super::*;
    #[derive(Persistent,MemoryContract)]
    pub struct Memory { pub data: AppendLog<u64> }
}
#[derive(Clone,Copy)]struct Event { phase:u8,kind:char,offset:u64,len:usize }
#[derive(Clone)]struct Trace { phase:Rc<Cell<u8>>,events:Rc<RefCell<Vec<Event>>> }
impl Trace {
 fn record(&self,kind:char,offset:u64,len:usize) { if self.phase.get()!=0 {self.events.borrow_mut().push(Event{phase:self.phase.get(),kind,offset,len})} }
}
struct Memory { inner:VecMemory,trace:Trace,physical_base:u64 }
impl Backend for Memory {
 fn fresh_store_id(&self)->Result<StoreId>{Ok(StoreId::from_bytes(*b"icrm.canister.01"))}
 fn len(&self)->u64 {self.inner.len()}
 fn grow_to(&mut self,n:u64)->Result<()>{self.inner.grow_to(n)}
 fn read(&self,o:u64,out:&mut[u8])->Result<()>{self.trace.record('r',self.physical_base+o,out.len());self.inner.read(o,out)}
 fn write(&mut self,o:u64,b:&[u8])->Result<()>{self.trace.record('w',self.physical_base+o,b.len());self.inner.write(o,b)}
 fn with_bytes<T>(&self,o:u64,n:usize,s:&mut Vec<u8>,f:impl FnOnce(&[u8])->Result<T>)->Result<T>{self.trace.record('r',self.physical_base+o,n);self.inner.with_bytes(o,n,s,f)}
}
fn main()->Result<()> {
 let label=std::env::args().nth(1).unwrap();let directory=std::env::args().nth(2).unwrap();
 println!("variant,size,before_blocks,after_blocks,before_bytes,after_bytes,phase,reads,read_bytes,writes,write_bytes,read_regions,write_regions,all_regions,new_op_read_regions,new_op_write_regions");
 for size in [100u64,10000,100000] {
  let trace=Trace{phase:Rc::new(Cell::new(0)),events:Rc::new(RefCell::new(vec![]))};
  let retained=Memory{inner:VecMemory::new(),trace:trace.clone(),physical_base:16*1024*1024+64};
  let stable=Memory{inner:VecMemory::new(),trace:trace.clone(),physical_base:1<<63};
  let mut store=Store::format(HybridMemory::new(retained,stable))?;
  let root=Module::create(&mut store,|w|Ok(v1::Memory{data:AppendLog::new(w)?}))?;
  let actor=Actor::bind(&store,root,|_,saved|Ok(saved.data))?;
  for start in (0..size).step_by(512) {
   store=Store::open(store.into_memory())?;
   actor.update(&mut store,|log|{for n in start..(start+512).min(size){log.append(n)?;}Ok(())})?;
  }
  let before=store.stats()?;
  trace.phase.set(1);
  store=Store::open(store.into_memory())?;
  actor.update(&mut store,|log|{trace.phase.set(2);let p=log.prune_before(32,32)?;assert_eq!(p.removed,32);trace.phase.set(3);Ok(())})?;
  trace.phase.set(0);
  let after=store.stats()?;
  actor.read(&store,|log|{assert_eq!(log.get(32)?,Some(32));assert_eq!(log.len()?,size-32);Ok(())})?;
  let events=trace.events.borrow();
  let mut csv=String::from("phase,kind,physical_offset,bytes,region_64k\n");
  for e in events.iter(){csv+=&format!("{},{},{},{},{}\n",e.phase,e.kind,e.offset,e.len,e.offset/65536);}
  std::fs::write(format!("{directory}/{label}-{size}.csv"),csv).unwrap();
  let mut prefix_reads=BTreeSet::new();let mut prefix_writes=BTreeSet::new();
  for e in events.iter().filter(|e|e.phase==1&&e.len!=0){for r in e.offset/65536..=(e.offset+e.len as u64-1)/65536 {prefix_reads.insert(r);if e.kind=='w'{prefix_writes.insert(r);}}}
  for phase in [1,2,3] {
   let mut reads=0;let mut rb=0;let mut writes=0;let mut wb=0;let mut rr=BTreeSet::new();let mut wr=BTreeSet::new();
   for e in events.iter().filter(|e|e.phase==phase){let set=if e.kind=='r'{reads+=1;rb+=e.len;&mut rr}else{writes+=1;wb+=e.len;&mut wr};if e.len!=0 {for r in e.offset/65536..=(e.offset+e.len as u64-1)/65536{set.insert(r);}}}
   let ar:BTreeSet<_>=rr.union(&wr).copied().collect();
   println!("{label},{size},{},{},{},{},{phase},{reads},{rb},{writes},{wb},{rr:?},{wr:?},{ar:?},{:?},{:?}",before.allocated_blocks,after.allocated_blocks,before.allocated_bytes,after.allocated_bytes,rr.difference(&prefix_reads).copied().collect::<Vec<_>>(),wr.difference(&prefix_writes).copied().collect::<Vec<_>>());
  }
 }
 Ok(())
}
