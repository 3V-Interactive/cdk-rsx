// Concrete nonduplicable logical edge permissions. Their supplied namespace
// and complete codec/child interpretation are not physical owning authority.
use super::*;
use creusot_std::{ghost::resource::Resource,logic::{FMap,ra::{RA,UnitRA,excl::Excl}}};
pub struct Binding {pub image:Seq<u8>,pub policy:u8}
pub type Rights=FMap<u64,Excl<Binding>>;
pub type Owners=Resource<Rights>;

pub trait OwnerPolicy {
    #[logic] fn key(self,image:Seq<u8>,rights:Rights)->bool;
    #[logic] fn value(self,image:Seq<u8>,rights:Rights)->bool;
    #[logic] fn child(self,image:Seq<u8>,rights:Rights)->bool;
}

#[logic]
#[requires(left.op(right)!=None)]
#[ensures(forall<id:u64> !(left.contains(id) && right.contains(id)))]
pub fn disjoint_maps(left:Rights,right:Rights) {}

#[check(ghost)]
#[requires(left.id()==right.id())]
#[ensures(*left==^left)]
#[ensures(forall<id:u64> !(left@.contains(id) && right@.contains(id)))]
pub fn exclusive(left:&mut Owners,right:&Owners) {
    left.valid_op_lemma(right);
    proof_assert!({disjoint_maps(left@,right@); forall<id:u64> !(left@.contains(id) && right@.contains(id))});
}


#[logic(open(self),inline)]
fn chunk_count(count:Int,leaf:bool)->Int {if leaf {2*count}else{3*count+1}}
#[logic(open(self),inline)]
fn key_chunk(row:Int,leaf:bool)->Int {if leaf {2*row}else{3*row+1}}
#[logic(open(self))]
fn image(bytes:Seq<u8>,at:Int,width:Int)->Seq<u8> {pearlite!{Seq::create(width,|b:Int|bytes[at+b])}}
#[logic(open(self))]
fn keys(layout:Layout,bytes:Seq<u8>,row:Int)->Seq<u8> {pearlite!{image(bytes,8+row*layout.key_bytes@,layout.key_bytes@)}}
#[logic(open(self))]
fn values(layout:Layout,bytes:Seq<u8>,count:Int,row:Int)->Seq<u8> {pearlite!{image(bytes,8+count*layout.key_bytes@+row*layout.value_bytes@,layout.value_bytes@)}}
#[logic(open(self))]
fn children(layout:Layout,bytes:Seq<u8>,count:Int,row:Int)->Seq<u8> {pearlite!{image(bytes,8+count*(layout.key_bytes@+layout.value_bytes@)+row*16,16)}}

// The point view equals the actual contiguous slot slice whenever its range
// is in bounds. This is proved separately from all codec/owner premises.
#[logic]
#[requires(0<=at && 0<=width && at+width<=bytes.len())]
#[ensures(image(bytes,at,width)==bytes.subsequence(at,at+width))]
fn image_slice(bytes:Seq<u8>,at:Int,width:Int) {
    pearlite!{proof_assert!(image(bytes,at,width).ext_eq(bytes.subsequence(at,at+width)));}
}
#[logic]
#[requires(0<=width)]
#[requires(forall<b:Int> 0<=b && b<width ==> left[a+b]==right[c+b])]
#[ensures(image(left,a,width)==image(right,c,width))]
fn image_equal(left:Seq<u8>,right:Seq<u8>,a:Int,c:Int,width:Int) {
    pearlite!{proof_assert!(image(left,a,width).ext_eq(image(right,c,width)));}
}

// This is a supplied complete edge interpretation, not an assumption that the
// physical codec or Arena creates these logical resources. In particular two
// equal byte images may have different exclusive edge IDs.
#[logic(open(self))]
fn interprets<P:OwnerPolicy>(policy:P,layout:Layout,bytes:Seq<u8>,count:Int,leaf:bool,chunks:Seq<Rights>)->bool {
    pearlite! {
        count>=0 && chunks.len()==chunk_count(count,leaf)
        && (forall<q:Int> 0<=q && q<count ==> policy.key(keys(layout,bytes,q),chunks[key_chunk(q,leaf)]))
        && (forall<q:Int> 0<=q && q<count ==> policy.value(values(layout,bytes,count,q),chunks[key_chunk(q,leaf)+1]))
        && (!leaf ==> forall<q:Int> 0<=q && q<count+1 ==> policy.child(children(layout,bytes,count,q),chunks[3*q]))
    }
}

