// Explicit finite encoded-node/codec contract, not a stable allocator proof.
use core::marker::PhantomData;
use std::cell::RefCell;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Block(usize);
impl Block { pub const NULL:Self=Self(0); pub fn is_null(self)->bool {self.0==0} }
#[derive(Debug)] pub enum Error { Corrupt(&'static str), InvalidInput(&'static str) }
pub type Result<T> = core::result::Result<T,Error>;
pub fn must<T>(value:Result<T>)->T {value.unwrap()}
pub trait HylixValue:Sized {
    fn pack(&self)->[u8;6];
    fn unpack(bytes:[u8;6])->Self;
    fn retire(self,storage:&mut dyn Storage)->Result<()>;
}
pub trait Key:HylixValue {}
impl HylixValue for u8 {
    fn pack(&self)->[u8;6] {[*self,0,0,0,0,0]}
    fn unpack(bytes:[u8;6])->Self {bytes[0]}
    fn retire(self,_:&mut dyn Storage)->Result<()> {Ok(())}
}
impl Key for u8 {}
#[derive(Clone,Copy)]
pub struct EncodedNode {leaf:bool,count:usize,keys:[[u8;6];3],values:[[u8;6];3],children:[Block;4]}
pub struct Node<K,V> {entries:std::vec::Vec<(K,V)>,children:std::vec::Vec<Block>}
impl<K,V> Node<K,V> {fn leaf()->Self {Self {entries:std::vec::Vec::new(),children:std::vec::Vec::new()}}}
pub trait Storage {
    fn read(&self,block:Block)->Result<EncodedNode>;
    fn allocate(&mut self,node:EncodedNode)->Result<Block>;
    fn deallocate(&mut self,block:Block)->Result<()>;
    fn retire_edge(&mut self,id:u8)->Result<()>;
}
pub struct Image {nodes:[Option<EncodedNode>;12],retired:[u8;10],allocated:usize,freed:usize}
impl Image {fn empty()->Self {Self {nodes:[None;12],retired:[0;10],allocated:0,freed:0}}}
impl Storage for Image {
    fn read(&self,block:Block)->Result<EncodedNode> {Ok(self.nodes[block.0-1].expect("live encoded node"))}
    fn allocate(&mut self,node:EncodedNode)->Result<Block> {
        assert!(node.count<=3,"MODEL_NODE_CAPACITY");
        for index in 0..12 {if self.nodes[index].is_none(){self.nodes[index]=Some(node);self.allocated+=1;return Ok(Block(index+1));}}
        panic!("finite supplied arena exhausted")
    }
    fn deallocate(&mut self,block:Block)->Result<()> {
        assert!(self.nodes[block.0-1].take().is_some(),"MODEL_EXCLUSIVE_NODE_RELEASE");self.freed+=1;Ok(())
    }
    fn retire_edge(&mut self,id:u8)->Result<()> {self.retired[id as usize]+=1;Ok(())}
}
thread_local! {static IMAGE:RefCell<Image>=RefCell::new(Image::empty());}
pub fn with_storage<R>(run:impl FnOnce(&mut dyn Storage)->Result<R>)->Result<R> {IMAGE.with(|image|run(&mut *image.borrow_mut()))}
fn reset() {IMAGE.with(|image|*image.borrow_mut()=Image::empty());}
fn retired()->[u8;10] {IMAGE.with(|image|image.borrow().retired)}
fn nodes()->(usize,usize,usize) {IMAGE.with(|image| {let image=image.borrow();(image.allocated,image.freed,image.nodes.iter().filter(|n|n.is_some()).count())})}

