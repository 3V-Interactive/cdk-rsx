use super::*;
#[logic(open(self))]
fn size(count:usize,leaf:bool)->Int { pearlite! {8+2*count@+if leaf {0} else {(count@+1)*16}} }
#[logic(open(self))]
fn shape(node:EncodedNode)->bool { pearlite! {node.count@<=32 && node.bytes@.len()==size(node.count,node.leaf)} }
#[logic(open(self))]
fn key(node:EncodedNode,q:Int)->u8 {pearlite! {node.bytes@[8+q]}}
#[logic(open(self))]
fn value(node:EncodedNode,q:Int)->u8 {pearlite! {node.bytes@[8+node.count@+q]}}
#[logic(open(self))]
fn child(node:EncodedNode,q:Int,b:Int)->u8 {pearlite! {node.bytes@[8+2*node.count@+q*16+b]}}

use creusot_std::logic::Seq;
#[check(ghost)]
#[requires(a@+len@<=dest.len() && b@+len@<=src.len())]
#[requires(dest.subsequence(a@,a@+len@)==src.subsequence(b@,b@+len@))]
#[ensures(forall<i:Int> a@<=i && i<a@+len@ ==> dest[i]==src[b@+i-a@])]
fn copied_slice_points(dest:Snapshot<Seq<u8>>,src:Snapshot<Seq<u8>>,a:usize,b:usize,len:usize) {
    proof_assert!(forall<i:Int> a@<=i && i<a@+len@ ==>
        dest.subsequence(a@,a@+len@)[i-a@]==dest[i]);
    proof_assert!(forall<i:Int> a@<=i && i<a@+len@ ==>
        src.subsequence(b@,b@+len@)[i-a@]==src[b@+i-a@]);
}
