// Explicit finite encoded-node/codec contract, not a stable allocator proof.
use core::marker::PhantomData;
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
pub struct Image {nodes:[Option<EncodedNode>;6],retired:[u8;10],allocated:usize,freed:usize}
impl Image {fn empty()->Self {Self {nodes:[None;6],retired:[0;10],allocated:0,freed:0}}}
impl Storage for Image {
    fn read(&self,block:Block)->Result<EncodedNode> {let node=self.nodes[block.0-1].expect("live encoded node");model_node_capacity(node.count);Ok(node)}
    fn allocate(&mut self,node:EncodedNode)->Result<Block> {
        model_node_capacity(node.count);
        let index=self.allocated;model_fresh_slot(index<6 && self.nodes[index].is_none());
        self.nodes[index]=Some(node);self.allocated+=1;Ok(Block(index+1))
    }
    fn deallocate(&mut self,block:Block)->Result<()> {
        model_unique_release(self.nodes[block.0-1].take().is_some());self.freed+=1;Ok(())
    }
    fn retire_edge(&mut self,id:u8)->Result<()> {self.retired[id as usize]+=1;Ok(())}
}
// One initialized owner for this single-threaded finite source specialization.
// The asserted flag forbids creating a second reference while a callback holds
// the first. No reference into this fixture can escape with_storage's callback.
static mut IMAGE:Image=Image{nodes:[None;6],retired:[0;10],allocated:0,freed:0};
static mut BORROWED:bool=false;
pub fn with_storage<R>(run:impl FnOnce(&mut dyn Storage)->Result<R>)->Result<R> {
    unsafe {
        model_exclusive_access(!BORROWED);BORROWED=true;
        let result=run(&mut *core::ptr::addr_of_mut!(IMAGE));
        BORROWED=false;result
    }
}
fn reset() {unsafe {model_exclusive_access(!BORROWED);IMAGE=Image::empty();}}
fn retired()->[u8;10] {unsafe {model_exclusive_access(!BORROWED);IMAGE.retired}}
fn retired_prefix(count:usize)->bool {
    let drops=retired();let mut relation=true;
    for i in 0..5 {relation=relation && drops[i]==u8::from(i<count) && drops[i+5]==u8::from(i+5<count);}
    relation
}
fn nodes()->(usize,usize,usize) {unsafe {model_exclusive_access(!BORROWED);(IMAGE.allocated,IMAGE.freed,IMAGE.allocated-IMAGE.freed)}}

pub mod map {
    use super::*;
    pub struct Map<K:HylixValue,V:HylixValue> {pub(super) root:Block,pub(super) len:u64,pub(super) marker:PhantomData<fn()->(K,V)>}
    impl<K:HylixValue,V:HylixValue> Map<K,V> {
        pub const CAPACITY:usize=3;
        pub fn new()->Self {Self {root:Block::NULL,len:0,marker:PhantomData}}
        fn read_encoded(storage:&dyn Storage,block:Block)->Result<EncodedNode> {storage.read(block)}
        fn key_at(node:&EncodedNode,index:usize)->Result<K> {model_key_bound(index,node.count);Ok(K::unpack(node.keys[index]))}
        fn value_at(node:&EncodedNode,index:usize)->Result<V> {model_value_bound(index,node.count);Ok(V::unpack(node.values[index]))}
        fn child_at(node:&EncodedNode,index:usize)->Result<Option<Block>> {model_child_bound(index,node.count);Ok(Some(node.children[index]))}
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
            fn entries<K:HylixValue,V:HylixValue>(s:&mut dyn Storage,node:EncodedNode)->Result<()> {
                for index in 0..3 {if index<node.count {K::unpack(node.keys[index]).retire(s)?;V::unpack(node.values[index]).retire(s)?;}}Ok(())
            }
            if self.root.is_null(){return Ok(())}
            let root=storage.read(self.root)?;
            if !root.leaf {
                for index in 0..4 {if index<=root.count {
                    let block=root.children[index];let child=storage.read(block)?;
                    model_leaf_embedding(child.leaf);entries::<K,V>(storage,child)?;storage.deallocate(block)?;
                }}
            }
            entries::<K,V>(storage,root)?;storage.deallocate(self.root)
        }
    }

    pub fn seed<V:HylixValue>(keys:[u8;5],values:[V;5])->Map<u8,V> {
        let [a,b,c,d,e]=values;
        let mut left=Node::leaf();left.entries.push((keys[0],a));left.entries.push((keys[1],b));
        let mut right=Node::leaf();right.entries.push((keys[3],d));right.entries.push((keys[4],e));
        let l=must(with_storage(|s|Map::allocate_node(s,&left)));
        let r=must(with_storage(|s|Map::allocate_node(s,&right)));
        let mut root=Node::leaf();root.entries.push((keys[2],c));root.children.push(l);root.children.push(r);
        Map {root:must(with_storage(|s|Map::allocate_node(s,&root))),len:5,marker:PhantomData}
    }
    pub fn rows<V:HylixValue>(map:&Map<u8,V>)->std::vec::Vec<(u8,V)> {
        fn entries<V:HylixValue>(n:EncodedNode,out:&mut std::vec::Vec<(u8,V)>) {
            for i in 0..3 {if i<n.count {out.push((u8::unpack(n.keys[i]),V::unpack(n.values[i])));}}
        }
        let mut out=std::vec::Vec::new();if map.root.is_null(){return out}
        let n=must(with_storage(|s|s.read(map.root)));
        if n.leaf {entries(n,&mut out)} else {
            for i in 0..4 {if i<=n.count {
                let child=must(with_storage(|s|s.read(n.children[i])));model_leaf_embedding(child.leaf);entries(child,&mut out);
                if i<n.count {out.push((u8::unpack(n.keys[i]),V::unpack(n.values[i])));}
            }}
        }
        out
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
