// Feasibility caller: the complete loop is staged verbatim after the documented
// explicit-storage and scalar generic substitutions. The lower reader is a
// separate contract. This file is not an approved recursive migration export.
use super::*;

#[logic(open)]
#[variant(values.len())]
pub fn sum(values:Seq<Int>)->Int {
    pearlite! { if values.len()==0 {0} else {values[0]+sum(values.tail())} }
}
#[logic(open)]
pub fn pending(frame:Frame)->Int {
    pearlite! { if frame.node.leaf {frame.node.count@-frame.next@}
    else {frame.node.count@-frame.next@/2+sum(frame.node.child_rows.subsequence((frame.next@+1)/2,frame.node.child_rows.len()))} }
}
#[logic(open)]
#[variant(frames.len())]
pub fn stack_rows(frames:Seq<Frame>)->Int {
    pearlite! { if frames.len()==0 {0} else {pending(frames[frames.len()-1])+stack_rows(frames.subsequence(0,frames.len()-1))} }
}
#[logic(open)]
pub fn linked<D:Decoder>(node:EncodedNode,decoder:D)->bool {
    pearlite! { forall<i:Int> 0 <= i && i < node.children@.len() ==> node.child_rows[i] == decoder.rows(node.children@[i]) && node.child_sequences[i] == decoder.sequence(node.children@[i]) }
}
#[logic(open)]
pub fn stack_linked<D:Decoder>(frames:Seq<Frame>,decoder:D)->bool {
    pearlite! { forall<i:Int> 0 <= i && i < frames.len() ==> linked(frames[i].node,decoder) }
}

pub trait Decoder:Sized {
    #[logic] fn sequence(self,block:u64)->Seq<Row>;
    #[logic] fn rows(self,block:u64)->Int;
    #[ensures(forall<id:u64> (^self).rows(id) == self.rows(id))]
    #[ensures(forall<id:u64> (^self).sequence(id) == self.sequence(id))]
    #[ensures(match result {Ok(node) => linked(node,^self) && pending(Frame{block,node,next:0usize}) == self.rows(block) && pending_sequence(node,0) == self.sequence(block), Err(_) => false})]
    #[ensures(match result { Ok(node) => valid(Frame{block,node,next:0usize}), Err(_) => false })]
    fn read_encoded(&mut self, block:u64)->Result<EncodedNode,()>;
    #[ensures(result == Ok(()))]
    #[ensures(forall<id:u64> (^self).rows(id) == self.rows(id))]
    #[ensures(forall<id:u64> (^self).sequence(id) == self.sequence(id))]
    fn deallocate(&mut self, block:u64)->Result<(),()>;
}
pub struct Source {pub root:u64,pub len:u64}
pub struct Drain<D> { pub frames:Vec<Frame>, pub remaining:u64, pub decoder:D }

#[logic(open)]
pub fn stack_valid(frames:Seq<Frame>)->bool {
    pearlite! { forall<i:Int> 0 <= i && i < frames.len() ==> valid(frames[i]) }
}

impl<D:Decoder> Drain<D> {
    #[requires(if source.root == 0u64 {source.len == 0u64} else {decoder.rows(source.root) == source.len@})]
    #[ensures(stack_valid(result.frames@) && stack_linked(result.frames@,result.decoder))]
    #[ensures(result.remaining == source.len && stack_rows(result.frames@) == source.len@)]
    #[ensures(stack_sequence(result.frames@) == if source.root == 0u64 {Seq::empty()} else {decoder.sequence(source.root)})]
    #[ensures(forall<id:u64> result.decoder.rows(id) == decoder.rows(id) && result.decoder.sequence(id) == decoder.sequence(id))]
    #[erasure(Self::new_source)]
    FULL_NEW_ITEM

