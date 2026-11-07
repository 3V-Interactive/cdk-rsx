#![feature(allocator_api)]
// Finite public-API witness. Symbolic native test tags are not ABI certificates.
use cdk_rsx_store::*;
use cdk_rsx_engine_nyxus::Nyxus;
use std::{cell::Cell,cmp::Ordering};
thread_local! {static DROPS:Cell<[u8;4]>=const{Cell::new([0;4])};}
struct Payload {tag:usize,value:u8}
impl Drop for Payload {fn drop(&mut self){let mut d=DROPS.get();d[self.tag]+=1;DROPS.set(d);}}
struct Key {order:u64,payload:Box<Payload,Nyxus>}
impl Key {fn new(order:u64,tag:usize,value:u8)->Self {Self{order,payload:Box::new_in(Payload{tag,value},Nyxus)}}}
impl std::borrow::Borrow<u64> for Key {fn borrow(&self)->&u64{&self.order}}
impl PartialEq for Key {fn eq(&self,other:&Self)->bool{self.order==other.order}}
impl Eq for Key {}
impl PartialOrd for Key {fn partial_cmp(&self,other:&Self)->Option<Ordering>{Some(self.cmp(other))}}
impl Ord for Key {fn cmp(&self,other:&Self)->Ordering{self.order.cmp(&other.order)}}
unsafe impl NyxusData for Key {const __NYXUS_POLICY:[u8;32]=[3;32];}
struct Root;
struct Leaf;
module_children! {struct Children {entries:ChildMap<Key,Leaf>,moved:ChildMap<Key,Leaf>,sibling:ChildSlot<Leaf>}}
unsafe impl ModuleMemory for Root {type Data=u64;type Children=Children;const CONTRACT:[u8;32]=[4;32];fn physical_contract()->[u8;32]{[36;32]}}
unsafe impl ModuleMemory for Leaf {type Data=u64;type Children=();const CONTRACT:[u8;32]=[5;32];fn physical_contract()->[u8;32]{[37;32]}}
const ROOT:MemoryKey<Root>=unsafe{MemoryKey::new()};
const LEAF:MemoryKey<Leaf>=unsafe{MemoryKey::new()};
fn main(){
    let value:u8=std::env::args().nth(1).unwrap().parse().unwrap();
    let store=Store::default();
    let actor=store.install(&ROOT,|scope|{
        let root=scope.create(&ROOT,91)?;let children=root.reference().children(scope,&ROOT)?;
        for (order,tag) in [(20,1),(30,2),(10,0)] {let leaf=scope.create(&LEAF,order)?;children.entries.attach(scope,Key::new(order,tag,value),leaf)?;}
        children.sibling.attach(scope,scope.create(&LEAF,73)?)?;drop(children);Ok(root)
    }).unwrap();
    let (old,middle,sibling)=actor.read(|scope,root|{let c=root.children(scope,&ROOT)?;
        Ok((c.entries.reference(scope,&10)?.unwrap(),c.entries.reference(scope,&20)?.unwrap(),c.sibling.reference(scope)?.unwrap()))
    }).unwrap();
    actor.with(|scope,root|{let c=root.children(scope,&ROOT)?;assert_eq!(c.entries.clear(scope,0)?,0);assert_eq!(c.entries.clear(scope,1)?,1);assert_eq!(c.entries.len(),2);Ok(())}).unwrap();
    assert_eq!(DROPS.get(),[1,0,0,0]);
    let key=actor.with(|scope,root|{let c=root.children(scope,&ROOT)?;let (key,child)=c.entries.take_first(scope)?.unwrap();
        assert_eq!(key.order,20);assert_eq!(key.payload.value,value);assert_eq!(child.reference().identity(),middle.identity());
        let original=&*key.payload as *const Payload;c.moved.attach(scope,Key::new(99,3,value),child)?;
        assert_eq!(original,&*key.payload as *const Payload);assert_eq!(c.entries.len(),1);assert_eq!(DROPS.get(),[1,0,0,0]);Ok(key)
    }).unwrap();
    assert_eq!(key.payload.value,value);drop(key);assert_eq!(DROPS.get(),[1,1,0,0]);
    actor.read(|scope,root|{let c=root.children(scope,&ROOT)?;assert!(matches!(old.read(scope,&LEAF),Err(Error::Stale)));
        assert_eq!(*middle.read(scope,&LEAF)?,20);assert_eq!(*sibling.read(scope,&LEAF)?,73);
        assert_eq!(c.moved.reference(scope,&99)?.unwrap().identity(),middle.identity());Ok(())}).unwrap();
    actor.with(|scope,root|{let c=root.children(scope,&ROOT)?;assert_eq!(c.entries.clear(scope,usize::MAX)?,1);assert!(c.entries.take_first(scope)?.is_none());
        assert_eq!(c.moved.clear(scope,usize::MAX)?,1);assert_eq!(*sibling.read(scope,&LEAF)?,73);Ok(())}).unwrap();
    assert_eq!(DROPS.get(),[1,1,1,1]);
    actor.read(|scope,_|{assert!(matches!(middle.read(scope,&LEAF),Err(Error::Stale)));assert_eq!(*sibling.read(scope,&LEAF)?,73);Ok(())}).unwrap();
    println!("STORE_CHILDMAP_NATIVE_OK");
}