pub mod map {
    use super::*;
    pub struct Map<K:HylixValue,V:HylixValue> {pub(super) root:Block,pub(super) len:u64,pub(super) marker:PhantomData<fn()->(K,V)>}
    impl<K:HylixValue,V:HylixValue> Map<K,V> {
        pub const CAPACITY:usize=3;
        pub fn new()->Self {Self {root:Block::NULL,len:0,marker:PhantomData}}
        fn read_encoded(storage:&dyn Storage,block:Block)->Result<EncodedNode> {storage.read(block)}
        fn key_at(node:&EncodedNode,index:usize)->Result<K> {assert!(index<node.count,"MODEL_KEY_BOUND");Ok(K::unpack(node.keys[index]))}
        fn value_at(node:&EncodedNode,index:usize)->Result<V> {assert!(index<node.count,"MODEL_VALUE_BOUND");Ok(V::unpack(node.values[index]))}
        fn child_at(node:&EncodedNode,index:usize)->Result<Option<Block>> {assert!(index<=node.count,"MODEL_CHILD_BOUND");Ok(Some(node.children[index]))}
        fn allocate_node(storage:&mut dyn Storage,node:&Node<K,V>)->Result<Block> {
            let mut encoded=EncodedNode {leaf:node.children.is_empty(),count:node.entries.len(),keys:[[0;6];3],values:[[0;6];3],children:[Block::NULL;4]};
            for (index,(key,value)) in node.entries.iter().enumerate() {encoded.keys[index]=key.pack();encoded.values[index]=value.pack();}
            for (index,child) in node.children.iter().enumerate() {encoded.children[index]=*child;}
            storage.allocate(encoded)
        }
        // General-map operations are excluded from the finite source theorem;
        // complete production pop/insert/filter/collision paths run natively.
        pub fn pop_first(&mut self)->Option<(K,V)> {unimplemented!("native-only general map")}
        pub fn insert(&mut self,_:K,_:V)->Option<V> {unimplemented!("native-only general map")}
    }
    impl<K:HylixValue,V:HylixValue> Default for Map<K,V> {fn default()->Self{Self::new()}}
    impl<K:HylixValue,V:HylixValue> HylixValue for Map<K,V> {
        fn pack(&self)->[u8;6] {unimplemented!("not encoded as a nested map")}
        fn unpack(_:[u8;6])->Self {unimplemented!("not decoded as a nested map")}
        fn retire(self,storage:&mut dyn Storage)->Result<()> {
            fn tree<K:HylixValue,V:HylixValue>(storage:&mut dyn Storage,block:Block)->Result<()> {
                if block.is_null(){return Ok(())} let node=storage.read(block)?;
                for index in 0..node.count {K::unpack(node.keys[index]).retire(storage)?;V::unpack(node.values[index]).retire(storage)?;}
                if !node.leaf {for index in 0..=node.count {tree::<K,V>(storage,node.children[index])?;}}
                storage.deallocate(block)
            }
            tree::<K,V>(storage,self.root)
        }
    }
    pub fn seed<V:HylixValue>(keys:[u8;5],values:[V;5])->Map<u8,V> {
        let [a,b,c,d,e]=values;
        let left=Node {entries:std::vec![(keys[0],a),(keys[1],b)],children:std::vec![]};
        let right=Node {entries:std::vec![(keys[3],d),(keys[4],e)],children:std::vec![]};
        let l=must(with_storage(|s|Map::allocate_node(s,&left)));
        let r=must(with_storage(|s|Map::allocate_node(s,&right)));
        let root=Node {entries:std::vec![(keys[2],c)],children:std::vec![l,r]};
        Map {root:must(with_storage(|s|Map::allocate_node(s,&root))),len:5,marker:PhantomData}
    }
    pub fn rows<V:HylixValue>(map:&Map<u8,V>)->std::vec::Vec<(u8,V)> {
        fn walk<V:HylixValue>(block:Block,out:&mut std::vec::Vec<(u8,V)>) {
            if block.is_null(){return} let n=must(with_storage(|s|s.read(block)));
            for index in 0..n.count {if !n.leaf{walk(n.children[index],out)}out.push((u8::unpack(n.keys[index]),V::unpack(n.values[index])));}
            if !n.leaf{walk(n.children[n.count],out)}
        }
        let mut out=std::vec::Vec::new();walk(map.root,&mut out);out
    }
    // Complete exact SDK map_build.rs is staged here by the runner.
    pub(super) mod build;
}
pub use map::Map;

// Narrow successful-frame contract. Context validity and loan exclusion are
// supplied by Store/Hylix consumers; these fixtures do not prove that layer.
#[derive(Default)] pub struct ContextLoan;
impl ContextLoan {fn new()->Result<Self>{Ok(Self)}fn check(&self)->Result<()>{Ok(())}}
fn context_id()->Result<u64>{Ok(7)}
fn unwinding()->bool {false}

struct Edge(u8);
impl HylixValue for Edge {
    fn pack(&self)->[u8;6]{[self.0,0,0,0,0,0]}
    fn unpack(bytes:[u8;6])->Self{Self(bytes[0])}
    fn retire(self,storage:&mut dyn Storage)->Result<()> {storage.retire_edge(self.0)}
}
struct Old {unchanged:u8,child:Edge,obsolete:Edge}
struct New {unchanged:u8,child:Edge,added:u8}
impl HylixValue for Old {
    fn pack(&self)->[u8;6]{[self.unchanged,self.child.0,self.obsolete.0,0,0,0]}
    fn unpack(b:[u8;6])->Self{Self{unchanged:b[0],child:Edge(b[1]),obsolete:Edge(b[2])}}
    fn retire(self,s:&mut dyn Storage)->Result<()>{self.child.retire(s)?;self.obsolete.retire(s)}
}
impl HylixValue for New {
    fn pack(&self)->[u8;6]{[self.unchanged,self.child.0,self.added,0,0,0]}
    fn unpack(b:[u8;6])->Self{Self{unchanged:b[0],child:Edge(b[1]),added:b[2]}}
    fn retire(self,s:&mut dyn Storage)->Result<()>{self.child.retire(s)}
}
