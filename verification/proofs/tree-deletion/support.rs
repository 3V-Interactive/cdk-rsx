// Explicit successful decoder/Storage instance for one supplied four-slot
// native image. It is not the Hylix Arena, a physical codec, or a provider.
use core::marker::PhantomData;
type Result<T> = core::result::Result<T, ()>;
const NODE_HEADER: usize = 8;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Block([u8; 16]);
impl Block {
    const SIZE: usize = 16;
    const NULL: Self = Self([0; 16]);
    fn id(id: u8) -> Self { let mut b=[0;16]; b[0]=id; Self(b) }
}
trait Width { const SIZE: usize; }
struct W<const N: usize>;
impl<const N: usize> Width for W<N> { const SIZE: usize=N; }
struct Map<K,V> { root: Block, len:u64, marker:PhantomData<fn()->(K,V)> }
trait Storage {
    fn read_node(&self,block:Block)->Result<EncodedNode>;
    fn write(&mut self,block:Block,at:usize,bytes:&[u8])->Result<()>;
    fn deallocate(&mut self,block:Block)->Result<()>;
}
struct Image { nodes: [Option<EncodedNode>;4], released: [bool;4] }
impl Image {
    fn fresh(parent:EncodedNode,left:EncodedNode,right:EncodedNode,outside:EncodedNode)->Self {
        Self {nodes:[Some(parent),Some(left),Some(right),Some(outside)],released:[false;4]}
    }
    fn index(block:Block)->usize { (block.0[0]-1) as usize }
}
impl Storage for Image {
    fn read_node(&self,block:Block)->Result<EncodedNode> {
        Ok(self.nodes[Self::index(block)].as_ref().unwrap().clone())
    }
    fn write(&mut self,block:Block,at:usize,bytes:&[u8])->Result<()> {
        let node=self.nodes[Self::index(block)].as_mut().unwrap();
        // Decode the exact supplied successful header instance after a write.
        node.bytes.resize(at+bytes.len(),0);
        node.bytes[at..at+bytes.len()].copy_from_slice(bytes);
        node.bytes.truncate(bytes.len());
        node.count=u16::from_le_bytes([bytes[0],bytes[1]]) as usize;
        node.leaf=bytes[2]!=0;
        Ok(())
    }
    fn deallocate(&mut self,block:Block)->Result<()> {
        let i=Self::index(block);
        release_check(self,i);
        self.nodes[i]=None;
        self.released[i]=true;
        Ok(())
    }
}
impl<K:Width,V:Width> Map<K,V> {
    // These are the supplied byte decoder/geometry contracts, not selected
    // production codec or full encoded-node validation bodies.
    // Source-selected CAPACITY/DEGREE are emitted in the other impl.
    fn read_remove_node(storage:&dyn Storage,block:Block)->Result<EncodedNode> {
        storage.read_node(block)
    }
    fn child_at(node:&EncodedNode,index:usize)->Result<Option<Block>> {
        if node.leaf { return Ok(None); }
        let at=Self::children_at(node.count)+index*Block::SIZE;
        let mut value=[0;16]; value.copy_from_slice(&node.bytes[at..at+16]);
        Ok(Some(Block(value)))
    }
}

fn node<const K:usize,const V:usize>(count:usize,leaf:bool)->EncodedNode {
    // A whole symbolic array avoids per-element generator loop expansion. Its
    // initialized prefix has independent unconstrained bytes at every offset.
    #[cfg(kani)] let image: [u8;1024]=kani::any();
    #[cfg(not(kani))] let image: [u8;1024]=native_image();
    let mut bytes=image[..Map::<W<K>,W<V>>::encoded_size(count,leaf)].to_vec();
    bytes[..2].copy_from_slice(&(count as u16).to_le_bytes()); bytes[2]=u8::from(leaf);
    EncodedNode {bytes,count,leaf}
}
fn children<const K:usize,const V:usize>(node:&mut EncodedNode,ids:&[u8]) {
    for (i,id) in ids.iter().enumerate() {
        let at=Map::<W<K>,W<V>>::children_at(node.count)+i*16;
        node.bytes[at..at+16].copy_from_slice(&Block::id(*id).0);
    }
}
fn key<const K:usize,const V:usize>(node:&EncodedNode,row:usize)->&[u8] {
    &node.bytes[8+row*K..8+(row+1)*K]
}
fn value<const K:usize,const V:usize>(node:&EncodedNode,row:usize)->&[u8] {
    let base=8+node.count*K; &node.bytes[base+row*V..base+(row+1)*V]
}
fn child<const K:usize,const V:usize>(node:&EncodedNode,index:usize)->&[u8] {
    let base=8+node.count*(K+V); &node.bytes[base+index*16..base+(index+1)*16]
}

fn release_check(image:&Image,i:usize) {assert!(image.nodes[i].is_some() && !image.released[i],"DELETION_STORAGE_RELEASES_LIVE_NODE_ONCE");}

// A universally quantified in-bounds point, independent at each call. The
// source transition still moves every byte; only the observations use a probe.
fn probe(bound:usize)->usize {
    #[cfg(kani)] {let q:u16=kani::any();kani::assume((q as usize)<bound);q as usize}
    #[cfg(not(kani))] {let _=bound;0}
}
fn neighbor()->Box<[u8;16]> {
    #[cfg(kani)] {Box::new(kani::any())}
    #[cfg(not(kani))] {Box::new([91;16])}
}

#[cfg(not(kani))]
fn native_image()->[u8;1024] {
    use std::sync::atomic::{AtomicUsize,Ordering};
    static NEXT:AtomicUsize=AtomicUsize::new(1);
    let seed=NEXT.fetch_add(1,Ordering::Relaxed);
    std::array::from_fn(|i| i.wrapping_mul(37).wrapping_add(seed.wrapping_mul(71)) as u8)
}