    #[requires(stack_valid(self.frames@))]
    #[requires(stack_linked(self.frames@,self.decoder))]
    #[ensures(stack_valid((^self).frames@))]
    #[ensures(stack_linked((^self).frames@,(^self).decoder))]
    #[ensures((^self).remaining == self.remaining)]
    #[ensures((^self).frames@.len() == self.frames@.len()+1)]
    #[ensures(forall<i:Int> 0 <= i && i < self.frames@.len() ==> (^self).frames@[i] == self.frames@[i])]
    #[ensures((^self).frames@[self.frames@.len()].block == block && (^self).frames@[self.frames@.len()].next == 0usize)]
    #[ensures(stack_rows((^self).frames@) == stack_rows(self.frames@)+self.decoder.rows(block))]
    #[ensures(forall<id:u64> (^self).decoder.rows(id) == self.decoder.rows(id))]
    #[ensures(forall<id:u64> (^self).decoder.sequence(id) == self.decoder.sequence(id))]
    #[ensures(stack_sequence((^self).frames@) == self.decoder.sequence(block).concat(stack_sequence(self.frames@)))]
    #[erasure(Self::push_source)]
    fn push(&mut self,block:u64) {
        FULL_PUSH_BODY
    }

    #[requires(stack_valid(self.frames@))]
    #[requires(stack_linked(self.frames@,self.decoder))]
    #[ensures(stack_valid((^self).frames@))]
    #[ensures(stack_linked((^self).frames@,(^self).decoder))]
    #[ensures(match result { Some(_) => (^self).remaining@ + 1 == self.remaining@, None => (^self).remaining == self.remaining })]
    #[requires(self.remaining@ == stack_rows(self.frames@))]
    #[ensures((^self).remaining@ == stack_rows((^self).frames@))]
    #[ensures(match result {None => (^self).frames@.len() == 0 && self.remaining == 0u64, Some(_) => true})]
    #[ensures(match result { Some(row) => stack_sequence(self.frames@) == Seq::singleton(row).concat(stack_sequence((^self).frames@)), None => stack_sequence(self.frames@).len() == 0 })]
    #[erasure(Self::next_source)]
    fn next(&mut self)->Option<(u64,Value)> {
        FULL_NEXT_BODY
    }
}

#[logic]
#[requires(forall<i:Int> 0 <= i && i < values.len() ==> 0 <= values[i])]
#[ensures(0 <= sum(values))]
#[variant(values.len())]
pub fn sum_nonnegative(values:Seq<Int>) {
    pearlite! { if values.len()>0 {sum_nonnegative(values.tail());} }
}
#[logic]
#[requires(valid(frame))]
#[ensures(0 <= pending(frame))]
#[ensures(row_event(frame) ==> 0 < pending(frame))]
pub fn pending_nonnegative(frame:Frame) {
    pearlite! { if !frame.node.leaf {sum_nonnegative(frame.node.child_rows.subsequence((frame.next@+1)/2,frame.node.child_rows.len()));} }
}
#[logic]
#[requires(stack_valid(frames))]
#[ensures(0 <= stack_rows(frames))]
#[variant(frames.len())]
pub fn stack_nonnegative(frames:Seq<Frame>) {
    pearlite! { if frames.len()>0 {
        pending_nonnegative(frames[frames.len()-1]);
        stack_nonnegative(frames.subsequence(0,frames.len()-1));
    } }
}
#[logic]
#[requires(valid(before) && valid(after) && before.node == after.node && after.next@ == before.next@+1)]
#[requires(row_event(before))]
#[ensures(pending(before) == pending(after)+1)]
pub fn row_count_step(before:Frame,after:Frame) {}
#[logic]
#[requires(valid(before) && valid(after) && before.node == after.node && after.next@ == before.next@+1)]
#[requires(!before.node.leaf && before.next@ % 2 == 0 && before.next@ < events(before.node))]
#[ensures(pending(before) == pending(after)+before.node.child_rows[before.next@/2])]
pub fn child_count_step(before:Frame,after:Frame) {
    pearlite! {sum_suffix_step(*before.node.child_rows,before.next@/2);}
}
#[logic]
#[requires(valid(frame) && frame.next@ == events(frame.node))]
#[ensures(pending(frame) == 0)]
pub fn exhausted_count(frame:Frame) {}

