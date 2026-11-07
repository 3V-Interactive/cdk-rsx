use creusot_std::prelude::*;

// Typed row/stream and successful target-storage contracts. No byte codec,
// allocator, physical owner or source-node reuse theorem is asserted here.
pub type Row = (u64,u64);
#[logic]
#[variant(exponent)]
pub fn power(base:Int,exponent:Int)->Int {
    pearlite! {if exponent<=0 {1} else {base*power(base,exponent-1)}}
}
pub struct Node { pub entries:Vec<Row>, pub children:Vec<u64> }
impl Node {
        #[ensures(result.entries@.len()==0 && result.children@.len()==0)]
    LEAF_ITEM
}
pub trait Next:Sized {
    #[logic] fn valid(self)->bool;
    #[logic] fn contents(self)->Seq<Row>;
    #[requires(self.valid() && self.contents().len()>0)]
    #[ensures(result==self.contents()[0])]
    #[ensures((^self).contents()==self.contents().tail())]
    #[ensures((^self).valid())]
        fn take(&mut self)->Row;
}
pub trait StoreModel:Sized {
    #[logic] fn valid(self)->bool;
    #[logic] fn live(self,id:u64)->bool;
    #[logic] fn sequence(self,id:u64)->Seq<Row>;
    #[logic] fn fuel(self)->Int;
}
pub trait Storage:StoreModel {
    #[requires(self.valid() && self.fuel()>0)]
    #[requires(valid_node(*node,*self))]
    #[requires(4usize<=fanout && fanout<=32usize && fanout@%2==0 && node.entries@.len()<fanout@)]
    #[ensures(result!=0u64 && (^self).live(result) && !self.live(result))]
    #[ensures((^self).sequence(result)==node_sequence(*node,*self))]
    #[ensures((^self).fuel()==self.fuel()-1)]
    #[ensures((^self).valid())]
    #[ensures(forall<id:u64> self.live(id) ==> (^self).live(id) && (^self).sequence(id)==self.sequence(id))]
    fn allocate_node(&mut self,node:&Node,fanout:usize)->u64;
}
#[logic(open)]
pub fn valid_node<S:StoreModel>(node:Node,storage:S)->bool {
    pearlite! { (node.children@.len()==0 || node.children@.len()==node.entries@.len()+1)
        && forall<i:Int> 0<=i && i<node.children@.len() ==> storage.live(node.children@[i]) }
}
#[logic(open)]
#[variant(children.len())]
pub fn interleave<S:StoreModel>(entries:Seq<Row>,children:Seq<u64>,storage:S)->Seq<Row> {
    pearlite! { if children.len()==0 {entries}
        else if entries.len()==0 {storage.sequence(children[0])}
        else { interleave(entries.subsequence(0,entries.len()-1),children.subsequence(0,children.len()-1),storage)
            .concat(Seq::singleton(entries[entries.len()-1])).concat(storage.sequence(children[children.len()-1])) } }
}
#[logic(open)]
pub fn node_sequence<S:StoreModel>(node:Node,storage:S)->Seq<Row> {
    pearlite! {interleave(node.entries@,node.children@,storage)}
}
#[logic(open)]
#[variant(values.len())]
pub fn sum(values:Seq<u64>)->Int {
    pearlite! { if values.len()==0 {0} else {values[0]@+sum(values.tail())} }
}
#[logic]
#[requires(0<=cut && cut<values.len())]
#[ensures(sum(values.subsequence(0,cut+1))==sum(values.subsequence(0,cut))+values[cut]@)]
#[variant(cut)]
pub fn sum_step(values:Seq<u64>,cut:Int) {
    pearlite! {
        if cut>0 {
            proof_assert!(values.subsequence(0,cut+1).tail().ext_eq(values.tail().subsequence(0,cut)));
            proof_assert!(values.subsequence(0,cut).tail().ext_eq(values.tail().subsequence(0,cut-1)));
            sum_step(values.tail(),cut-1);
        }
    }
}
#[logic]
#[ensures(sum(values)>=0)]
#[variant(values.len())]
pub fn sum_nonnegative(values:Seq<u64>) {
    pearlite! { if values.len()>0 {sum_nonnegative(values.tail());} }
}
#[logic]
#[ensures(sum(left.concat(right))==sum(left)+sum(right))]
#[variant(left.len())]
pub fn sum_append(left:Seq<u64>,right:Seq<u64>) {
    pearlite! {
        if left.len()>0 {
            proof_assert!(left.concat(right)[0]==left[0]);
            proof_assert!(left.concat(right).tail().ext_eq(left.tail().concat(right)));
            sum_append(left.tail(),right);
        } else {proof_assert!(left.concat(right).ext_eq(right));}
    }
}
#[logic]
#[requires(0<=cut && cut<=values.len())]
#[ensures(sum(values.subsequence(0,cut))<=sum(values))]
pub fn sum_prefix(values:Seq<u64>,cut:Int) {
    pearlite! {
        proof_assert!(values.subsequence(0,cut).concat(values.subsequence(cut,values.len())).ext_eq(values));
        sum_append(values.subsequence(0,cut),values.subsequence(cut,values.len()));
        sum_nonnegative(values.subsequence(cut,values.len()));
    }
}
#[logic]
#[requires(valid_node(node,before))]
#[requires(forall<id:u64> before.live(id) ==> after.live(id) && before.sequence(id)==after.sequence(id))]
#[ensures(valid_node(node,after) && node_sequence(node,before)==node_sequence(node,after))]
pub fn node_frame<S:StoreModel>(node:Node,before:S,after:S) {
    pearlite! { interleave_frame(node.entries@,node.children@,before,after); }
}
#[logic]
#[requires(forall<i:Int> 0<=i && i<children.len() ==> before.sequence(children[i])==after.sequence(children[i]))]
#[ensures(interleave(entries,children,before)==interleave(entries,children,after))]
#[variant(children.len())]
pub fn interleave_frame<S:StoreModel>(entries:Seq<Row>,children:Seq<u64>,before:S,after:S) {
    pearlite! { if children.len()>0 && entries.len()>0 {
        interleave_frame(entries.subsequence(0,entries.len()-1),children.subsequence(0,children.len()-1),before,after);
    } }
}
#[logic]
#[requires(children.len()==entries.len()+1)]
#[ensures(interleave(entries.push_back(entry),children.push_back(child),storage)==interleave(entries,children,storage).concat(Seq::singleton(entry)).concat(storage.sequence(child)))]
pub fn append_branch<S:StoreModel>(entries:Seq<Row>,children:Seq<u64>,entry:Row,child:u64,storage:S) {
    pearlite! {
        proof_assert!(entries.push_back(entry).subsequence(0,entries.len()).ext_eq(entries));
        proof_assert!(children.push_back(child).subsequence(0,children.len()).ext_eq(children));
    }
}
#[logic]
#[requires(0<=start && 0<=length && start+length<=values.len())]
#[ensures(values.subsequence(0,start).concat(values.subsequence(start,start+length))==values.subsequence(0,start+length))]
#[ensures(values.subsequence(start,values.len()).subsequence(0,length)==values.subsequence(start,start+length))]
#[ensures(values.subsequence(start,values.len()).subsequence(length,values.len()-start)==values.subsequence(start+length,values.len()))]
pub fn sequence_join<T>(values:Seq<T>,start:Int,length:Int) {
    pearlite! {
        proof_assert!(values.subsequence(0,start).concat(values.subsequence(start,start+length)).ext_eq(values.subsequence(0,start+length)));
        proof_assert!(values.subsequence(start,values.len()).subsequence(0,length).ext_eq(values.subsequence(start,start+length)));
        proof_assert!(values.subsequence(start,values.len()).subsequence(length,values.len()-start).ext_eq(values.subsequence(start+length,values.len())));
    }
}
#[logic]
#[requires(0<=at && at<values.len())]
#[ensures(values.subsequence(at,values.len())[0]==values[at])]
pub fn suffix_first<T>(values:Seq<T>,at:Int) {}

