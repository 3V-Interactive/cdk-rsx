// Exclusive metadata projection. This is not the actual shared Cell/Rc
// representation. Its alias refinement is explicitly unproved. The Kani
// source cut checks one actual pinned transition separately.
use creusot_std::{prelude::*,logic::FMap};
use std::collections::HashMap;

pub struct Segment {
    pub dirty_start: usize,
    pub dirty_end: usize,
    pub dirty_position: usize,
}

pub struct State {
    pub segments: HashMap<u64, Segment>,
    pub dirty: Vec<u64>,
}

#[logic(open)]
pub fn coherent(map: FMap<Int,Segment>, dirty: Seq<u64>) -> bool {
    pearlite! {
        (forall<i> 0 <= i && i < dirty.len() ==>
            map.contains(dirty[i]@) && map[dirty[i]@].dirty_start != usize::MAX
            && map[dirty[i]@].dirty_position@ == i)
        && (forall<k> map.contains(k) && map[k].dirty_start != usize::MAX ==>
            map[k].dirty_position@ < dirty.len() && dirty[map[k].dirty_position@]@ == k)
    }
}

#[check(ghost)]
#[ensures(coherent(FMap::<Int,Segment>::empty(), Seq::<u64>::empty()))]
pub fn empty_relation_witness() {}

#[check(ghost)]
#[requires(coherent(*map, *dirty))]
#[requires(0 <= i && i < dirty.len() && 0 <= j && j < dirty.len())]
#[ensures(dirty[i] == dirty[j] ==> i == j)]
pub fn inverse_is_injective(map: Snapshot<FMap<Int,Segment>>, dirty: Snapshot<Seq<u64>>, i: Int, j: Int) {}

#[check(ghost)]
#[ensures(coherent(FMap::<Int,Segment>::empty().insert(0,
    Segment {dirty_start:1usize,dirty_end:3usize,dirty_position:0usize}).insert(512,
    Segment {dirty_start:2usize,dirty_end:7usize,dirty_position:1usize}),
    Seq::singleton(0u64).push_back(512u64)))]
pub fn nonempty_relation_witness() {}