#[logic]
#[requires(after.len() == before.len()+1)]
#[requires(forall<i:Int> 0 <= i && i < before.len() ==> after[i] == before[i])]
#[ensures(after.subsequence(0,before.len()) == before)]
#[ensures(stack_rows(after) == stack_rows(before)+pending(after[before.len()]))]
pub fn append_count(before:Seq<Frame>,after:Seq<Frame>) {}

#[logic]
#[requires(0 < before.len() && after.len() == before.len())]
#[requires(forall<i:Int> 0 <= i && i < before.len()-1 ==> after[i] == before[i])]
#[ensures(after.subsequence(0,before.len()-1) == before.subsequence(0,before.len()-1))]
#[ensures(stack_rows(after)-pending(after[before.len()-1]) == stack_rows(before)-pending(before[before.len()-1]))]
pub fn change_count(before:Seq<Frame>,after:Seq<Frame>) {}

#[logic]
#[requires(0 <= index && index < values.len())]
#[ensures(values.subsequence(index,values.len())[0] == values[index])]
#[ensures(values.subsequence(index,values.len()).tail() == values.subsequence(index+1,values.len()))]
pub fn sum_suffix_head(values:Seq<Int>,index:Int) {}

#[logic]
#[requires(0 <= index && index < values.len())]
#[ensures(sum(values.subsequence(index,values.len())) == values[index]+sum(values.subsequence(index+1,values.len())))]
pub fn sum_suffix_step(values:Seq<Int>,index:Int) {
    sum_suffix_head(values,index);
}

// A concrete, nonempty reader witnesses the conditional count laws. It only
// supplies typed copies; it supplies no storage allocation/ownership authority.
pub struct LeafDecoder;
impl Decoder for LeafDecoder {
    #[logic] fn sequence(self,_block:u64)->Seq<Row> { pearlite!{Seq::singleton((41u64,Value{scalar:2u64,moved:3u64,retired:4u64}))} }
    #[logic] fn rows(self,_block:u64)->Int { pearlite!{1} }
    #[ensures(^self == *self)]
    #[ensures(match result { Ok(node) => valid(Frame{block,node,next:0usize}) && node.leaf && node.count == 1usize && node.keys@[0] == 41u64 && node.values@[0] == Value{scalar:2u64,moved:3u64,retired:4u64}, Err(_) => false })]
    fn read_encoded(&mut self,block:u64)->Result<EncodedNode,()> {
        Ok(EncodedNode{leaf:true,count:1,keys:creusot_std::vec![41],values:creusot_std::vec![Value{scalar:2,moved:3,retired:4}],children:creusot_std::vec![],child_rows:snapshot!(Seq::empty()),child_sequences:snapshot!(Seq::empty())})
    }
    #[ensures(result == Ok(()))]
    #[ensures(^self == *self)]
    fn deallocate(&mut self,_block:u64)->Result<(),()> { Ok(()) }
}
#[ensures(result == (true,true))]
pub fn reachable_full_count()->(bool,bool) {
    let mut drain=Drain::new(Source{root:7,len:1},LeafDecoder);
    let first=drain.next().is_some();
    let last=drain.next().is_none();
    (first,last)
}