#[check(ghost)]
#[requires(0<=*count && chunks.len()==chunk_count(*count,*leaf))]
#[requires(forall<q:Int> 0<=q && q<*count ==> policy.key(keys(*layout,*bytes,q),chunks[key_chunk(q,*leaf)]))]
#[requires(forall<q:Int> 0<=q && q<*count ==> policy.value(values(*layout,*bytes,*count,q),chunks[key_chunk(q,*leaf)+1]))]
#[requires(!*leaf ==> forall<q:Int> 0<=q && q<*count+1 ==> policy.child(children(*layout,*bytes,*count,q),chunks[3*q]))]
#[ensures(interprets(*policy,*layout,*bytes,*count,*leaf,*chunks))]
fn assemble<P:OwnerPolicy>(policy:Snapshot<P>,layout:Snapshot<Layout>,bytes:Snapshot<Seq<u8>>,count:Snapshot<Int>,leaf:Snapshot<bool>,chunks:Snapshot<Seq<Rights>>)->Ghost<()> {
    ghost! {proof_assert!(interprets(*policy,*layout,*bytes,*count,*leaf,*chunks));}
}

#[check(ghost)]
#[requires(0<=*width)]
#[requires(forall<b:Int> 0<=b && b<*width ==> left[*a+b]==right[*c+b])]
#[ensures(image(*left,*a,*width)==image(*right,*c,*width))]
fn image_equal_checked(left:Snapshot<Seq<u8>>,right:Snapshot<Seq<u8>>,a:Snapshot<Int>,c:Snapshot<Int>,width:Snapshot<Int>)->Ghost<()> {
    ghost! {proof_assert!(image(*left,*a,*width).ext_eq(image(*right,*c,*width)));}
}

#[check(ghost)]
#[requires(valid(*layout) && shape(*layout,*source) && 0<=*count && 0<=*first && *first+*count<=source.count@)]
#[requires(row_slice(*layout,*bytes,*count,*source,*first))]
#[ensures(forall<q:Int> 0<=q && q<*count ==> keys(*layout,*bytes,q)==keys(*layout,source.bytes@,*first+q))]
#[ensures(forall<q:Int> 0<=q && q<*count ==> values(*layout,*bytes,*count,q)==values(*layout,source.bytes@,source.count@,*first+q))]
#[ensures(!source.leaf ==> forall<q:Int> 0<=q && q<*count+1 ==> children(*layout,*bytes,*count,q)==children(*layout,source.bytes@,source.count@,*first+q))]
fn sliced_images(layout:Snapshot<Layout>,bytes:Snapshot<Seq<u8>>,count:Snapshot<Int>,source:Snapshot<EncodedNode>,first:Snapshot<Int>)->Ghost<()> {
    ghost! {
        let last=count.into_ghost().into_inner();
        let leaf=snapshot!(source.leaf).into_ghost().into_inner();
        let mut row=0int;
        #[variant(last-row)]
        #[invariant(0<=row && row<=last)]
        #[invariant(forall<q:Int> 0<=q && q<row ==> keys(*layout,*bytes,q)==keys(*layout,source.bytes@,*first+q))]
        #[invariant(forall<q:Int> 0<=q && q<row ==> values(*layout,*bytes,last,q)==values(*layout,source.bytes@,source.count@,*first+q))]
        while row<last {
            proof_assert!(forall<b:Int> 0<=b && b<layout.key_bytes@ ==> bytes[8+row*layout.key_bytes@+b]==source.bytes@[8+(*first+row)*layout.key_bytes@+b]);
            image_equal_checked(bytes,snapshot!(source.bytes@),snapshot!(8+row*layout.key_bytes@),snapshot!(8+(*first+row)*layout.key_bytes@),snapshot!(layout.key_bytes@));
            proof_assert!(keys(*layout,*bytes,row)==keys(*layout,source.bytes@,*first+row));
            proof_assert!(forall<b:Int> 0<=b && b<layout.value_bytes@ ==> bytes[8+last*layout.key_bytes@+row*layout.value_bytes@+b]==source.bytes@[8+source.count@*layout.key_bytes@+(*first+row)*layout.value_bytes@+b]);
            image_equal_checked(bytes,snapshot!(source.bytes@),snapshot!(8+last*layout.key_bytes@+row*layout.value_bytes@),snapshot!(8+source.count@*layout.key_bytes@+(*first+row)*layout.value_bytes@),snapshot!(layout.value_bytes@));
            proof_assert!(values(*layout,*bytes,last,row)==values(*layout,source.bytes@,source.count@,*first+row));
            row+=1int;
        }
        if !leaf {
            let mut child=0int;
            #[variant(last+1-child)]
            #[invariant(0<=child && child<=last+1)]
            #[invariant(forall<q:Int> 0<=q && q<child ==> children(*layout,*bytes,last,q)==children(*layout,source.bytes@,source.count@,*first+q))]
            while child<=last {
                proof_assert!(forall<b:Int> 0<=b && b<16 ==> bytes[8+last*(layout.key_bytes@+layout.value_bytes@)+child*16+b]==source.bytes@[8+source.count@*(layout.key_bytes@+layout.value_bytes@)+(*first+child)*16+b]);
                image_equal_checked(bytes,snapshot!(source.bytes@),snapshot!(8+last*(layout.key_bytes@+layout.value_bytes@)+child*16),snapshot!(8+source.count@*(layout.key_bytes@+layout.value_bytes@)+(*first+child)*16),snapshot!(16));
                proof_assert!(children(*layout,*bytes,last,child)==children(*layout,source.bytes@,source.count@,*first+child));
                child+=1int;
            }
        }
    }
}

