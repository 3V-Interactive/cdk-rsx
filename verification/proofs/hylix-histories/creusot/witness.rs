use super::*;
fn witness() {
 let blank=Slab::default();
 let left=Slab{base:4608,span:512,after:4160,counter:1,..blank};
 let old=Slab{base:5120,span:512,before:4096,after:4224,counter:COUNTER_MAX,..blank};
 let right=Slab{base:5632,span:512,before:4160,counter:1,..blank};
 let mut graph=Graph{origin:73,rows:HashMap::new()};
 graph.save_slab(4096,left);graph.save_slab(4160,old);
 graph.save_slab(4224,right);graph.save_slab(4288,blank);
 let islands=ghost!(Seq::singleton((4096u64,4608u64)));
 let initial=snapshot!(graph.rows@);
 proof_assert!(links(graph.rows@) && geometry(graph.rows@,*islands,6144u64));
 let pending=Slab{counter:0,..old};
 publish_replacement(&mut graph,4160,4288,pending,6144,ghost!(73),islands);
 proof_assert!(graph.rows@[4096].after==4288u64 && graph.rows@[4224].before==4288u64);
 proof_assert!(graph.rows@[4160].base==0u64 && graph.rows@[4160].counter==COUNTER_MAX);
 proof_assert!(graph.rows@[4288].base==old.base && graph.origin==73u64);
 proof_assert!(links(graph.rows@) && geometry(graph.rows@,*islands,6144u64));
 // SEMANTIC_CONTROL
}