#[logic(open)]
#[variant(if at < 0 || events(node) <= at {0} else {events(node)-at})]
pub fn pending_sequence(node:EncodedNode,at:Int)->Seq<Row> {
    pearlite! {
        if at < 0 || events(node) <= at {Seq::empty()}
        else {
            (if node.leaf {Seq::singleton((node.keys@[at],node.values@[at]))}
             else if at%2 == 0 {node.child_sequences[at/2]}
             else {Seq::singleton((node.keys@[at/2],node.values@[at/2]))})
            .concat(pending_sequence(node,at+1))
        }
    }
}
#[logic(open)]
#[variant(frames.len())]
pub fn stack_sequence(frames:Seq<Frame>)->Seq<Row> {
    pearlite! {
        if frames.len()==0 {Seq::empty()}
        else {pending_sequence(frames[frames.len()-1].node,frames[frames.len()-1].next@)
            .concat(stack_sequence(frames.subsequence(0,frames.len()-1)))}
    }
}
#[logic]
#[requires(after.len() == before.len()+1)]
#[requires(forall<i:Int> 0 <= i && i < before.len() ==> after[i] == before[i])]
#[ensures(stack_sequence(after) == pending_sequence(after[before.len()].node,after[before.len()].next@).concat(stack_sequence(before)))]
pub fn append_sequence(before:Seq<Frame>,after:Seq<Frame>) {
    append_count(before,after);
}
#[logic]
#[requires(0 < before.len() && after.len() == before.len())]
#[requires(forall<i:Int> 0 <= i && i < before.len()-1 ==> after[i] == before[i])]
#[ensures(stack_sequence(after) == pending_sequence(after[before.len()-1].node,after[before.len()-1].next@).concat(stack_sequence(before.subsequence(0,before.len()-1))))]
pub fn change_sequence(before:Seq<Frame>,after:Seq<Frame>) {
    change_count(before,after);
}
#[logic]
#[requires(valid(before) && valid(after) && before.node == after.node && after.next@ == before.next@+1)]
#[requires(row_event(before))]
#[ensures(pending_sequence(before.node,before.next@) == Seq::singleton((before.node.keys@[if before.node.leaf {before.next@} else {before.next@/2}],before.node.values@[if before.node.leaf {before.next@} else {before.next@/2}])).concat(pending_sequence(after.node,after.next@)))]
pub fn row_sequence_step(before:Frame,after:Frame) {}
#[logic]
#[requires(valid(before) && valid(after) && before.node == after.node && after.next@ == before.next@+1)]
#[requires(!before.node.leaf && before.next@ % 2 == 0 && before.next@ < events(before.node))]
#[ensures(pending_sequence(before.node,before.next@) == before.node.child_sequences[before.next@/2].concat(pending_sequence(after.node,after.next@)))]
pub fn child_sequence_step(before:Frame,after:Frame) {}
#[logic]
#[requires(valid(before) && valid(after) && before.node == after.node && after.next@ == before.next@+1)]
#[requires(before_frames.len()>0 && before_frames.len()==after_frames.len())]
#[requires(before_frames[before_frames.len()-1]==before && after_frames[after_frames.len()-1]==after)]
#[requires(forall<i:Int> 0 <= i && i < before_frames.len()-1 ==> before_frames[i]==after_frames[i])]
#[requires(row_event(before))]
#[ensures(stack_sequence(before_frames) == Seq::singleton((before.node.keys@[if before.node.leaf {before.next@} else {before.next@/2}],before.node.values@[if before.node.leaf {before.next@} else {before.next@/2}])).concat(stack_sequence(after_frames)))]
pub fn row_sequence_join(before:Frame,after:Frame,before_frames:Seq<Frame>,after_frames:Seq<Frame>) {
    pearlite! {
        row_sequence_step(before,after);
        change_sequence(before_frames,after_frames);
        Seq::singleton((before.node.keys@[if before.node.leaf {before.next@} else {before.next@/2}],before.node.values@[if before.node.leaf {before.next@} else {before.next@/2}]))
            .concat_assoc(pending_sequence(after.node,after.next@),stack_sequence(before_frames.subsequence(0,before_frames.len()-1)));
    }
}
#[logic]
#[requires(valid(before) && valid(after) && before.node == after.node && after.next@ == before.next@+1)]
#[requires(before_frames.len()>0 && before_frames.len()==after_frames.len())]
#[requires(before_frames[before_frames.len()-1]==before && after_frames[after_frames.len()-1]==after)]
#[requires(forall<i:Int> 0 <= i && i < before_frames.len()-1 ==> before_frames[i]==after_frames[i])]
#[requires(!before.node.leaf && before.next@ % 2 == 0 && before.next@ < events(before.node))]
#[ensures(stack_sequence(before_frames) == before.node.child_sequences[before.next@/2].concat(stack_sequence(after_frames)))]
pub fn child_sequence_join(before:Frame,after:Frame,before_frames:Seq<Frame>,after_frames:Seq<Frame>) {
    pearlite! {
        child_sequence_step(before,after);
        change_sequence(before_frames,after_frames);
        before.node.child_sequences[before.next@/2]
            .concat_assoc(pending_sequence(after.node,after.next@),stack_sequence(before_frames.subsequence(0,before_frames.len()-1)));
    }
}

