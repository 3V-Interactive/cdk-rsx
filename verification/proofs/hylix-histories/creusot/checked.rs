use super::*;
use creusot_std::std::option::OptionExt;
impl Graph {
 // Checked lower map seam. It is not the production cache/WorkingSet.
 #[requires(self.rows@.contains(at@))]
 #[ensures(result==self.rows@[at@])]
 pub(super) fn slab(&self,at:u64)->Slab {*map_get(&self.rows,&at).unwrap()}
 #[ensures((^self).rows@==self.rows@.insert(at@,slab))]
 #[ensures((^self).origin==self.origin)]
 pub(super) fn save_slab(&mut self,at:u64,slab:Slab) {map_insert(&mut self.rows,at,slab);}
 #[ensures(result==value)]
 pub(super) fn must(&self,value:Slab)->Slab {value}
 #[erasure(Graph::link_extent)]
 #[requires(slab.before==0u64 || self.rows@.contains(slab.before@))]
 #[requires(slab.after==0u64 || self.rows@.contains(slab.after@))]
 #[ensures((^self).rows@==relink(self.rows@,at,slab))]
 #[ensures((^self).origin==self.origin)]
 fn link_extent_proof(&mut self, at: u64, slab: Slab) {
        if slab.before != 0 {
            let mut before = self.must(self.slab(slab.before));
            before.after = at;
            self.save_slab(slab.before, before);
        }
        if slab.after != 0 {
            let mut after = self.must(self.slab(slab.after));
            after.before = at;
            self.save_slab(slab.after, after);
        }
    }
}
// Explicit final caller phase. This is a checked metadata client, not an exact
// whole claim_slab body or physical publish_slabs implementation.
#[requires(graph.origin==*origin)]
#[requires(links(graph.rows@) && geometry(graph.rows@,*islands,end))]
#[requires(replacement(graph.rows@,old,at,pending))]
#[ensures((^graph).rows@==published(graph.rows@,old,at,pending))]
#[ensures((^graph).origin==*origin)]
#[ensures(links((^graph).rows@) && geometry((^graph).rows@,*islands,end))]
#[ensures(forall<k:Int> (^graph).rows@.contains(k)==graph.rows@.contains(k))]
#[ensures(forall<k:Int> k!=old@ && k!=at@ && k!=pending.before@ && k!=pending.after@ ==>
    (^graph).rows@.get(k)==graph.rows@.get(k))]
pub(super) fn publish_replacement(graph:&mut Graph,old:u64,at:u64,pending:Slab,end:u64,
    origin:Ghost<u64>,islands:Snapshot<Seq<(u64,u64)>>) {
    let initial=snapshot!(graph.rows@);
    let old_row=graph.slab(old);
    graph.link_extent_proof(at,pending);
    graph.save_slab(old,Slab{counter:old_row.counter,..Slab::default()});
    graph.save_slab(at,pending);
    proof_assert!(graph.rows@==published(*initial,old,at,pending));
    replacement_law(initial,islands,old,at,pending,end);
}