#[check(ghost)]
#[requires(valid(*layout) && shape(*layout,*source) && 0<=*count && 0<=*first && *first+*count<=source.count@)]
#[requires(row_slice(*layout,*bytes,*count,*source,*first))]
#[requires(interprets(*policy,*layout,source.bytes@,source.count@,source.leaf,*chunks))]
#[requires(output.len()==chunk_count(*count,source.leaf))]
#[requires(forall<q:Int> 0<=q && q<*count ==> output[key_chunk(q,source.leaf)]==chunks[key_chunk(*first+q,source.leaf)] && output[key_chunk(q,source.leaf)+1]==chunks[key_chunk(*first+q,source.leaf)+1])]
#[requires(!source.leaf ==> forall<q:Int> 0<=q && q<*count+1 ==> output[3*q]==chunks[3*(*first+q)])]
#[ensures(interprets(*policy,*layout,*bytes,*count,source.leaf,*output))]
fn transport<P:OwnerPolicy>(policy:Snapshot<P>,layout:Snapshot<Layout>,bytes:Snapshot<Seq<u8>>,count:Snapshot<Int>,source:Snapshot<EncodedNode>,first:Snapshot<Int>,chunks:Snapshot<Seq<Rights>>,output:Snapshot<Seq<Rights>>)->Ghost<()> {
    ghost! {
        sliced_images(layout,bytes,count,source,first);
        proof_assert!(forall<q:Int> 0<=q && q<*count ==> policy.key(keys(*layout,*bytes,q),output[key_chunk(q,source.leaf)]));
        proof_assert!(forall<q:Int> 0<=q && q<*count ==> policy.value(values(*layout,*bytes,*count,q),output[key_chunk(q,source.leaf)+1]));
        proof_assert!(!source.leaf ==> forall<q:Int> 0<=q && q<*count+1 ==> policy.child(children(*layout,*bytes,*count,q),output[3*q]));
        assemble(policy,layout,bytes,count,snapshot!(source.leaf),output);
    }
}

#[logic]
#[requires(valid(layout) && shape(layout,source) && 0<=middle && middle<source.count@)]
#[requires(entry.len()==layout.key_bytes@+layout.value_bytes@)]
#[requires(forall<b:Int> 0<=b && b<layout.key_bytes@ ==> entry[b]==key(layout,source,middle,b))]
#[requires(forall<b:Int> 0<=b && b<layout.value_bytes@ ==> entry[layout.key_bytes@+b]==value(layout,source,middle,b))]
#[ensures(entry.subsequence(0,layout.key_bytes@)==keys(layout,source.bytes@,middle))]
#[ensures(entry.subsequence(layout.key_bytes@,entry.len())==values(layout,source.bytes@,source.count@,middle))]
fn entry_images(layout:Layout,entry:Seq<u8>,source:EncodedNode,middle:Int) {
    pearlite! {
        image_slice(entry,0,layout.key_bytes@);image_slice(entry,layout.key_bytes@,layout.value_bytes@);
        proof_assert!(image(entry,0,layout.key_bytes@)==entry.subsequence(0,layout.key_bytes@));
        proof_assert!(image(entry,layout.key_bytes@,layout.value_bytes@)==entry.subsequence(layout.key_bytes@,entry.len()));
        image_equal(entry,source.bytes@,0,8+middle*layout.key_bytes@,layout.key_bytes@);
        image_equal(entry,source.bytes@,layout.key_bytes@,8+source.count@*layout.key_bytes@+middle*layout.value_bytes@,layout.value_bytes@);
    }
}