#[ensures(result == (41u64,2u64,3u64,4u64))]
pub fn reachable_full_value()->(u64,u64,u64,u64) {
    let mut drain=Drain::new(Source{root:7,len:1},LeafDecoder);
    match drain.next() {
        Some((key,value))=>(key,value.scalar,value.moved,value.retired),
        None=>(0,0,0,0),
    }
}

#[logic]
#[requires(stack_linked(before,d0))]
#[requires(after.len() <= before.len())]
#[requires(forall<i:Int> 0 <= i && i < after.len() ==> after[i] == before[i])]
#[requires(forall<id:u64> d0.rows(id) == d1.rows(id) && d0.sequence(id) == d1.sequence(id))]
#[ensures(stack_linked(after,d1))]
pub fn prefix_linked<D:Decoder>(before:Seq<Frame>,after:Seq<Frame>,d0:D,d1:D) {}

#[logic]
#[requires(stack_linked(before,d0))]
#[requires(0 < before.len() && after.len() == before.len())]
#[requires(forall<i:Int> 0 <= i && i < before.len()-1 ==> after[i] == before[i])]
#[requires(after[after.len()-1].node == before[before.len()-1].node)]
#[requires(forall<id:u64> d0.rows(id) == d1.rows(id) && d0.sequence(id) == d1.sequence(id))]
#[ensures(stack_linked(after,d1))]
pub fn change_linked<D:Decoder>(before:Seq<Frame>,after:Seq<Frame>,d0:D,d1:D) {}

#[logic]
#[requires(before.len() == after.len()+1)]
#[requires(forall<i:Int> 0 <= i && i < after.len() ==> before[i] == after[i])]
#[requires(pending_sequence(before[after.len()].node,before[after.len()].next@).len() == 0)]
#[ensures(stack_sequence(before) == stack_sequence(after))]
pub fn pop_sequence(before:Seq<Frame>,after:Seq<Frame>) {
    append_sequence(after,before);
    stack_sequence(after).concat_empty();
}

#[logic]
#[requires(stack_linked(before,d0))]
#[requires(after.len() == before.len()+1)]
#[requires(forall<i:Int> 0 <= i && i < before.len() ==> after[i] == before[i])]
#[requires(linked(after[before.len()].node,d1))]
#[requires(forall<id:u64> d0.rows(id) == d1.rows(id) && d0.sequence(id) == d1.sequence(id))]
#[ensures(stack_linked(after,d1))]
pub fn append_linked<D:Decoder>(before:Seq<Frame>,after:Seq<Frame>,d0:D,d1:D) {}

#[logic]
#[requires(stack_valid(before))]
#[requires(0 < before.len() && after.len() == before.len())]
#[requires(forall<i:Int> 0 <= i && i < before.len()-1 ==> after[i] == before[i])]
#[requires(valid(after[after.len()-1]))]
#[ensures(stack_valid(after))]
pub fn change_valid(before:Seq<Frame>,after:Seq<Frame>) {}
