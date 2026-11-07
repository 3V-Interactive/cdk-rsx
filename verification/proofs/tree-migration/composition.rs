use super::*;

// Each event denotes an arbitrary sequence. Instantiate once for logical rows
// and once for tagged node/nested-owner resources; no subtree size or height bound.
#[logic(open)]
#[variant(chunks.len())]
pub fn flatten(chunks: Seq<Seq<u64>>) -> Seq<u64> {
    pearlite! { if chunks.len() == 0 { Seq::empty() }
    else { chunks[0].concat(flatten(chunks.tail())) } }
}

#[logic]
#[requires(prefix.len() > 0)]
#[ensures(prefix.concat(suffix)[0] == prefix[0])]
#[ensures(prefix.concat(suffix).tail() == prefix.tail().concat(suffix))]
pub fn concat_head_tail(prefix:Seq<Seq<u64>>,suffix:Seq<Seq<u64>>) {}

#[logic]
#[ensures(flatten(prefix.concat(suffix)) == flatten(prefix).concat(flatten(suffix)))]
#[variant(prefix.len())]
pub fn flatten_append(prefix: Seq<Seq<u64>>, suffix: Seq<Seq<u64>>) {
    pearlite! { if prefix.len() != 0 {
        concat_head_tail(prefix, suffix);
        flatten_append(prefix.tail(), suffix);
        prefix[0].concat_assoc(flatten(prefix.tail()), flatten(suffix));
    } }
}

// Child events denote arbitrary recursive subtrees; this equality preserves
// exact order and multiplicity of every row/resource identity, not only totals.
#[logic]
#[requires(child == flatten(child_frames))]
#[ensures(child.concat(flatten(ancestors)) == flatten(child_frames.concat(ancestors)))]
#[ensures(forall<id:u64> child.concat(flatten(ancestors)).contains(id) == flatten(child_frames.concat(ancestors)).contains(id))]
pub fn child_handoff(child: Seq<u64>, child_frames: Seq<Seq<u64>>, ancestors: Seq<Seq<u64>>) {
    flatten_append(child_frames, ancestors);
}

#[logic]
#[ensures(flatten(Seq::singleton(Seq::empty()).concat(ancestors)) == flatten(ancestors))]
pub fn exhausted_handoff(ancestors: Seq<Seq<u64>>) {
    concat_head_tail(Seq::singleton(Seq::empty()), ancestors);
    ancestors.concat_empty();
    flatten(ancestors).concat_empty();
}

#[requires(valid(frame))]
#[requires(row_event(frame) ==> remaining > 0u64)]
#[ensures(match result { Event::Row(_,_) => row_event(frame), Event::Child(_) => !row_event(frame) && frame.next@ < events(frame.node), Event::Exhausted => frame.next@ == events(frame.node) })]
pub fn admitted_step(mut frame:Frame, mut remaining:u64)->Event { checked(&mut frame,&mut remaining) }

#[ensures(result == (true,true,true,true))]
pub fn reachable_cases()->(bool,bool,bool,bool) {
    let mut leaf=Frame{block:7,node:EncodedNode{leaf:true,count:1,keys:creusot_std::vec![41],values:creusot_std::vec![Value{scalar:2,moved:3,retired:4}],children:creusot_std::vec![],child_rows:snapshot!(Seq::empty()),child_sequences:snapshot!(Seq::empty())},next:0};
    let mut remaining=1;
    let row=checked(&mut leaf,&mut remaining);
    let is_row=match row {Event::Row(k,v)=>k==41 && v.scalar==2 && v.moved==3 && v.retired==4,_=>false};
    let exhausted=matches!(checked(&mut leaf,&mut remaining),Event::Exhausted);
    let mut internal=Frame{block:9,node:EncodedNode{leaf:false,count:1,keys:creusot_std::vec![71],values:creusot_std::vec![Value{scalar:5,moved:6,retired:8}],children:creusot_std::vec![10,11],child_rows:snapshot!(Seq::create(2,|_| 0)),child_sequences:snapshot!(Seq::create(2,|_|Seq::empty()))},next:0};
    let left=matches!(checked(&mut internal,&mut remaining),Event::Child(10));
    remaining=1;
    let separator=matches!(checked(&mut internal,&mut remaining),Event::Row(71,_));
    (is_row,exhausted,left,separator)
}