// Three returned resources consume the supplied input. The outside resource is
// kept in the same namespace, unchanged; Excl values rule out duplicate IDs.
#[check(ghost)]
#[requires(input.id()==frame.id())]
#[requires(valid(*layout) && shape(*layout,*source) && source.count@==layout.capacity@+1)]
#[requires(interprets(*policy,*layout,source.bytes@,source.count@,source.leaf,*chunks))]
#[requires(crate::resources::fold(*chunks)==Some(input@))]
#[requires(row_slice(*layout,*left,layout.degree@,*source,0) && row_slice(*layout,*right,layout.capacity@-layout.degree@,*source,layout.degree@+1))]
#[requires(left.len()==layout.node_bytes@ && right.len()==layout.node_bytes@)]
#[requires(entry.len()==layout.key_bytes@+layout.value_bytes@)]
#[requires(forall<b:Int> 0<=b && b<layout.key_bytes@ ==> entry[b]==key(*layout,*source,layout.degree@,b))]
#[requires(forall<b:Int> 0<=b && b<layout.value_bytes@ ==> entry[layout.key_bytes@+b]==value(*layout,*source,layout.degree@,b))]
#[ensures(*frame==^frame)]
#[ensures(result.0.id()==input.id() && result.1.id()==input.id() && result.2.id()==input.id())]
#[ensures(Some(result.0@)==crate::resources::fold(chunks.subsequence(0,chunk_count(layout.degree@,source.leaf))))]
#[ensures(Some(result.1@)==crate::resources::fold(chunks.subsequence(chunk_count(layout.degree@,source.leaf),chunk_count(layout.degree@,source.leaf)+2)))]
#[ensures(Some(result.2@)==crate::resources::fold(chunks.subsequence(chunk_count(layout.degree@,source.leaf)+2,chunks.len())))]
#[ensures(interprets(*policy,*layout,*left,layout.degree@,source.leaf,chunks.subsequence(0,chunk_count(layout.degree@,source.leaf))))]
#[ensures(interprets(*policy,*layout,*right,layout.capacity@-layout.degree@,source.leaf,chunks.subsequence(chunk_count(layout.degree@,source.leaf)+2,chunks.len())))]
#[ensures(policy.key(entry.subsequence(0,layout.key_bytes@),chunks[chunk_count(layout.degree@,source.leaf)]))]
#[ensures(policy.value(entry.subsequence(layout.key_bytes@,entry.len()),chunks[chunk_count(layout.degree@,source.leaf)+1]))]
#[ensures(forall<id:u64> !(result.0@.contains(id) && result.1@.contains(id)) && !(result.0@.contains(id) && result.2@.contains(id)) && !(result.1@.contains(id) && result.2@.contains(id)))]
#[ensures(forall<id:u64> !(result.0@.contains(id) && frame@.contains(id)) && !(result.1@.contains(id) && frame@.contains(id)) && !(result.2@.contains(id) && frame@.contains(id)))]
fn split_owners<P:OwnerPolicy>(input:Owners,frame:&mut Owners,policy:Snapshot<P>,layout:Snapshot<Layout>,source:Snapshot<EncodedNode>,left:Snapshot<Seq<u8>>,right:Snapshot<Seq<u8>>,entry:Snapshot<Seq<u8>>,chunks:Snapshot<Seq<Rights>>)->(Owners,Owners,Owners) {
    let cut=snapshot!(chunk_count(layout.degree@,source.leaf));
    let l=snapshot!(chunks.subsequence(0,*cut));
    let p=snapshot!(chunks.subsequence(*cut,*cut+2));
    let r=snapshot!(chunks.subsequence(*cut+2,chunks.len()));
    proof_assert!({split_counts(*layout);0<layout.degree@ && layout.degree@<=layout.capacity@ && 0<=layout.capacity@-layout.degree@});
    proof_assert!({multiply_order(layout.degree@,layout.capacity@,layout.key_bytes@+layout.value_bytes@);multiply_order(layout.capacity@-layout.degree@,layout.capacity@,layout.key_bytes@+layout.value_bytes@);
        layout.degree@*(layout.key_bytes@+layout.value_bytes@)<=layout.capacity@*(layout.key_bytes@+layout.value_bytes@)
        && (layout.capacity@-layout.degree@)*(layout.key_bytes@+layout.value_bytes@)<=layout.capacity@*(layout.key_bytes@+layout.value_bytes@)});
    proof_assert!(0<=*cut && *cut+2<=chunks.len());
    proof_assert!({crate::resources::cut_three(*chunks,*cut);(*l).concat(*p).concat(*r)==*chunks});
    proof_assert!({entry_images(*layout,*entry,*source,layout.degree@);
        entry.subsequence(0,layout.key_bytes@)==keys(*layout,source.bytes@,layout.degree@)
        && entry.subsequence(layout.key_bytes@,entry.len())==values(*layout,source.bytes@,source.count@,layout.degree@)});
    transport(policy,layout,left,snapshot!(layout.degree@),source,snapshot!(0),chunks,l);
    transport(policy,layout,right,snapshot!(layout.capacity@-layout.degree@),source,snapshot!(layout.degree@+1),chunks,r);
    let (mut a,mut b,mut c)=crate::resources::partition_chunks(input,l,p,r);
    exclusive(&mut a,&b);exclusive(&mut a,&c);exclusive(&mut b,&c);
    exclusive(&mut a,frame);exclusive(&mut b,frame);exclusive(&mut c,frame);
    (a,b,c)
}

