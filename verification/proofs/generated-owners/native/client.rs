use cdk_rsx_collections::hylix::{ownership,OwnedRecord};
use cdk_rsx_engine_hylix::{Arena,Block,Codec,HylixValue,Storage,Result,Error,using,with_storage};
use cdk_rsx_platform::memory::VecMemory;
use std::collections::BTreeSet;

// The concrete witness delegates bytes/generations to the real Arena. This
// ledger checks disposal; it neither creates nor authorizes an owning edge.
struct Pool {arena:Arena<VecMemory>,live:BTreeSet<(u64,u64)>,retired:Vec<(u64,u64)>,fail:bool}
impl Pool {fn new()->Self{Self{arena:Arena::format(VecMemory::new(),[71;32]).unwrap(),live:BTreeSet::new(),retired:Vec::new(),fail:false}}}
impl Storage for Pool {
 fn frame_begin(&self,w:bool)->Result<()>{self.arena.frame_begin(w)}
 fn frame_finish(&mut self)->Result<()>{self.arena.frame_finish()}
 fn frame_discard(&self){self.arena.frame_discard()}
 fn allocate(&mut self,n:u64)->Result<Block>{let b=self.arena.allocate(n)?;assert!(self.live.insert((b.offset(),b.generation())));Ok(b)}
 fn deallocate(&mut self,b:Block)->Result<()>{if self.fail{return Err(Error::Bounds)}self.arena.deallocate(b)?;assert!(self.live.remove(&(b.offset(),b.generation())));self.retired.push((b.offset(),b.generation()));Ok(())}
 fn resize(&mut self,_:Block,_:u64)->Result<Block>{Err(Error::Bounds)}
 fn len(&self,b:Block)->Result<u64>{self.arena.len(b)}
 fn read(&self,b:Block,a:u64,v:&mut[u8])->Result<()>{self.arena.read(b,a,v)}
 fn write(&mut self,b:Block,a:u64,v:&[u8])->Result<()>{self.arena.write(b,a,v)}
}
#[derive(Codec)]
struct Edge {block:Block}
// SAFETY: fresh() creates the unique owning edge. Codec/ordinary Drop merely
// carry the descriptor; only this explicit retirement ends the allocation.
unsafe impl HylixValue for Edge {fn retire(self,s:&mut dyn Storage)->Result<()>{s.deallocate(self.block)}}
fn fresh<'s>(o:&'s ownership::Owners,v:u8)->ownership::Owned<'s,Edge>{unsafe{o.__produce(||with_storage(|s|{let block=s.allocate(1)?;s.write(block,0,&[v])?;Ok(Edge{block})}).unwrap())}}
fn byte(e:&Edge)->u8{with_storage(|s|{let mut v=[0];s.read(e.block,0,&mut v)?;Ok(v[0])}).unwrap()}
#[derive(Codec,HylixValue,OwnedRecord)]
struct Pair {a:Edge,b:Edge}
#[derive(Codec,HylixValue,OwnedRecord)]
struct Nested {pair:Pair,extra:Edge}
#[derive(Codec,HylixValue,OwnedRecord)]
struct Empty {}

#[test]
fn emitted_pair_roundtrip_retains_bytes_and_retires_once(){let mut s=Pool::new();using(&mut s,||{ownership::scope(|o|{
 let pair=Pair::from_owned_fields(o,PairFields{a:fresh(o,17),b:fresh(o,29)});
 let ids=(pair.a.block,pair.b.block);let fields=Pair::split_owned(pair);
 let pair=Pair::from_owned_fields(o,fields);
 assert_eq!((pair.a.block,pair.b.block),ids);assert_eq!((byte(&pair.a),byte(&pair.b)),(17,29));drop(pair);
 });Ok(())}).unwrap();assert!(s.live.is_empty());assert_eq!(s.retired.len(),2);assert_ne!(s.retired[0],s.retired[1]);}
#[test]
fn emitted_partial_drop_preserves_live_neighbor(){let mut s=Pool::new();using(&mut s,||{ownership::scope(|o|{
 let pair=Pair::from_owned_fields(o,PairFields{a:fresh(o,31),b:fresh(o,47)});
 let PairFields{a,b}=Pair::split_owned(pair);let bid=b.block;drop(a);
 assert_eq!(b.block,bid);assert_eq!(byte(&b),47);drop(b);
 });Ok(())}).unwrap();assert!(s.live.is_empty());assert_eq!(s.retired.len(),2);}
#[test]
fn emitted_nested_and_empty_brand_cleanup(){let mut s=Pool::new();using(&mut s,||{ownership::scope(|o|{
 let pair=Pair::from_owned_fields(o,PairFields{a:fresh(o,7),b:fresh(o,8)});
 let nested=Nested::from_owned_fields(o,NestedFields{pair,extra:fresh(o,9)});
 let fields=Nested::split_owned(nested);let nested=Nested::from_owned_fields(o,fields);
 assert_eq!((byte(&nested.pair.a),byte(&nested.pair.b),byte(&nested.extra)),(7,8,9));drop(nested);
 let empty=Empty::from_owned_fields(o,EmptyFields::default());let fields=Empty::split_owned(empty);
 drop(Empty::from_owned_fields(o,fields));
 });Ok(())}).unwrap();assert!(s.live.is_empty());assert_eq!(s.retired.len(),3);}
#[test]
fn forgotten_generated_field_refuses_normal_completion(){let mut s=Pool::new();let stopped=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||using(&mut s,||{ownership::scope(|o|{
 let pair=Pair::from_owned_fields(o,PairFields{a:fresh(o,1),b:fresh(o,2)});
 let PairFields{a,b}=Pair::split_owned(pair);std::mem::forget(a);drop(b);
 });Ok(())})));assert!(stopped.is_err());assert_eq!(s.live.len(),1);assert_eq!(s.retired.len(),1);
 assert!(using(&mut s,||Ok(())).is_err());}
#[test]
fn caught_partial_rebuild_panic_remains_quarantined(){let mut s=Pool::new();let stopped=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||using(&mut s,||{ownership::scope(|o|{
 let pair=Pair::from_owned_fields(o,PairFields{a:fresh(o,1),b:fresh(o,2)});
 let PairFields{a,b}=Pair::split_owned(pair);let caught=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||unsafe{a.__transfer(|_raw,_|{drop(b);panic!("interrupted raw-field reconstruction")})}));assert!(caught.is_err());
 });Ok(())})));assert!(stopped.is_err());assert_eq!(s.live.len(),1);assert_eq!(s.retired.len(),1);assert!(using(&mut s,||Ok(())).is_err());}
#[test]
fn retirement_error_cannot_complete_or_reenter(){let mut s=Pool::new();s.fail=true;let stopped=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||using(&mut s,||{ownership::scope(|o|{drop(fresh(o,1));});Ok(())})));assert!(stopped.is_err());assert_eq!(s.live.len(),1);assert!(s.retired.is_empty());assert!(using(&mut s,||Ok(())).is_err());}
