//! Rooted native Cell mechanism screen, not IC instructions or application time.
use cdk_rsx_store::{Codec, Memory, MemoryContract, Native, Persistent, Result, Retained, Store, StoreId, StoreRead, StoreWrite, VecMemory, memory::{RetainedRegion,RetainedRegionMut}, module::Module, retained::Cell};
use std::{cell::RefCell, hint::black_box, time::Instant};

#[derive(Clone,Copy,Default)]
struct Counts { read_calls:u64, read_bytes:u64, write_calls:u64, write_bytes:u64, borrow_calls:u64, borrow_bytes:u64, borrow_mut_calls:u64, borrow_mut_bytes:u64, region_calls:u64 }
struct Observed<const CAPTURE:bool> { inner:VecMemory, counts:RefCell<Counts> }
impl<const CAPTURE:bool> Observed<CAPTURE> { fn new()->Self{Self{inner:VecMemory::new(),counts:RefCell::new(Counts::default())}} }
// SAFETY: This wrapper owns its backing; shared observations cannot mutate payload bytes, and I/O delegates.
unsafe impl<const CAPTURE:bool> Memory for Observed<CAPTURE> {
    fn fresh_store_id(&self)->Result<StoreId>{self.inner.fresh_store_id()}
    fn expected_store_id(&self)->Option<StoreId>{self.inner.expected_store_id()}
    fn validate_store_id(&self,id:StoreId)->Result<()>{self.inner.validate_store_id(id)}
    fn len(&self)->u64{self.inner.len()}
    fn grow_to(&mut self,len:u64)->Result<()>{self.inner.grow_to(len)}
    fn read(&self,offset:u64,out:&mut[u8])->Result<()>{if CAPTURE {let mut c=self.counts.borrow_mut();c.read_calls+=1;c.read_bytes+=out.len() as u64;}self.inner.read(offset,out)}
    fn write(&mut self,offset:u64,value:&[u8])->Result<()>{if CAPTURE {let c=self.counts.get_mut();c.write_calls+=1;c.write_bytes+=value.len() as u64;}self.inner.write(offset,value)}
    fn with_bytes<T>(&self,offset:u64,len:usize,scratch:&mut Vec<u8>,f:impl FnOnce(&[u8])->Result<T>)->Result<T>{self.inner.with_bytes(offset,len,scratch,f)}
    fn with_retained_bytes<T>(&self,offset:u64,len:usize,f:impl FnOnce(&[u8])->Result<T>)->Result<T>{if CAPTURE {let mut c=self.counts.borrow_mut();c.borrow_calls+=1;c.borrow_bytes+=len as u64;}self.inner.with_retained_bytes(offset,len,f)}
    fn with_retained_bytes_mut<T>(&mut self,offset:u64,len:usize,f:impl FnOnce(&mut[u8])->Result<T>)->Result<T>{if CAPTURE {let c=self.counts.get_mut();c.borrow_mut_calls+=1;c.borrow_mut_bytes+=len as u64;}self.inner.with_retained_bytes_mut(offset,len,f)}
    fn with_retained_region<T>(&self,f:impl FnOnce(RetainedRegion<'_>)->Result<T>)->Result<T>{if CAPTURE {self.counts.borrow_mut().region_calls+=1;}self.inner.with_retained_region(f)}
    fn with_retained_region_mut<T>(&mut self,f:impl FnOnce(RetainedRegionMut<'_>)->Result<T>)->Result<T>{self.inner.with_retained_region_mut(f)}
    fn with_retained_pair<T>(&mut self,a:(u64,usize),b:(u64,usize),f:impl FnOnce(&[u8],&mut[u8])->Result<T>)->Result<T>{self.inner.with_retained_pair(a,b,f)}
}
#[derive(Persistent)]
struct Root<H:Codec> { cell:Option<H> }
impl<H:Codec> MemoryContract for Root<H> { const VERSION:u32=1; }

#[repr(C)]
#[derive(Clone,Copy,Retained)]
struct Owning<const N:usize> { counter:u64,padding:[u64;N],left:Cell<u64>,right:Cell<u64> }
trait Head:Native {
    fn new(write:&mut dyn StoreWrite)->Result<Self>;
    fn counter(&self)->u64;
    fn increment(&mut self);
    fn check(&self,read:&dyn cdk_rsx_store::StoreRead)->Result<()>;
}
impl<const N:usize> Head for [u64;N] {
    fn new(_: &mut dyn StoreWrite)->Result<Self>{let mut v=[0x5a;N];v[0]=0;Ok(v)}
    fn counter(&self)->u64{self[0]}
    fn increment(&mut self){self[0]+=1;}
    fn check(&self,_:&dyn cdk_rsx_store::StoreRead)->Result<()>{assert!(self[1..].iter().all(|v|*v==0x5a));Ok(())}
}
impl<const N:usize> Head for Owning<N> {
    fn new(write:&mut dyn StoreWrite)->Result<Self>{let child=Cell::new(write,77u64)?;Ok(Self{counter:0,padding:[0x5a;N],left:child,right:child})}
    fn counter(&self)->u64{self.counter}
    fn increment(&mut self){self.counter+=1;}
    fn check(&self,read:&dyn cdk_rsx_store::StoreRead)->Result<()>{assert!(self.padding.iter().all(|v|*v==0x5a));assert_eq!(self.left,self.right);assert_eq!(read.inbound_refs(self.left.id())?,2);assert_eq!(self.left.get(read)?,77);Ok(())}
}

fn run<T:Head,const CAPTURE:bool>(name:&str,mode:&str,scopes:u64,repeats:u64,trial:u32)->Result<()> {
    let mut store=Store::format(Observed::<CAPTURE>::new())?;
    let root=Module::<Root<Cell<T>>>::create(&mut store,|_|Ok(Root{cell:None}))?;
    let initial=store.stats()?;
    let cell=root.update(&mut store,|write,root|{let value=T::new(write)?;let cell=Cell::new(write,value)?;root.cell=Some(cell);Ok(cell)})?;
    store=Store::open(store.into_memory())?;
    store.write(root.owner(),|_|Ok(()))?;
    let initial_revision=store.read(root.owner(),|read|Ok(read.meta(cell.id())?.revision))?;
    *store.memory().counts.borrow_mut()=Counts::default();
    let start=Instant::now();
    for _ in 0..scopes {
        if mode=="read" {
            store.read(root.owner(),|read|{for _ in 0..repeats {black_box(cell.get(read)?.counter());}Ok(())})?;
        } else {
            assert_eq!(mode,"edit");
            store.write(root.owner(),|write|{for _ in 0..repeats {let mut value=cell.get(write)?;value.increment();cell.set(write,value)?;}Ok(())})?;
        }
    }
    let elapsed=start.elapsed().as_nanos();
    let c=*store.memory().counts.borrow();
    let expected=if mode=="edit" {scopes*repeats}else{0};
    store.read(root.owner(),|read|{let v=cell.get(read)?;assert_eq!(v.counter(),expected);v.check(read)})?;
    let saved=store.read(root.owner(),|read|read.meta(cell.id()))?;
    assert_eq!(saved.revision,initial_revision+expected);
    store=Store::open(store.into_memory())?;
    store.read(root.owner(),|read|{let v=cell.get(read)?;assert_eq!(v.counter(),expected);v.check(read)})?;
    root.update(&mut store,|_,root|{root.cell=None;Ok(())})?;
    let mut drained=false;
    for _ in 0..1024 {if !store.reclaim(root.owner(),1)?.pending {drained=true;break;}}
    assert!(drained);
    let final_stats=store.stats()?;
    assert_eq!(final_stats.live_resources,initial.live_resources);
    assert_eq!(final_stats.retired_resources,0);
    println!("{name},{mode},{scopes},{repeats},{trial},{},{elapsed},{},{},{},{},{},{},{},{},{}",size_of::<T::Slot>(),c.read_calls,c.read_bytes,c.write_calls,c.write_bytes,c.borrow_calls,c.borrow_bytes,c.borrow_mut_calls,c.borrow_mut_bytes,c.region_calls);
    println!("capture,{CAPTURE}");
    Ok(())
}
fn main()->Result<()> {
    let args:Vec<_>=std::env::args().collect();
    let name=args.get(1).map(String::as_str).unwrap_or("1632");
    let mode=args.get(2).map(String::as_str).unwrap_or("edit");
    let scopes=args.get(3).map(|v|v.parse().unwrap()).unwrap_or(2000);
    let repeats=args.get(4).map(|v|v.parse().unwrap()).unwrap_or(1);
    let trial=args.get(5).map(|v|v.parse().unwrap()).unwrap_or(0);
    if args.get(6).is_some_and(|value|value=="counts") {dispatch::<true>(name,mode,scopes,repeats,trial)} else {dispatch::<false>(name,mode,scopes,repeats,trial)}
}
fn dispatch<const CAPTURE:bool>(name:&str,mode:&str,scopes:u64,repeats:u64,trial:u32)->Result<()> {
    match name {
        "8"=>run::<[u64;1],CAPTURE>(name,mode,scopes,repeats,trial),
        "64"=>run::<[u64;8],CAPTURE>(name,mode,scopes,repeats,trial),
        "304"=>run::<[u64;38],CAPTURE>(name,mode,scopes,repeats,trial),
        "1632"=>run::<[u64;204],CAPTURE>(name,mode,scopes,repeats,trial),
        "65536"=>run::<[u64;8192],CAPTURE>(name,mode,scopes,repeats,trial),
        "own304"=>run::<Owning<29>,CAPTURE>(name,mode,scopes,repeats,trial),
        "own1632"=>run::<Owning<195>,CAPTURE>(name,mode,scopes,repeats,trial),
        _=>panic!("unknown case"),
    }
}