// Source-derived image output and supplied linear permissions meet here. No
// algorithm output, owner partition or fresh physical authority is assumed.
#[requires(valid(*layout) && shape(*layout,node) && node.count@==layout.capacity@+1 && storage.room()>0)]
#[requires(storage.image().get(block)!=None && storage.image().get(block).unwrap_logic().len()==layout.node_bytes@)]
#[requires((*input).id()==(*frame).id())]
#[requires(interprets(*policy,*layout,node.bytes@,node.count@,node.leaf,*chunks))]
#[requires(crate::resources::fold(*chunks)==Some((*input)@))]
#[ensures(*frame==^frame)]
#[ensures((^storage).room()==storage.room()-1 && nonnull(result.0.right) && !storage.image().contains(result.0.right))]
#[ensures((^storage).image().get(block)!=None && (^storage).image().get(result.0.right)!=None)]
#[ensures(result.0.entry@.len()==layout.key_bytes@+layout.value_bytes@)]
#[ensures(forall<b:Int> 0<=b && b<layout.key_bytes@ ==> result.0.entry@[b]==key(*layout,node,layout.degree@,b))]
#[ensures(forall<b:Int> 0<=b && b<layout.value_bytes@ ==> result.0.entry@[layout.key_bytes@+b]==value(*layout,node,layout.degree@,b))]
#[ensures(saved_shape(*layout,(^storage).image().get(block).unwrap_logic(),layout.degree@,node.leaf))]
#[ensures(saved_shape(*layout,(^storage).image().get(result.0.right).unwrap_logic(),layout.capacity@-layout.degree@,node.leaf))]
#[ensures(row_slice(*layout,(^storage).image().get(block).unwrap_logic(),layout.degree@,node,0))]
#[ensures(row_slice(*layout,(^storage).image().get(result.0.right).unwrap_logic(),layout.capacity@-layout.degree@,node,layout.degree@+1))]
#[ensures(forall<b:Block> b!=block && b!=result.0.right ==> (^storage).image().get(b)==storage.image().get(b))]
#[ensures((*result.1).0.id()==(*input).id() && (*result.1).1.id()==(*input).id() && (*result.1).2.id()==(*input).id())]
#[ensures(Some((*result.1).0@)==crate::resources::fold(chunks.subsequence(0,chunk_count(layout.degree@,node.leaf))))]
#[ensures(Some((*result.1).1@)==crate::resources::fold(chunks.subsequence(chunk_count(layout.degree@,node.leaf),chunk_count(layout.degree@,node.leaf)+2)))]
#[ensures(Some((*result.1).2@)==crate::resources::fold(chunks.subsequence(chunk_count(layout.degree@,node.leaf)+2,chunks.len())))]
#[ensures(interprets(*policy,*layout,(^storage).image().get(block).unwrap_logic(),layout.degree@,node.leaf,chunks.subsequence(0,chunk_count(layout.degree@,node.leaf))))]
#[ensures(interprets(*policy,*layout,(^storage).image().get(result.0.right).unwrap_logic(),layout.capacity@-layout.degree@,node.leaf,chunks.subsequence(chunk_count(layout.degree@,node.leaf)+2,chunks.len())))]
#[ensures(policy.key(result.0.entry@.subsequence(0,layout.key_bytes@),chunks[chunk_count(layout.degree@,node.leaf)]))]
#[ensures(policy.value(result.0.entry@.subsequence(layout.key_bytes@,result.0.entry@.len()),chunks[chunk_count(layout.degree@,node.leaf)+1]))]
#[ensures(forall<id:u64> !((*result.1).0@.contains(id) && (*result.1).1@.contains(id)) && !((*result.1).0@.contains(id) && (*result.1).2@.contains(id)) && !((*result.1).1@.contains(id) && (*result.1).2@.contains(id)))]
#[ensures(forall<id:u64> !((*result.1).0@.contains(id) && (*frame)@.contains(id)) && !((*result.1).1@.contains(id) && (*frame)@.contains(id)) && !((*result.1).2@.contains(id) && (*frame)@.contains(id)))]
fn owning_split<P:OwnerPolicy>(layout:&Layout,storage:&mut impl Storage,block:Block,node:EncodedNode,input:Ghost<Owners>,frame:&mut Ghost<Owners>,policy:Snapshot<P>,chunks:Snapshot<Seq<Rights>>)->(Promotion,Ghost<(Owners,Owners,Owners)>) {
    let source=snapshot!(node);
    let promoted=layout.split_overflow_checked(storage,block,node).unwrap();
    let left=snapshot!(storage.image().get(block).unwrap_logic());
    let right=snapshot!(storage.image().get(promoted.right).unwrap_logic());
    let entry=snapshot!(promoted.entry@);
    let parts=ghost!{split_owners(input.into_inner(),&mut **frame,policy,snapshot!(*layout),source,left,right,entry,chunks)};
    (promoted,parts)
}