#[logic]
#[requires(2<=base && 0<=exponent && exponent<=32)]
#[ensures(power(base,0)==1)]
#[ensures(0<exponent ==> power(base,exponent)==base*power(base,exponent-1))]
#[ensures(1<=power(base,exponent))]
#[ensures(power(base,exponent)<= power(base*2,exponent))]
#[ensures(0<exponent ==> 2<=power(base,exponent) && 2*power(base,exponent)<=power(base*2,exponent))]
#[ensures(0<exponent ==> power(base,exponent-1)<=power(base,exponent))]
#[ensures(0<exponent ==> 2*power(base,exponent-1)<=power(base,exponent))]
#[variant(exponent)]
pub fn power_geometry(base:Int,exponent:Int) {
    pearlite! {
        if exponent>0 {
            power_geometry(base,exponent-1);
            proof_assert!(power(base,exponent)==base*power(base,exponent-1));
            proof_assert!(power(base*2,exponent)==(base*2)*power(base*2,exponent-1));
        }
    }
}


// Direct Hoare certificates keep slice composition local to the exact call.
#[check(ghost)]
#[requires(0<=start && 0<=length && start+1+length<=values.len())]
#[ensures(values.subsequence(0,start).concat(Seq::singleton(values[start])).concat(values.subsequence(start+1,start+1+length))==values.subsequence(0,start+1+length))]
pub fn prefix_separator(values:Seq<Row>,start:Int,length:Int) {
    proof_assert!(values.subsequence(0,start).concat(Seq::singleton(values[start])).concat(values.subsequence(start+1,start+1+length)).ext_eq(values.subsequence(0,start+1+length)));
}
#[check(ghost)]
#[requires(0<=start && 0<=length && start+length<=values.len())]
#[requires(before==values.subsequence(start,values.len()))]
#[requires(after==before.subsequence(length,before.len()))]
#[ensures(after==values.subsequence(start+length,values.len()))]
pub fn stream_suffix(values:Seq<Row>,before:Seq<Row>,after:Seq<Row>,start:Int,length:Int) {
    proof_assert!(after.ext_eq(values.subsequence(start+length,values.len())));
}

#[check(ghost)]
#[requires(2<=base)]
#[ensures(power(base,1)==base)]
pub fn power_one(base:Int) {
    proof_assert!(power(base,0)==1);
    proof_assert!(power(base,1)==base*power(base,0));
}
