//! Native mechanism comparison, not IC throughput. Every arm includes final cleanup.
use std::{rc::Rc, time::Instant};
use cdk_rsx_store::{MemoryContract, Native, Persistent, Retained, Store, StoreWrite, VecMemory, module::Module, retained::Cell};
use cdk_rsx_collections::retained::Vec as StoreVec;
use tracing_arena_experiment::{arena::{Arena, ArenaValue, ObjectId}, gc::{Collector, Phase}, trace::TypeDescriptor};
const SLOTS: usize = 64;
const SHARED: u64 = 42;

#[repr(C)]
#[derive(Clone, Copy, Retained)]
struct StoreHead { sequence: u64, leaf: Cell<u64>, shared: Cell<u64> }
type StoredMaybe = <Option<Cell<StoreHead>> as Native>::Slot;
#[derive(Persistent)]
struct StoreRoot { heads: Option<StoreVec<StoredMaybe>>, shared: Option<Cell<u64>> }
impl MemoryContract for StoreRoot { const VERSION:u32=1; }
#[repr(C)]
#[derive(Clone, Copy)]
struct Word(u64);
#[repr(C)]
#[derive(Clone, Copy)]
struct Head { sequence: u64, leaf: ObjectId, shared: ObjectId }
#[repr(C)]
#[derive(Clone, Copy)]
struct Heads([ObjectId; SLOTS]);
// SAFETY: all fields are initialized 8-byte words, no padding/Drop/interior
// pointers; every child publication below comes from this admitted frame.
unsafe impl ArenaValue for Word { const TYPE_ID: u32 = 0; unsafe fn write(self,p:*mut u8){unsafe{p.cast::<Self>().write(self)}} }
unsafe impl ArenaValue for Head { const TYPE_ID: u32 = 1; unsafe fn write(self,p:*mut u8){unsafe{p.cast::<Self>().write(self)}} }
unsafe impl ArenaValue for Heads { const TYPE_ID: u32 = 2; unsafe fn write(self,p:*mut u8){unsafe{p.cast::<Self>().write(self)}} }
const fn root_links()->[u32;SLOTS] { let mut a=[0;SLOTS];let mut n=0;while n<SLOTS{a[n]=(n*8)as u32;n+=1;}a }
static LINKS:[u32;SLOTS]=root_links();
static TYPES:[TypeDescriptor;3]=[
 TypeDescriptor::leaf("word",Some(8),8),
 TypeDescriptor::record("head",24,8,&[8,16]),
 TypeDescriptor::record("heads",(SLOTS*8)as u64,8,&LINKS),
];
fn value(step:usize)->u64 { step as u64 + u64::from(step%5==0) }
fn leaf(step:usize)->u64 { step as u64 ^ 0x5a }
fn expected(steps:usize)->u64 {
 let mut model=[None;SLOTS];let mut sum=0u64;
 for n in 0..steps { let i=n%SLOTS;model[i]=Some(n);for k in [i,(i+17)%SLOTS] {if let Some(s)=model[k]{sum=sum.wrapping_add(value(s)+leaf(s)+SHARED);}} }
 sum
}
fn store(steps:usize) {
 let total=Instant::now();let start=Instant::now();
 let mut store=Store::format(VecMemory::new()).unwrap();
 let root=Module::create(&mut store,|_|Ok(StoreRoot{heads:None,shared:None})).unwrap();
 let baseline=store.stats().unwrap().live_resources;
 root.update(&mut store,|w,r|{let heads=StoreVec::with_capacity(w,SLOTS)?;for _ in 0..SLOTS {let empty=Option::<Cell<StoreHead>>::None.lower(w)?;heads.push(w,empty)?;}r.heads=Some(heads);r.shared=Some(Cell::new(w,SHARED)?);Ok(())}).unwrap();
 let setup=start.elapsed().as_nanos();let start=Instant::now();let mut sum=0u64;
 for n in 0..steps {
  sum=sum.wrapping_add(root.update(&mut store,|w,r|{
   w.reclaim_step(8)?;
   let child=Cell::new(w,leaf(n))?;
   let head=Cell::new(w,StoreHead{sequence:n as u64,leaf:child,shared:r.shared.unwrap()})?;
   let saved=Some(head).lower(w)?;
   r.heads.unwrap().set(w,n%SLOTS,saved)?;
   if n%5==0 {let mut h=head.get(w)?;h.sequence+=1;head.set(w,h)?;}
   let mut observed=0u64;
   for k in [n%SLOTS,(n+17)%SLOTS] { if let Some(h)=Option::<Cell<StoreHead>>::lift(r.heads.unwrap().get(w,k)?.unwrap(),w)? {let h=h.get(w)?;observed=observed.wrapping_add(h.sequence+h.leaf.get(w)?+h.shared.get(w)?);} }
   Ok(observed)
  }).unwrap());
 }
 let work=start.elapsed().as_nanos();assert_eq!(sum,expected(steps));let populated=store.stats().unwrap();
 let start=Instant::now();root.update(&mut store,|_,r|{r.heads=None;r.shared=None;Ok(())}).unwrap();
 let mut cleanup_units=0;let mut cleanup_calls=0;
 loop {let p=store.reclaim(root.owner(),128).unwrap();assert!(p.work_units<=128);cleanup_units+=p.work_units;cleanup_calls+=1;if !p.pending{break;}assert!(cleanup_calls<1_000_000);}
 let cleanup=start.elapsed().as_nanos();let final_state=store.stats().unwrap();assert_eq!(final_state.live_resources,baseline);assert_eq!(final_state.retired_resources,0);
 println!("store,{steps},{sum},{setup},{work},{cleanup},{},{},{},{},{},{},{},{},{}",total.elapsed().as_nanos(),populated.live_resources,populated.retired_resources,populated.allocated_bytes,final_state.live_resources,final_state.retired_resources,final_state.allocated_bytes,cleanup_units,cleanup_calls);
}
fn arena(steps:usize) {
 let total=Instant::now();let start=Instant::now();let mut arena=Arena::new(&TYPES).unwrap();let module=arena.new_module().unwrap();
 let (root,shared)=arena.command(module,|f|{
  let shared=f.allocate_leaf(Word(SHARED))?;
  // SAFETY: all initial links null; shared stays alive through every Head.
  let heads=unsafe{f.allocate(Heads([ObjectId::NULL;SLOTS]))}?;
  Ok((f.add_root(heads)?,shared))
 }).unwrap();
 let mut gc=Collector::new();let setup=start.elapsed().as_nanos();let start=Instant::now();let mut sum=0u64;
 for n in 0..steps {
  sum=sum.wrapping_add(arena.command(module,|f|{
   let heads=f.root(root)?.unwrap();let data=f.allocate_leaf(Word(leaf(n)))?;
   let data_id=f.link(data)?;let shared_id=f.link(shared)?;
   // SAFETY: both IDs are live and admitted by this module frame.
   let head=unsafe{f.allocate(Head{sequence:n as u64,leaf:data_id,shared:shared_id})}?;
   let id=f.link(head)?;
   unsafe{f.edit(heads,|r|r.0[n%SLOTS]=id)}?;
   if n%5==0 {unsafe{f.edit(head,|h|h.sequence+=1)}?;}
   let mut observed=0u64;
   for k in [n%SLOTS,(n+17)%SLOTS] {
    let id=f.with(heads,|r|r.0[k])?;
    if !id.is_null(){let h=f.with(f.resolve::<Head>(id)?,|h|*h)?;let a=f.with(f.resolve::<Word>(h.leaf)?,|v|v.0)?;let b=f.with(f.resolve::<Word>(h.shared)?,|v|v.0)?;observed=observed.wrapping_add(h.sequence+a+b);}
   }
   Ok(observed)
  }).unwrap());
  if gc.phase()==Phase::Idle && n%32==31 {gc.start(&mut arena).unwrap();}
  if gc.phase()!=Phase::Idle {assert!(gc.step(&mut arena,128).unwrap().work_units<=128);}
 }
 let work=start.elapsed().as_nanos();assert_eq!(sum,expected(steps));let populated=arena.stats();
 let start=Instant::now();arena.command(module,|f|f.set_root(root,None)).unwrap();
 let before_units=gc.counters.work_units;let mut cleanup_calls=0;
 while arena.stats().live_objects!=0 {gc.complete(&mut arena,128).unwrap();cleanup_calls+=1;assert!(cleanup_calls<4,"floating garbage must not be hidden as completed cleanup");}
 let cleanup_units=gc.counters.work_units-before_units;let cleanup=start.elapsed().as_nanos();let final_state=arena.stats();assert_eq!(final_state.live_objects,0);
 println!("arena,{steps},{sum},{setup},{work},{cleanup},{},{},unclassified,{},{},0,{},{},{}",total.elapsed().as_nanos(),populated.live_objects,populated.backing_bytes+populated.header_bytes,final_state.live_objects,final_state.backing_bytes+final_state.header_bytes,cleanup_units,cleanup_calls);
 eprintln!("arena GC work={} edges={} cycles={} allocated={} freed={} dirty={} slots={} payload={} backing={} metadata={}",gc.counters.work_units,gc.counters.references_read,gc.counters.cycles,final_state.allocations,final_state.freed_objects,final_state.dirty_publications,final_state.slot_count,final_state.live_payload_bytes,final_state.backing_bytes,final_state.header_bytes);
}
struct HeapHead { sequence:u64, leaf:Box<u64>, shared:Rc<u64> }
fn heap(steps:usize) {
 let total=Instant::now();let start=Instant::now();let mut heads:[Option<Box<HeapHead>>;SLOTS]=std::array::from_fn(|_|None);let shared=Rc::new(SHARED);let setup=start.elapsed().as_nanos();let start=Instant::now();let mut sum=0u64;
 for n in 0..steps {
  heads[n%SLOTS]=Some(Box::new(HeapHead{sequence:n as u64,leaf:Box::new(leaf(n)),shared:shared.clone()}));
  if n%5==0{heads[n%SLOTS].as_mut().unwrap().sequence+=1;}
  for k in [n%SLOTS,(n+17)%SLOTS]{if let Some(h)=&heads[k]{sum=sum.wrapping_add(h.sequence+*h.leaf+*h.shared);}}
 }
 let work=start.elapsed().as_nanos();assert_eq!(sum,expected(steps));let populated=heads.iter().filter(|h|h.is_some()).count()*2+1;
 let start=Instant::now();drop(heads);assert_eq!(Rc::strong_count(&shared),1);drop(shared);let cleanup=start.elapsed().as_nanos();
 println!("heap,{steps},{sum},{setup},{work},{cleanup},{},{},0,unmeasured,0,0,unmeasured,0,0",total.elapsed().as_nanos(),populated);
}
fn main(){let args:Vec<_>=std::env::args().collect();assert_eq!(args.len(),3,"store|arena|heap steps");let steps=args[2].parse().unwrap();match args[1].as_str(){"store"=>store(steps),"arena"=>arena(steps),"heap"=>heap(steps),_=>panic!("unknown arm")}}
