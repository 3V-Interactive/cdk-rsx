// Metadata only: one finite-map namespace, not an allocation capability.
use creusot_std::logic::{FMap,Seq};
#[logic(open(self))]
fn active(m:FMap<Int,Slab>, k:Int)->bool { pearlite! {m.contains(k) && m[k].base != 0u64} }
#[logic(open(self))]
fn extent_same(a:Slab,b:Slab)->bool {
    a.base==b.base && a.span==b.span && a.before==b.before && a.after==b.after
}
#[logic(open(self))]
fn after_set(s:Slab,k:u64)->Slab {Slab{after:k,..s}}
#[logic(open(self))]
fn before_set(s:Slab,k:u64)->Slab {Slab{before:k,..s}}
#[logic(open(self))]
fn relink(m:FMap<Int,Slab>,at:u64,s:Slab)->FMap<Int,Slab> {
    pearlite! {
        let first=if s.before != 0u64 {m.insert(s.before@,after_set(m[s.before@],at))} else {m};
        if s.after != 0u64 {first.insert(s.after@,before_set(first[s.after@],at))} else {first}
    }
}
#[logic(open(self))]
fn retired(s:Slab)->Slab {Slab{base:0u64,span:0u64,before:0u64,after:0u64,prev:0u64,next:0u64,first:0u32,counter:s.counter,class:0u8,live:0u16,cursor:0u16,free:0u16}}
#[logic(open(self))]
fn published(m:FMap<Int,Slab>,old:u64,at:u64,s:Slab)->FMap<Int,Slab> {
    pearlite! {relink(m,at,s).insert(old@,retired(m[old@])).insert(at@,s)}
}
#[logic(open(self))]
fn links(m:FMap<Int,Slab>)->bool {
    pearlite! {forall<k:Int> active(m,k) ==> (
        (m[k].before != 0u64 ==> active(m,m[k].before@) && m[m[k].before@].after@==k
            && m[m[k].before@].base@+m[m[k].before@].span@==m[k].base@)
        && (m[k].after != 0u64 ==> active(m,m[k].after@) && m[m[k].after@].before@==k
            && m[k].base@+m[k].span@==m[m[k].after@].base@))}
}
#[logic(open(self))]
fn geometry(m:FMap<Int,Slab>,islands:Seq<(u64,u64)>,end:u64)->bool {
    pearlite! {
        (forall<k:Int> m.contains(k) ==> k>=4096 && k%64==0
            && exists<i:Int> 0<=i && i<islands.len() && islands[i].0@<=k && k+64<=islands[i].1@)
        && (forall<k:Int> active(m,k) ==> 0<m[k].span@ && 4096<=m[k].base@
            && m[k].base@+m[k].span@<=end@
            && forall<i:Int> 0<=i && i<islands.len() ==>
                m[k].base@+m[k].span@<=islands[i].0@ || islands[i].1@<=m[k].base@)
        && (forall<a:Int,b:Int> active(m,a) && active(m,b) && a!=b ==>
            m[a].base@+m[a].span@<=m[b].base@ || m[b].base@+m[b].span@<=m[a].base@)
    }
}
#[logic(open(self))]
fn replacement(m:FMap<Int,Slab>,old:u64,at:u64,s:Slab)->bool {
    pearlite! {active(m,old@) && m.contains(at@) && !active(m,at@) && old!=at
        && old!=0u64 && at!=0u64 && extent_same(m[old@],s)
        && (s.before!=0u64 ==> active(m,s.before@) && s.before!=old && s.before!=at)
        && (s.after!=0u64 ==> active(m,s.after@) && s.after!=old && s.after!=at)
        && (s.before==0u64 || s.after==0u64 || s.before!=s.after)}
}
// Physical interval metadata follows the same extents through one key rename.
// This law has no byte/provider authority and no cache premise.
#[requires(geometry(*m,*islands,end))]
#[requires(active(*m,old@) && !active(*m,at@) && old!=at)]
#[requires(forall<k:Int> n.contains(k)==m.contains(k))]
#[requires(forall<k:Int> active(*n,k)==(k==at@ || (k!=old@ && active(*m,k))))]
#[requires(forall<k:Int> active(*n,k) ==> (if k==at@ {
    n[k].base==m[old@].base && n[k].span==m[old@].span
 } else {n[k].base==m[k].base && n[k].span==m[k].span}))]
#[ensures(geometry(*n,*islands,end))]
fn geometry_transport(m:Snapshot<FMap<Int,Slab>>,n:Snapshot<FMap<Int,Slab>>,
    islands:Snapshot<Seq<(u64,u64)>>,old:u64,at:u64,end:u64) {}

// The metadata shape law is independent of the read/write algorithm below.
#[requires(links(*m) && geometry(*m,*islands,end) && replacement(*m,old,at,s))]
#[ensures(links(published(*m,old,at,s)))]
#[ensures(geometry(published(*m,old,at,s),*islands,end))]
#[ensures(forall<k:Int> published(*m,old,at,s).contains(k)==m.contains(k))]
#[ensures(forall<k:Int> k!=old@ && k!=at@ && k!=s.before@ && k!=s.after@ ==>
    published(*m,old,at,s).get(k)==m.get(k))]
fn replacement_law(m:Snapshot<FMap<Int,Slab>>,islands:Snapshot<Seq<(u64,u64)>>,old:u64,at:u64,s:Slab,end:u64) {
 let final_map=snapshot!(published(*m,old,at,s));
 proof_assert!(forall<k:Int> active(*m,k) && m[k].after==old ==> k==s.before@);
 proof_assert!(forall<k:Int> active(*m,k) && m[k].before==old ==> k==s.after@);
 proof_assert!(forall<k:Int> active(*m,k) ==> m[k].before!=at && m[k].after!=at);
 proof_assert!(forall<k:Int> active(*final_map,k) == (k==at@ || (k!=old@ && active(*m,k))));
 proof_assert!(forall<k:Int> active(*final_map,k) ==> (if k==at@ {
    final_map[k].base==m[old@].base && final_map[k].span==m[old@].span
 } else {final_map[k].base==m[k].base && final_map[k].span==m[k].span}));
 proof_assert!(forall<k:Int> active(*m,k) && k!=old@ ==> m[k].base!=m[old@].base);
 proof_assert!(forall<k:Int> final_map.contains(k)==m.contains(k));
 geometry_transport(m,final_map,islands,old,at,end);
}
