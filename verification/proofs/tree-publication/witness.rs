use super::*;
use creusot_std::logic::FMap;

// A constructive finite lower byte-Storage implementation. Its images are
// logical maps: this witnesses the stated provider premises, not Arena bytes.
pub(super) struct ImageStorage {images:Ghost<FMap<Block,Seq<u8>>>,first:Block,second:Block,turn:u8}
impl Storage for ImageStorage {
    #[logic(open(self))]
    fn image(self)->FMap<Block,Seq<u8>> {*self.images}
    #[logic(open(self))]
    fn room(self)->Int {
        pearlite! {if self.turn==0u8 && self.first!=self.second && nonnull(self.first) && nonnull(self.second)
            && !self.image().contains(self.first) && !self.image().contains(self.second) {2}
            else if self.turn==1u8 && nonnull(self.second) && !self.image().contains(self.second) {1}else{0}}
    }
    #[requires(self.room()>0 && len>0u64)]
    #[ensures((^self).room()==self.room()-1)]
    #[ensures(match result {Ok(block)=>nonnull(block) && !self.image().contains(block)
        && (^self).image().get(block)!=None && (^self).image().get(block).unwrap_logic().len()==len@
        && (forall<b:Block> b!=block ==> (^self).image().get(b)==self.image().get(b)),Err(_)=>false})]
    fn allocate(&mut self,len:u64)->Result<Block> {
        let block=if self.turn==0u8 {self.first}else{self.second};
        self.turn+=1;
        let blank=snapshot!(Seq::create(len@,|_:Int|0u8));
        ghost!{self.images.insert_ghost(block,blank.into_ghost().into_inner());};
        Ok(block)
    }
    #[requires(at==0u64 && self.image().get(block)!=None)]
    #[requires(bytes@.len()<=self.image().get(block).unwrap_logic().len())]
    #[ensures((^self).room()==self.room())]
    #[ensures(result==Ok(()))]
    #[ensures((^self).image().get(block)==Some(bytes@.concat(self.image().get(block).unwrap_logic().subsequence(bytes@.len(),self.image().get(block).unwrap_logic().len()))))]
    #[ensures(forall<b:Block> b!=block ==> (^self).image().get(b)==self.image().get(b))]
    fn write(&mut self,block:Block,at:u64,bytes:&[u8])->Result<()> {
        let next=snapshot!(bytes@.concat(self.image().get(block).unwrap_logic().subsequence(bytes@.len(),self.image().get(block).unwrap_logic().len())));
        ghost!{self.images.insert_ghost(block,next.into_ghost().into_inner());};
        Ok(())
    }
}

#[ensures(result@[0]==n && forall<i:Int> 1<=i && i<16 ==> result@[i]==0u8)]
pub(super) fn identity(n:u8)->Block {let mut b=[0u8;16];b[0]=n;b}

#[ensures(valid(result.0) && result.0.key_bytes==1536usize && result.0.value_bytes==0usize && result.0.capacity==3usize)]
#[ensures(shape(result.0,result.1) && result.1.count==4usize && result.1.leaf==leaf)]
#[ensures(key(result.0,result.1,0,0)==1u8 && key(result.0,result.1,1,0)==2u8 && key(result.0,result.1,2,0)==3u8 && key(result.0,result.1,3,0)==4u8)]
pub(super) fn overflow(leaf:bool)->(Layout,EncodedNode) {
    let layout=layout(1536,0);
    let mut node=layout.empty_encoded_checked(leaf);
    node.bytes.resize(layout.encoded_size_checked(4,leaf),0);
    node.count=4;node.bytes[..2].copy_from_slice(&[4u8,0u8]);
    node.bytes[8]=1;node.bytes[8+1536]=2;node.bytes[8+2*1536]=3;node.bytes[8+3*1536]=4;
    (layout,node)
}

#[requires(left@[0]==3u8)]
#[ensures(result.room()==2 && result.image().get(left)!=None && result.image().get(left).unwrap_logic().len()==layout.node_bytes@)]
pub(super) fn image_storage(layout:&Layout,left:Block)->ImageStorage {
    let first=identity(1);let second=identity(2);
    let initial=snapshot!(Seq::create(layout.node_bytes@,|_:Int|0u8));
    let images=ghost!{let mut map=FMap::new().into_inner();map.insert_ghost(left,initial.into_ghost().into_inner());map};
    ImageStorage{images,first,second,turn:0}
}

#[ensures(result==(3u8,4u8,4u64))]
fn reachable_zero_value_root()->(u8,u8,u64) {
    let (layout,node)=overflow(true);
    let left=identity(3);let mut storage=image_storage(&layout,left);
    let p=layout.split_overflow_checked(&mut storage,left,node).unwrap();
    let promoted=p.entry[0];
    let right_first=snapshot!(storage.image().get(p.right).unwrap_logic()[8]);
    let mut tree=Tree{root:left,len:3};
    tree.publish_root_checked(&mut storage,&layout,Some(p),4).unwrap();
    proof_assert!(storage.image().get(tree.root).unwrap_logic()[8]==3u8);
    proof_assert!(*right_first==4u8);
    proof_assert!(storage.room()==0);
    (promoted,4u8,tree.len)
}
