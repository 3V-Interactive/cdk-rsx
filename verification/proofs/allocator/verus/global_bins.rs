use vstd::prelude::*;

verus! {

// Canonical representation relation for active bins. Page IDs model distinct
// non-null native pointers. Inactive/stale link fields are deliberately absent.
pub open spec fn member(lists: Seq<Seq<int>>, page: int) -> bool {
    exists|bin: int, i: int| 0 <= bin < lists.len() && 0 <= i < lists[bin].len()
        && #[trigger] lists[bin][i] == page
}
pub open spec fn unique(lists: Seq<Seq<int>>) -> bool {
    (forall|b: int, i: int| 0 <= b < lists.len() && 0 <= i < lists[b].len()
        ==> #[trigger] lists[b][i] > 0)
    && (forall|b: int, c: int, i: int, j: int|
        0 <= b < lists.len() && 0 <= c < lists.len()
        && 0 <= i < lists[b].len() && 0 <= j < lists[c].len()
        && #[trigger] lists[b][i] == #[trigger] lists[c][j] ==> b == c && i == j)
}
pub open spec fn placement(lists: Seq<Seq<int>>, target: Map<int, int>, except: Option<int>) -> bool {
    forall|b: int, i: int| 0 <= b < lists.len() && 0 <= i < lists[b].len()
        && except != Some(#[trigger] lists[b][i])
        ==> target.contains_key(lists[b][i]) && target[lists[b][i]] == b
}
pub open spec fn head(list: Seq<int>) -> Option<int> {
    if list.len() == 0 { None } else { Some(list[0]) }
}
pub open spec fn previous(list: Seq<int>, i: int) -> Option<int> {
    if i == 0 { None } else { Some(list[i - 1]) }
}
pub open spec fn next(list: Seq<int>, i: int) -> Option<int> {
    if i + 1 == list.len() { None } else { Some(list[i + 1]) }
}
pub open spec fn linked(lists: Seq<Seq<int>>, bin: int, page: int) -> Seq<Seq<int>> {
    lists.update(bin, seq![page] + lists[bin])
}
pub open spec fn unlinked(lists: Seq<Seq<int>>, bin: int, index: int) -> Seq<Seq<int>> {
    lists.update(bin, lists[bin].remove(index))
}

// Binding from the native page band and independently checked largest order.
pub open spec fn desired_bin(band: int, order: int) -> int {
    if order == 8 { -1 } else { band * 8 + order }
}
pub proof fn bin_key_encoding(band: int, order: int)
    requires 0 <= band < 2, 0 <= order <= 8,
    ensures order == 8 ==> desired_bin(band,order) == -1,
        band == 0 && order < 8 ==> desired_bin(band,order) == order && desired_bin(band,order) < 8,
        order < 8 ==> 0 <= desired_bin(band,order) < 16
            && desired_bin(band,order) / 8 == band && desired_bin(band,order) % 8 == order,
{}

pub proof fn empty_bins(bins: nat, target: Map<int,int>)
    ensures unique(Seq::new(bins, |_: int| Seq::<int>::empty())),
        placement(Seq::new(bins, |_: int| Seq::<int>::empty()), target, None),
{}

pub proof fn unique_member(lists: Seq<Seq<int>>, b: int, i: int, c: int, j: int)
    requires unique(lists), 0 <= b < lists.len(), 0 <= c < lists.len(),
        0 <= i < lists[b].len(), 0 <= j < lists[c].len(), lists[b][i] == lists[c][j],
    ensures b == c && i == j,
{}

pub proof fn linked_is_unique(lists: Seq<Seq<int>>, bin: int, page: int)
    requires unique(lists), 0 <= bin < lists.len(), page > 0, !member(lists, page),
    ensures unique(linked(lists, bin, page)),
{
    let after = linked(lists, bin, page);
    assert forall|b: int, i: int| 0 <= b < after.len() && 0 <= i < after[b].len()
        implies #[trigger] after[b][i] > 0 by {
        if b == bin && i == 0 { assert(after[b][i] == page); }
        else {
            let old_i = if b == bin { i - 1 } else { i };
            assert(after[b][i] == lists[b][old_i]);
        }
    }
    assert forall|b: int,c: int,i: int,j: int|
        0 <= b < after.len() && 0 <= c < after.len()
        && 0 <= i < after[b].len() && 0 <= j < after[c].len()
        && #[trigger] after[b][i] == #[trigger] after[c][j]
        implies b == c && i == j by {
        if b == bin && i == 0 {
            if !(c == bin && j == 0) {
                let old_j = if c == bin { j - 1 } else { j };
                assert(lists[c][old_j] == page);
                assert(member(lists, page));
            }
        } else if c == bin && j == 0 {
            let old_i = if b == bin { i - 1 } else { i };
            assert(lists[b][old_i] == page);
            assert(member(lists, page));
        } else {
            let old_i = if b == bin { i - 1 } else { i };
            let old_j = if c == bin { j - 1 } else { j };
            assert(lists[b][old_i] == lists[c][old_j]);
            unique_member(lists, b, old_i, c, old_j);
        }
    }
}

pub proof fn linked_placement(lists: Seq<Seq<int>>, bin: int, page: int, target: Map<int,int>)
    requires 0 <= bin < lists.len(), placement(lists, target, None),
        target.contains_key(page), target[page] == bin,
    ensures placement(linked(lists, bin, page), target, None),
{
    let after = linked(lists, bin, page);
    assert forall|b: int,i: int| 0 <= b < after.len() && 0 <= i < after[b].len()
        implies target.contains_key(#[trigger] after[b][i]) && target[after[b][i]] == b by {
        if b == bin && i == 0 { assert(after[b][i] == page); }
        else { let j = if b == bin { i - 1 } else { i }; assert(after[b][i] == lists[b][j]); }
    }
}

pub proof fn unlinked_is_unique(lists: Seq<Seq<int>>, bin: int, index: int)
    requires unique(lists), 0 <= bin < lists.len(), 0 <= index < lists[bin].len(),
    ensures unique(unlinked(lists, bin, index)), !member(unlinked(lists, bin, index), lists[bin][index]),
{
    let after = unlinked(lists, bin, index);
    assert forall|b: int,i: int| 0 <= b < after.len() && 0 <= i < after[b].len()
        implies #[trigger] after[b][i] > 0 by {
        let j = if b == bin && i >= index { i + 1 } else { i };
        assert(after[b][i] == lists[b][j]);
    }
    assert forall|b: int,c: int,i: int,j: int|
        0 <= b < after.len() && 0 <= c < after.len()
        && 0 <= i < after[b].len() && 0 <= j < after[c].len()
        && #[trigger] after[b][i] == #[trigger] after[c][j]
        implies b == c && i == j by {
        let oi = if b == bin && i >= index { i + 1 } else { i };
        let oj = if c == bin && j >= index { j + 1 } else { j };
        assert(after[b][i] == lists[b][oi]);
        assert(after[c][j] == lists[c][oj]);
        unique_member(lists, b, oi, c, oj);
    }
    if member(after, lists[bin][index]) {
        let (b,i) = choose|b: int,i: int| 0 <= b < after.len() && 0 <= i < after[b].len()
            && after[b][i] == lists[bin][index];
        let oi = if b == bin && i >= index { i + 1 } else { i };
        assert(after[b][i] == lists[b][oi]);
        unique_member(lists, b, oi, bin, index);
        assert(false);
    }
}

pub proof fn unlinked_placement(lists: Seq<Seq<int>>, bin: int, index: int,
    target: Map<int,int>, except: Option<int>)
    requires 0 <= bin < lists.len(), 0 <= index < lists[bin].len(), placement(lists, target, except),
    ensures placement(unlinked(lists, bin, index), target, except),
{
    let after = unlinked(lists, bin, index);
    assert forall|b: int,i: int| 0 <= b < after.len() && 0 <= i < after[b].len()
        && except != Some(#[trigger] after[b][i])
        implies target.contains_key(after[b][i]) && target[after[b][i]] == b by {
        let j = if b == bin && i >= index { i + 1 } else { i };
        assert(after[b][i] == lists[b][j]);
    }
}

// The following are exact field encodings, not a high-level native-operation axiom.
pub proof fn link_encoded_effects(list: Seq<int>, page: int, i: int)
    requires 0 <= i < list.len(),
    ensures head(seq![page] + list) == Some(page),
        previous(seq![page] + list, 0) == None,
        next(seq![page] + list, 0) == head(list),
        previous(seq![page] + list, i + 1) == if i == 0 { Some(page) } else { previous(list,i) },
        next(seq![page] + list, i + 1) == next(list,i),
{}

pub proof fn empty_link_encoded_effects(page: int)
    ensures head(seq![page]) == Some(page), previous(seq![page],0) == None, next(seq![page],0) == None,
{}

pub proof fn unlink_encoded_effects(list: Seq<int>, index: int, i: int)
    requires 0 <= index < list.len(), 0 <= i < list.len(), i != index,
    ensures head(list.remove(index)) == if index == 0 { next(list,index) } else { head(list) },
        previous(list.remove(index), if i < index { i } else { i - 1 })
            == if i == index + 1 { previous(list,index) } else { previous(list,i) },
        next(list.remove(index), if i < index { i } else { i - 1 })
            == if i + 1 == index { next(list,index) } else { next(list,i) },
{}

pub proof fn sole_unlink_encoded_effects(page: int)
    ensures head(seq![page].remove(0)) == None,
{}

pub proof fn reciprocal_neighbors(list: Seq<int>, i: int)
    requires 0 <= i < list.len(),
    ensures i + 1 < list.len() ==> previous(list,i+1) == Some(list[i]),
        i > 0 ==> next(list,i-1) == Some(list[i]),
{}

pub proof fn forward_rank_excludes_cycle(lists: Seq<Seq<int>>, bin: int, i: int, j: int)
    requires unique(lists), 0 <= bin < lists.len(), 0 <= i < j < lists[bin].len(),
    ensures lists[bin][i] != lists[bin][j],
{
    if lists[bin][i] == lists[bin][j] { unique_member(lists,bin,i,bin,j); }
}

pub proof fn live_count_increment(live: Seq<int>, counter: int, span: int)
    requires counter == live.len(), counter < 65535,
    ensures live.push(span).len() == counter + 1,
{}
pub proof fn live_count_decrement(live: Seq<int>, counter: int, index: int)
    requires counter == live.len(), 0 <= index < live.len(),
    ensures live.remove(index).len() == counter - 1, counter > 0,
{}

pub proof fn concrete_nonempty_witness()
    ensures unique(seq![seq![3int, 1int], seq![2int]]),
        head(seq![3int,1int]) == Some(3), previous(seq![3int,1int],1) == Some(3),
        head(seq![3int,1int].remove(0)) == Some(1),
        placement(seq![seq![3int,1int],seq![2int]], map![1int => 0int,2int => 1int,3int => 0int],None),
{}

pub proof fn forget_exception(lists: Seq<Seq<int>>, target: Map<int,int>, page: int)
    requires placement(lists,target,Some(page)), !member(lists,page),
    ensures placement(lists,target,None),
{
    assert forall|b: int,i: int| 0 <= b < lists.len() && 0 <= i < lists[b].len()
        implies target.contains_key(#[trigger] lists[b][i]) && target[lists[b][i]] == b by {
        if lists[b][i] == page { assert(member(lists,page)); }
    }
}

pub open spec fn metadata_frame(before: Map<int,int>, after: Map<int,int>, page: int) -> bool {
    (forall|q: int| q != page ==> #[trigger] after.contains_key(q) == before.contains_key(q))
    && (forall|q: int| q != page && before.contains_key(q) ==> #[trigger] after[q] == before[q])
}
pub proof fn changed_target_exception(lists: Seq<Seq<int>>, before: Map<int,int>, after: Map<int,int>, page: int)
    requires placement(lists,before,None),
        metadata_frame(before,after,page),
    ensures placement(lists,after,Some(page)),
{
    assert forall|b: int,i: int| 0 <= b < lists.len() && 0 <= i < lists[b].len()
        && Some(#[trigger] lists[b][i]) != Some(page)
        implies after.contains_key(lists[b][i]) && after[lists[b][i]] == b by {
        let q = lists[b][i];
        assert(q != page);
        assert(before.contains_key(q) && before[q] == b);
        assert(after[q] == before[q]);
        assert(after.contains_key(q) == before.contains_key(q));
    }
}

// -1 is the source order==ORDERS sentinel, translated through the page's band.
// A same-bin source rebin is a no-op; it must not move a middle page to head.
pub open spec fn rebinned(lists: Seq<Seq<int>>, old: int, index: int, new: int, page: int) -> Seq<Seq<int>> {
    if old == new { lists }
    else {
        let removed = if old < 0 { lists } else { unlinked(lists,old,index) };
        if new < 0 { removed } else { linked(removed,new,page) }
    }
}
pub open spec fn location(lists: Seq<Seq<int>>, old: int, index: int, page: int) -> bool {
    if old == -1 { !member(lists,page) }
    else { 0 <= old < lists.len() && 0 <= index < lists[old].len() && lists[old][index] == page }
}
pub proof fn rebin_preserves_global(lists: Seq<Seq<int>>, old: int, index: int, new: int,
    page: int, target: Map<int,int>)
    requires unique(lists), page > 0, location(lists,old,index,page),
        new == -1 || 0 <= new < lists.len(), placement(lists,target,Some(page)),
        target.contains_key(page), target[page] == new,
    ensures unique(rebinned(lists,old,index,new,page)),
        placement(rebinned(lists,old,index,new,page),target,None),
        new == -1 ==> !member(rebinned(lists,old,index,new,page),page),
{
    if old == new {
        if new == -1 { forget_exception(lists,target,page); }
        else {
            assert forall|b: int,i: int| 0 <= b < lists.len() && 0 <= i < lists[b].len()
                implies target.contains_key(#[trigger] lists[b][i]) && target[lists[b][i]] == b by {
                if lists[b][i] != page { assert(Some(lists[b][i]) != Some(page)); }
                else { unique_member(lists,b,i,old,index); }
            }
        }
    } else {
        let removed = if old < 0 { lists } else { unlinked(lists,old,index) };
        if old >= 0 {
            unlinked_is_unique(lists,old,index);
            unlinked_placement(lists,old,index,target,Some(page));
        }
        assert(!member(removed,page));
        forget_exception(removed,target,page);
        if new >= 0 {
            linked_is_unique(removed,new,page);
            linked_placement(removed,new,page,target);
        }
    }
}

pub struct State { pub lists: Seq<Seq<int>>, pub target: Map<int,int> }
pub struct Action { pub old: int, pub index: int, pub new: int, pub page: int }
pub open spec fn valid_bins(state: State) -> bool { unique(state.lists) && placement(state.lists,state.target,None) }
pub open spec fn step(before: State, after: State, action: Action) -> bool {
    action.page > 0 && location(before.lists,action.old,action.index,action.page)
    && (action.new == -1 || 0 <= action.new < before.lists.len())
    && after.target.contains_key(action.page) && after.target[action.page] == action.new
    && metadata_frame(before.target,after.target,action.page)
    && after.lists == rebinned(before.lists,action.old,action.index,action.new,action.page)
}
pub proof fn step_preserves_global(before: State, after: State, action: Action)
    requires valid_bins(before), step(before,after,action),
    ensures valid_bins(after),
{
    changed_target_exception(before.lists,before.target,after.target,action.page);
    rebin_preserves_global(before.lists,action.old,action.index,action.new,action.page,after.target);
}
pub proof fn arbitrary_finite_histories(states: Seq<State>, actions: Seq<Action>, last: int)
    requires states.len() == actions.len()+1, valid_bins(states[0]), 0 <= last < states.len(),
        forall|i: int| 0 <= i < actions.len() ==> #[trigger] step(states[i],states[i+1],actions[i]),
    ensures forall|i: int| 0 <= i <= last ==> #[trigger] valid_bins(states[i]),
    decreases last,
{
    if last > 0 {
        arbitrary_finite_histories(states,actions,last-1);
        assert(step(states[last-1],states[(last-1)+1],actions[last-1]));
        step_preserves_global(states[last-1],states[last],actions[last-1]);
    }
}

pub proof fn concrete_rebin_witness()
    ensures valid_bins(State { lists: seq![seq![1int],seq![2int,3int]],
        target: map![1int=>0int,2int=>1int,3int=>1int] }),
        rebinned(seq![seq![3int,1int],seq![2int]],0,0,1,3) =~= seq![seq![1int],seq![3int,2int]],
        rebinned(seq![seq![1int],seq![2int,3int]],1,1,1,3) == seq![seq![1int],seq![2int,3int]],
        rebinned(seq![seq![1int],seq![2int,3int]],1,1,-1,3) =~= seq![seq![1int],seq![2int]],
{
    assert(seq![3int,1int].remove(0) =~= seq![1int]);
    assert((seq![3int] + seq![2int]) =~= seq![3int,2int]);
    assert(seq![2int,3int].remove(1) =~= seq![2int]);
}

pub proof fn nonempty_state_transition()
    ensures exists|before: State, after: State, action: Action|
        #[trigger] step(before,after,action) && valid_bins(before) && valid_bins(after)
        && before.lists.len() > 1 && after.lists.len() > 1
        && before.lists[0].len() == 2 && after.lists[1].len() == 2,
{
    let before = State { lists: seq![seq![3int,1int],seq![2int]],
        target: map![1int=>0int,2int=>1int,3int=>0int] };
    let after = State { lists: seq![seq![1int],seq![3int,2int]],
        target: map![1int=>0int,2int=>1int,3int=>1int] };
    let action = Action { old: 0, index: 0, new: 1, page: 3 };
    assert(valid_bins(before));
    assert(metadata_frame(before.target,after.target,3));
    concrete_rebin_witness();
    assert(rebinned(before.lists,0,0,1,3) =~= after.lists);
    assert(step(before,after,action));
    step_preserves_global(before,after,action);
    assert(exists|b: State,a: State,x: Action| #[trigger] step(b,a,x) && valid_bins(b) && valid_bins(a)
        && b.lists.len() > 1 && a.lists.len() > 1
        && b.lists[0].len() == 2 && a.lists[1].len() == 2);
}

}