// Fresh allocation here constructs only a logical proof namespace. This
// separate witness is not used by owning_split as a physical owner source.
#[check(ghost)]
#[ensures((*result).0.id()==(*result).1.id() && (*result).1.id()==(*result).2.id() && (*result).2.id()==(*result).3.id())]
#[ensures((*result).0@.contains(11u64) && (*result).1@.contains(12u64) && (*result).2@.contains(13u64) && (*result).3@.contains(99u64))]
#[ensures(forall<id:u64> !((*result).0@.contains(id) && (*result).1@.contains(id)) && !((*result).0@.contains(id) && (*result).3@.contains(id)))]
fn reachable_logical_permissions()->Ghost<(Owners,Owners,Owners,Owners)> {
    let a=snapshot!(Rights::singleton(11u64,Excl(Binding{image:Seq::singleton(7u8),policy:0u8})));
    let b=snapshot!(Rights::singleton(12u64,Excl(Binding{image:Seq::singleton(7u8),policy:0u8})));
    let c=snapshot!(Rights::singleton(13u64,Excl(Binding{image:Seq::singleton(9u8),policy:1u8})));
    let f=snapshot!(Rights::singleton(99u64,Excl(Binding{image:Seq::singleton(5u8),policy:2u8})));
    let abc=snapshot!((*a).op(*b).and_then_logic(|ab:Rights|ab.op(*c)).unwrap_logic());
    proof_assert!((*a).op(*b).and_then_logic(|ab:Rights|ab.op(*c))==Some(*abc));
    let whole=snapshot!((*abc).op(*f).unwrap_logic());
    proof_assert!((*abc).op(*f)==Some(*whole));
    ghost! {
        let resource=Resource::alloc(whole).into_inner();
        let (input,frame)=resource.split(abc,f);
        let (mut left,middle,right)=crate::resources::partition(input,a,b,c);
        exclusive(&mut left,&middle);exclusive(&mut left,&frame);
        (left,middle,right,frame)
    }
}

// One actual overflow followed by the actual final insertion publication tail.
// The returned partition remains supplied-origin logical edge permission;
// byte Storage only supplies fresh numeric IDs and images. Physical authority
// and new-node/parent-edge Resource construction for both allocations stay open.
#[requires(valid(*layout) && shape(*layout,node) && node.count@==layout.capacity@+1 && storage.room()>=2)]
#[requires(storage.image().get(tree.root)!=None && storage.image().get(tree.root).unwrap_logic().len()==layout.node_bytes@)]
#[requires((*input).id()==(*frame).id())]
#[requires(interprets(*policy,*layout,node.bytes@,node.count@,node.leaf,*chunks))]
#[requires(crate::resources::fold(*chunks)==Some((*input)@))]
#[ensures(*frame==^frame && (^tree).len==new_len && (^storage).room()==storage.room()-2)]
#[ensures(nonnull(result.0) && !storage.image().contains(result.0) && nonnull((^tree).root) && !storage.image().contains((^tree).root) && result.0!=(^tree).root)]
#[ensures(saved_shape(*layout,(^storage).image().get((^tree).root).unwrap_logic(),1,false))]
#[ensures(saved_shape(*layout,(^storage).image().get(tree.root).unwrap_logic(),layout.degree@,node.leaf))]
#[ensures(saved_shape(*layout,(^storage).image().get(result.0).unwrap_logic(),layout.capacity@-layout.degree@,node.leaf))]
#[ensures(forall<b:Int> 0<=b && b<layout.key_bytes@ ==> (^storage).image().get((^tree).root).unwrap_logic()[8+b]==key(*layout,node,layout.degree@,b))]
#[ensures(forall<b:Int> 0<=b && b<layout.value_bytes@ ==> (^storage).image().get((^tree).root).unwrap_logic()[8+layout.key_bytes@+b]==value(*layout,node,layout.degree@,b))]
#[ensures(forall<b:Int> 0<=b && b<16 ==> child_image(*layout,(^storage).image().get((^tree).root).unwrap_logic(),1,0,b)==tree.root@[b] && child_image(*layout,(^storage).image().get((^tree).root).unwrap_logic(),1,1,b)==result.0@[b])]
#[ensures(interprets(*policy,*layout,(^storage).image().get(tree.root).unwrap_logic(),layout.degree@,node.leaf,chunks.subsequence(0,chunk_count(layout.degree@,node.leaf))))]
#[ensures(interprets(*policy,*layout,(^storage).image().get(result.0).unwrap_logic(),layout.capacity@-layout.degree@,node.leaf,chunks.subsequence(chunk_count(layout.degree@,node.leaf)+2,chunks.len())))]
#[ensures((*result.1).0.id()==(*input).id() && (*result.1).1.id()==(*input).id() && (*result.1).2.id()==(*input).id())]
#[ensures(Some((*result.1).0@)==crate::resources::fold(chunks.subsequence(0,chunk_count(layout.degree@,node.leaf))))]
#[ensures(Some((*result.1).1@)==crate::resources::fold(chunks.subsequence(chunk_count(layout.degree@,node.leaf),chunk_count(layout.degree@,node.leaf)+2)))]
#[ensures(Some((*result.1).2@)==crate::resources::fold(chunks.subsequence(chunk_count(layout.degree@,node.leaf)+2,chunks.len())))]
#[ensures(forall<id:u64> !((*result.1).0@.contains(id) && (*result.1).1@.contains(id)) && !((*result.1).0@.contains(id) && (*result.1).2@.contains(id)) && !((*result.1).1@.contains(id) && (*result.1).2@.contains(id)))]
#[ensures(forall<id:u64> !((*result.1).0@.contains(id) && (*frame)@.contains(id)) && !((*result.1).1@.contains(id) && (*frame)@.contains(id)) && !((*result.1).2@.contains(id) && (*frame)@.contains(id)))]
#[ensures(forall<b:Block> b!=tree.root && b!=result.0 && b!=(^tree).root ==> (^storage).image().get(b)==storage.image().get(b))]
fn owning_publication<P:OwnerPolicy>(layout:&Layout,tree:&mut Tree,storage:&mut impl Storage,node:EncodedNode,new_len:u64,input:Ghost<Owners>,frame:&mut Ghost<Owners>,policy:Snapshot<P>,chunks:Snapshot<Seq<Rights>>)->(Block,Ghost<(Owners,Owners,Owners)>) {
    let (promoted,parts)=owning_split(layout,storage,tree.root,node,input,frame,policy,chunks);
    let right=promoted.right;
    tree.publish_root_checked(storage,layout,Some(promoted),new_len).unwrap();
    (right,parts)
}

