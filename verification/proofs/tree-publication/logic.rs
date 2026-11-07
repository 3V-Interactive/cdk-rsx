use super::*;

#[logic(open(self))]
fn cap_math(key:Int,value:Int)->Int {
    pearlite! {
        let ideal=4056/(key+value+16);
        let bounded=if ideal<3 {3} else if ideal>31 {31} else {ideal};
        if bounded%2==0 {bounded-1} else {bounded}
    }
}
#[logic(open(self))]
fn widths(key:usize,value:usize)->bool {
    pearlite! {key@+value@+16 <= 18446744073709551615
        && 8+(cap_math(key@,value@)+1)*(key@+value@)+(cap_math(key@,value@)+2)*16 <= 18446744073709551615}
}
#[logic(open(self))]
fn valid(layout:Layout)->bool {
    pearlite! {3 <= layout.capacity@ && layout.capacity@ <= 31 && layout.capacity@%2==1
        && layout.capacity@==cap_math(layout.key_bytes@,layout.value_bytes@)
        && layout.degree@==(layout.capacity@+1)/2
        && layout.node_bytes@==8+layout.capacity@*(layout.key_bytes@+layout.value_bytes@)+(layout.capacity@+1)*16
        && 8+(layout.capacity@+1)*(layout.key_bytes@+layout.value_bytes@)+(layout.capacity@+2)*16 <= 18446744073709551615}
}
#[logic(open(self))]
fn size(layout:Layout,count:usize,leaf:bool)->Int {
    pearlite! {8+count@*(layout.key_bytes@+layout.value_bytes@)+if leaf {0} else {(count@+1)*16}}
}
#[logic(open(self))]
fn shape(layout:Layout,node:EncodedNode)->bool {
    pearlite! {node.count@<=layout.capacity@+1 && node.bytes@.len()==size(layout,node.count,node.leaf)
        && node.bytes@[0]@==node.count@%256 && node.bytes@[1]@==node.count@/256
        && node.bytes@[2]==if node.leaf {1u8} else {0u8}}
}
#[logic(open(self))]
fn key(layout:Layout,node:EncodedNode,row:Int,byte:Int)->u8 {
    pearlite! {node.bytes@[8+row*layout.key_bytes@+byte]}
}
#[logic(open(self))]
fn value(layout:Layout,node:EncodedNode,row:Int,byte:Int)->u8 {
    pearlite! {node.bytes@[8+node.count@*layout.key_bytes@+row*layout.value_bytes@+byte]}
}
#[logic(open(self))]
fn child(layout:Layout,node:EncodedNode,row:Int,byte:Int)->u8 {
    pearlite! {node.bytes@[8+node.count@*(layout.key_bytes@+layout.value_bytes@)+row*16+byte]}
}

#[check(ghost)]
#[requires(a@+len@<=dest.len() && b@+len@<=src.len())]
#[requires(dest.subsequence(a@,a@+len@)==src.subsequence(b@,b@+len@))]
#[ensures(forall<i:Int> a@<=i && i<a@+len@ ==> dest[i]==src[b@+i-a@])]
fn copied_slice_points(dest:Snapshot<Seq<u8>>,src:Snapshot<Seq<u8>>,a:usize,b:usize,len:usize) {
    proof_assert!(forall<i:Int> a@<=i && i<a@+len@ ==> dest.subsequence(a@,a@+len@)[i-a@]==dest[i]);
    proof_assert!(forall<i:Int> a@<=i && i<a@+len@ ==> src.subsequence(b@,b@+len@)[i-a@]==src[b@+i-a@]);
}

#[logic]
#[requires(0<=a && a<=b && 0<=width)]
#[ensures(a*width<=b*width)]
fn multiply_order(a:Int,b:Int,width:Int) {}

#[logic]
#[requires(0<=width)]
#[ensures(forall<a:Int,b:Int> 0<=a && a<=b ==> a*width<=b*width)]
#[ensures(forall<q:Int,b:Int,n:Int> 0<=q && q<n && 0<=b && b<width ==> 0<=q*width+b && q*width+b<n*width)]
fn plane_order(width:Int) {
    pearlite! {
        proof_assert!(forall<a:Int,b:Int> 0<=a && a<=b ==> {multiply_order(a,b,width); a*width<=b*width});
        proof_assert!(forall<q:Int,b:Int,n:Int> 0<=q && q<n && 0<=b && b<width ==> {multiply_order(q+1,n,width); 0<=q*width+b && q*width+b<n*width});
    }
}