#[logic]
#[requires(0 <= index && index < chunks.len())]
#[ensures(chunks.subsequence(index,chunks.len())[0] == chunks[index])]
#[ensures(chunks.subsequence(index,chunks.len()).tail() == chunks.subsequence(index+1,chunks.len()))]
pub fn suffix_head(chunks:Seq<Seq<u64>>,index:Int) {}

#[logic(open)]
pub fn resource_tail(chunks:Seq<Seq<u64>>,next:Int)->Seq<u64> {
    flatten(chunks.subsequence(next,chunks.len()))
}

// This join consumes the checked source dispatch result, rather than assuming
// which event occurred. Row chunks carry both independently named nested IDs;
// a child chunk can describe any depth/size subtree. It is moved as one exact
// ordered sequence; the child's later expansion uses child_handoff above.
#[requires(valid(*frame))]
#[requires(row_event(*frame) ==> *remaining > 0u64)]
#[requires(chunks.len() == events(frame.node))]
#[requires(row_event(*frame) ==> chunks[frame.next@] == Seq::singleton(frame.node.values@[if frame.node.leaf {frame.next@} else {frame.next@/2}].moved).concat(Seq::singleton(frame.node.values@[if frame.node.leaf {frame.next@} else {frame.next@/2}].retired)))]
#[ensures(match result {
    Event::Row(_,value) => resource_tail(*chunks,frame.next@) == Seq::singleton(value.moved).concat(Seq::singleton(value.retired)).concat(resource_tail(*chunks,(^frame).next@)),
    Event::Child(_) => resource_tail(*chunks,frame.next@) == chunks[frame.next@].concat(resource_tail(*chunks,(^frame).next@)),
    Event::Exhausted => resource_tail(*chunks,frame.next@).len() == 0,
})]
#[ensures(row_event(*frame) ==> match result {Event::Row(key,value) =>
    key == frame.node.keys@[if frame.node.leaf {frame.next@} else {frame.next@/2}]
    && value == frame.node.values@[if frame.node.leaf {frame.next@} else {frame.next@/2}],_=>false})]
pub fn dispatch_handoff(frame:&mut Frame,remaining:&mut u64,chunks:Snapshot<Seq<Seq<u64>>>)->Event {
    let before=snapshot!(*frame);
    let event=checked(frame,remaining);
    proof_assert!((*before).next@ < chunks.len() ==> {
        suffix_head(*chunks,(*before).next@);
        resource_tail(*chunks,(*before).next@) == chunks[(*before).next@].concat(resource_tail(*chunks,(*before).next@+1))
    });
    event
}

#[ensures(result)]
pub fn reachable_resource_handoff()->bool {
    let mut leaf=Frame{block:7,node:EncodedNode{leaf:true,count:1,keys:creusot_std::vec![41],values:creusot_std::vec![Value{scalar:2,moved:3,retired:4}],children:creusot_std::vec![],child_rows:snapshot!(Seq::empty()),child_sequences:snapshot!(Seq::empty())},next:0};
    let mut remaining=1;
    let chunks=snapshot!(Seq::singleton(Seq::singleton(3u64).concat(Seq::singleton(4u64))));
    matches!(dispatch_handoff(&mut leaf,&mut remaining,chunks),Event::Row(41,Value{scalar:2,moved:3,retired:4}))
}

#[ensures(result == (2usize,11u64,22u64))]
pub fn reachable_push()->(usize,u64,u64) {
    let mut frames=Vec::new();
    let first=EncodedNode{leaf:true,count:0,keys:creusot_std::vec![],values:creusot_std::vec![],children:creusot_std::vec![],child_rows:snapshot!(Seq::empty()),child_sequences:snapshot!(Seq::empty())};
    let second=EncodedNode{leaf:false,count:0,keys:creusot_std::vec![],values:creusot_std::vec![],children:creusot_std::vec![33],child_rows:snapshot!(Seq::singleton(0)),child_sequences:snapshot!(Seq::singleton(Seq::empty()))};
    checked_push(&mut frames,11,first);
    checked_push(&mut frames,22,second);
    (frames.len(),frames[0].block,frames[1].block)
}

#[logic]
#[ensures(flatten(Seq::singleton(Seq::singleton(5u64)).concat(Seq::singleton(Seq::singleton(7u64)))) == Seq::singleton(5u64).concat(Seq::singleton(7u64)))]
pub fn reachable_recursive_handoff() {
    child_handoff(Seq::singleton(5u64),Seq::singleton(Seq::singleton(5u64)),Seq::singleton(Seq::singleton(7u64)));
}