struct ImagePolicy;
#[logic(open(self))]
fn bound(image:Seq<u8>,role:u8,rights:Rights)->bool {
    pearlite! {forall<id:u64> rights.contains(id) ==> rights[id].0.image==image && rights[id].0.policy==role}
}
impl OwnerPolicy for ImagePolicy {
    #[logic(open(self))] fn key(self,image:Seq<u8>,rights:Rights)->bool {pearlite!{rights.len()==1 && bound(image,0u8,rights)}}
    #[logic(open(self))] fn value(self,image:Seq<u8>,rights:Rights)->bool {bound(image,1u8,rights)}
    #[logic(open(self))] fn child(self,image:Seq<u8>,rights:Rights)->bool {bound(image,2u8,rights)}
}

#[logic]
#[ensures(ImagePolicy.value(bytes,Rights::unit()))]
fn empty_value_policy(bytes:Seq<u8>) {}

#[check(ghost)]
#[requires(*chunks==crate::resources::four_pairs(*a,*b,*c,*d))]
#[requires(ImagePolicy.key(keys(*layout,*bytes,0),*a) && ImagePolicy.key(keys(*layout,*bytes,1),*b) && ImagePolicy.key(keys(*layout,*bytes,2),*c) && ImagePolicy.key(keys(*layout,*bytes,3),*d))]
#[ensures(interprets(ImagePolicy,*layout,*bytes,4,true,*chunks))]
fn initial_owner_images(layout:Snapshot<Layout>,bytes:Snapshot<Seq<u8>>,a:Snapshot<Rights>,b:Snapshot<Rights>,c:Snapshot<Rights>,d:Snapshot<Rights>,chunks:Snapshot<Seq<Rights>>)->Ghost<()> {
    ghost! {
        let mut row=0int;
        #[variant(4-row)]
        #[invariant(0<=row && row<=4)]
        #[invariant(forall<q:Int> 0<=q && q<row ==> ImagePolicy.key(keys(*layout,*bytes,q),chunks[2*q]))]
        while row<4int {
            if row==0int {proof_assert!(chunks[2*row]==*a && ImagePolicy.key(keys(*layout,*bytes,row),*a));}
            else if row==1int {proof_assert!(chunks[2*row]==*b && ImagePolicy.key(keys(*layout,*bytes,row),*b));}
            else if row==2int {proof_assert!(chunks[2*row]==*c && ImagePolicy.key(keys(*layout,*bytes,row),*c));}
            else {proof_assert!(row==3 && chunks[2*row]==*d && ImagePolicy.key(keys(*layout,*bytes,row),*d));}
            proof_assert!(ImagePolicy.key(keys(*layout,*bytes,row),chunks[2*row]));
            row+=1int;
        }
        proof_assert!(chunks.len()==8);
        proof_assert!(forall<q:Int> 0<=q && q<4 ==> {empty_value_policy(values(*layout,*bytes,4,q));ImagePolicy.value(values(*layout,*bytes,4,q),chunks[2*q+1])});
        assemble(snapshot!(ImagePolicy),layout,bytes,snapshot!(4),snapshot!(true),chunks);
    }
}