#[logic(open(self))]
fn value_image(layout:Layout,bytes:Seq<u8>,count:Int,row:Int,byte:Int)->u8 {
    pearlite! {bytes[8+count*layout.key_bytes@+row*layout.value_bytes@+byte]}
}
#[logic(open(self))]
fn child_image(layout:Layout,bytes:Seq<u8>,count:Int,row:Int,byte:Int)->u8 {
    pearlite! {bytes[8+count*(layout.key_bytes@+layout.value_bytes@)+row*16+byte]}
}

#[logic(open(self))]
fn row_slice(layout:Layout,bytes:Seq<u8>,count:Int,source:EncodedNode,first:Int)->bool {
    pearlite! {
        (forall<q:Int,b:Int> 0<=q && q<count && 0<=b && b<layout.key_bytes@ ==>
            bytes[8+q*layout.key_bytes@+b]==key(layout,source,first+q,b))
        && (forall<q:Int,b:Int> 0<=q && q<count && 0<=b && b<layout.value_bytes@ ==>
            value_image(layout,bytes,count,q,b)==value(layout,source,first+q,b))
        && (!source.leaf ==> forall<q:Int,b:Int> 0<=q && q<count+1 && 0<=b && b<16 ==>
            child_image(layout,bytes,count,q,b)==child(layout,source,first+q,b))
    }
}

#[logic(open(self))]
fn saved_shape(layout:Layout,bytes:Seq<u8>,count:Int,leaf:bool)->bool {
    pearlite! {bytes.len()==layout.node_bytes@ && bytes[0]@==count%256 && bytes[1]@==count/256
        && bytes[2]==if leaf {1u8}else{0u8}}
}

#[logic]
#[requires(prefix.len()<=whole.len() && whole.subsequence(0,prefix.len())==prefix)]
#[ensures(forall<i:Int> 0<=i && i<prefix.len() ==> whole[i]==prefix[i])]
fn prefix_points(prefix:Seq<u8>,whole:Seq<u8>) {
    pearlite! {proof_assert!(forall<i:Int> 0<=i && i<prefix.len() ==> whole.subsequence(0,prefix.len())[i]==whole[i]);}
}

#[logic]
#[requires(valid(layout) && shape(layout,node) && node.count<=layout.capacity)]
#[requires(whole.len()==layout.node_bytes@ && whole.subsequence(0,node.bytes@.len())==node.bytes@)]
#[ensures(saved_shape(layout,whole,node.count@,node.leaf))]
#[ensures(row_slice(layout,whole,node.count@,node,0))]
fn prefix_node(layout:Layout,node:EncodedNode,whole:Seq<u8>) {
    pearlite! {
        prefix_points(node.bytes@,whole);
        plane_order(layout.key_bytes@);plane_order(layout.value_bytes@);
    }
}

#[logic]
#[requires(0<=a && 0<=b && 0<=len && a+len<=left.len() && b+len<=right.len())]
#[requires(forall<i:Int> 0<=i && i<len ==> left[a+i]==right[b+i])]
#[ensures(left.subsequence(a,a+len)==right.subsequence(b,b+len))]
fn equal_slices(left:Seq<u8>,right:Seq<u8>,a:Int,b:Int,len:Int) {
    pearlite! {proof_assert!(left.subsequence(a,a+len).ext_eq(right.subsequence(b,b+len)));}
}

#[logic]
#[requires(node.leaf==source.leaf)]
#[requires(row_slice(layout,whole,node.count@,node,0))]
#[requires(row_slice(layout,node.bytes@,node.count@,source,first))]
#[ensures(row_slice(layout,whole,node.count@,source,first))]
fn compose_rows(layout:Layout,whole:Seq<u8>,node:EncodedNode,source:EncodedNode,first:Int) {}

#[logic]
#[requires(valid(layout))]
#[ensures(0<layout.degree@ && layout.degree@<=layout.capacity@)]
#[ensures(0<=layout.capacity@-layout.degree@ && layout.capacity@-layout.degree@<layout.capacity@+1)]
fn split_counts(layout:Layout) {}