// A nonempty, image-bound logical instance of the actual split + root caller.
// The namespace allocated here is a witness only, with physical origin open.
#[ensures(nonnull(result.0))]
#[ensures((*result.1).0@.contains(11u64) && (*result.1).0@.contains(12u64))]
#[ensures((*result.1).1@.contains(13u64) && (*result.1).2@.contains(14u64) && (*result.1).3@.contains(99u64))]
#[ensures((*result.1).0.id()==(*result.1).1.id() && (*result.1).1.id()==(*result.1).2.id() && (*result.1).2.id()==(*result.1).3.id())]
#[ensures(forall<id:u64> !((*result.1).0@.contains(id) && (*result.1).1@.contains(id)) && !((*result.1).2@.contains(id) && (*result.1).3@.contains(id)))]
fn reachable_existing_owner_publication()->(Block,Ghost<(Owners,Owners,Owners,Owners)>) {
    use crate::resources::{pair,fold,fold_pair,fold_append,combine};
    let (layout,node)=super::witness::overflow(true);
    let old_root=super::witness::identity(3);
    let mut storage=super::witness::image_storage(&layout,old_root);
    let a=snapshot!(Rights::singleton(11u64,Excl(Binding{image:keys(layout,node.bytes@,0),policy:0u8})));
    let b=snapshot!(Rights::singleton(12u64,Excl(Binding{image:keys(layout,node.bytes@,1),policy:0u8})));
    let c=snapshot!(Rights::singleton(13u64,Excl(Binding{image:keys(layout,node.bytes@,2),policy:0u8})));
    let d=snapshot!(Rights::singleton(14u64,Excl(Binding{image:keys(layout,node.bytes@,3),policy:0u8})));
    let f=snapshot!(Rights::singleton(99u64,Excl(Binding{image:Seq::singleton(5u8),policy:2u8})));
    let ab=snapshot!((*a).op(*b).unwrap_logic());let cd=snapshot!((*c).op(*d).unwrap_logic());
    proof_assert!((*a).op(*b)==Some(*ab) && (*c).op(*d)==Some(*cd));
    let total=snapshot!((*ab).op(*cd).unwrap_logic());
    proof_assert!((*ab).op(*cd)==Some(*total));
    let chunks=snapshot!(crate::resources::four_pairs(*a,*b,*c,*d));
    proof_assert!({fold_pair(*a);fold_pair(*b);fold_pair(*c);fold_pair(*d);fold(pair(*a))==Some(*a) && fold(pair(*b))==Some(*b) && fold(pair(*c))==Some(*c) && fold(pair(*d))==Some(*d)});
    proof_assert!({fold_append(pair(*a),pair(*b));fold_append(pair(*c),pair(*d));fold(pair(*a).concat(pair(*b)))==Some(*ab) && fold(pair(*c).concat(pair(*d)))==Some(*cd)});
    proof_assert!({fold_append(pair(*a).concat(pair(*b)),pair(*c).concat(pair(*d)));fold(*chunks)==Some(*total)});
    proof_assert!(ImagePolicy.key(keys(layout,node.bytes@,0),*a) && ImagePolicy.key(keys(layout,node.bytes@,1),*b) && ImagePolicy.key(keys(layout,node.bytes@,2),*c) && ImagePolicy.key(keys(layout,node.bytes@,3),*d));
    initial_owner_images(snapshot!(layout),snapshot!(node.bytes@),a,b,c,d,chunks);
    let whole=snapshot!((*total).op(*f).unwrap_logic());proof_assert!((*total).op(*f)==Some(*whole));
    let names=ghost!{Resource::alloc(whole).into_inner().split(total,f)};
    let (input,mut frame)=names.split();
    let mut tree=Tree{root:old_root,len:3};
    let (_right,parts)=owning_publication(&layout,&mut tree,&mut storage,node,4,input,&mut frame,snapshot!(ImagePolicy),chunks);
    proof_assert!(tree.len==4u64 && storage.room()==0);
    proof_assert!(storage.image().get(tree.root).unwrap_logic()[8]==3u8);
    proof_assert!((*chunks).subsequence(0,4)==pair(*a).concat(pair(*b)) && (*chunks).subsequence(4,6)==pair(*c) && (*chunks).subsequence(6,8)==pair(*d));
    let returned=ghost!{let (left,middle,right)=parts.into_inner();(left,middle,right,frame.into_inner())};
    (tree.root,returned)
}
