use vstd::prelude::*;

verus! {

// Logical partition model. Source correspondence and physical capabilities are
// deliberately separate: no executable allocator is assumed by these proofs.
pub struct Span { pub first: int, pub cells: int }
pub struct State {
    pub free: Seq<nat>,
    pub live: Seq<Span>,
    pub pending: Option<Span>,
}

pub open spec fn covered(span: Span, cell: int) -> bool {
    span.first <= cell < span.first + span.cells
}
pub open spec fn indicator(value: bool) -> nat { if value { 1 } else { 0 } }
pub open spec fn valid_span(span: Span) -> bool {
    0 <= span.first && 0 < span.cells && span.first + span.cells <= 256
}
pub open spec fn live_at(live: Seq<Span>, cell: int) -> nat
    decreases live.len(),
{
    if live.len() == 0 { 0 }
    else { live_at(live.drop_last(), cell) + indicator(covered(live.last(), cell)) }
}
pub open spec fn pending_at(pending: Option<Span>, cell: int) -> nat {
    match pending { Some(span) => indicator(covered(span, cell)), None => 0 }
}
pub open spec fn reserved_at(cell: int) -> nat { indicator(0 <= cell < 2) }
pub open spec fn partition(state: State) -> bool {
    state.free.len() == 256
    && (forall|i: int| 0 <= i < state.live.len() ==> #[trigger] valid_span(state.live[i]))
    && (state.pending.is_some() ==> valid_span(state.pending.unwrap()))
    && (forall|cell: int| 0 <= cell < 256 ==> #[trigger] state.free[cell]
        + live_at(state.live, cell) + pending_at(state.pending, cell) + reserved_at(cell) == 1)
}

pub proof fn live_push_count(live: Seq<Span>, span: Span, cell: int)
    ensures live_at(live.push(span), cell) == live_at(live, cell) + indicator(covered(span, cell)),
{
    assert(live.push(span).drop_last() == live);
    assert(live.push(span).last() == span);
}

pub proof fn live_remove_count(live: Seq<Span>, index: int, cell: int)
    requires 0 <= index < live.len(),
    ensures live_at(live.remove(index), cell) + indicator(covered(live[index], cell)) == live_at(live, cell),
    decreases live.len(),
{
    if index == live.len() - 1 {
        assert(live.remove(index) == live.drop_last());
        assert(live[index] == live.last());
    } else {
        live_remove_count(live.drop_last(), index, cell);
        assert(live.remove(index).drop_last() =~= live.drop_last().remove(index));
        assert(live.remove(index).last() == live.last());
        assert(live.drop_last()[index] == live[index]);
    }
}

pub proof fn live_member_positive(live: Seq<Span>, index: int, cell: int)
    requires 0 <= index < live.len(), covered(live[index], cell),
    ensures live_at(live, cell) >= 1,
    decreases live.len(),
{
    if index == live.len() - 1 { assert(live[index] == live.last()); }
    else {
        assert(live.drop_last()[index] == live[index]);
        live_member_positive(live.drop_last(), index, cell);
    }
}

pub proof fn two_live_members_count(live: Seq<Span>, i: int, j: int, cell: int)
    requires 0 <= i < j < live.len(), covered(live[i], cell), covered(live[j], cell),
    ensures live_at(live, cell) >= 2,
{
    live_remove_count(live, i, cell);
    assert(live.remove(i)[j - 1] == live[j]);
    live_member_positive(live.remove(i), j - 1, cell);
}

pub proof fn unique_live_cover(state: State, i: int, j: int, cell: int)
    requires partition(state), 0 <= cell < 256,
        0 <= i < j < state.live.len(), covered(state.live[i], cell),
    ensures !covered(state.live[j], cell),
{
    if covered(state.live[j], cell) {
        two_live_members_count(state.live, i, j, cell);
        assert(state.free[cell] + live_at(state.live, cell)
            + pending_at(state.pending, cell) + reserved_at(cell) == 1);
    }
}

pub proof fn live_excludes_reserved(state: State, index: int, cell: int)
    requires partition(state), 0 <= index < state.live.len(),
        0 <= cell < 2,
    ensures !covered(state.live[index], cell),
{
    if covered(state.live[index], cell) {
        live_member_positive(state.live, index, cell);
        assert(reserved_at(cell) == 1);
        assert(state.free[cell] + live_at(state.live, cell)
            + pending_at(state.pending, cell) + reserved_at(cell) == 1);
    }
}

pub proof fn live_spans_do_not_overlap(state: State, i: int, j: int)
    requires partition(state), 0 <= i < j < state.live.len(),
    ensures state.live[i].first + state.live[i].cells <= state.live[j].first
        || state.live[j].first + state.live[j].cells <= state.live[i].first,
{
    let a = state.live[i];
    let b = state.live[j];
    if a.first < b.first + b.cells && b.first < a.first + a.cells {
        let cell = if a.first < b.first { b.first } else { a.first };
        assert(valid_span(a) && valid_span(b));
        assert(0 <= cell < 256 && covered(a, cell) && covered(b, cell));
        unique_live_cover(state, i, j, cell);
    }
}

pub proof fn initial_partition()
    ensures partition(State { free: Seq::new(256, |cell: int| if cell < 2 { 0nat } else { 1nat }),
        live: Seq::empty(), pending: None }),
{}

pub open spec fn acquire_step(before: State, after: State, span: Span) -> bool {
    before.pending.is_none() && after.pending.is_none() && valid_span(span)
    && after.live == before.live.push(span) && after.free.len() == 256
    && (forall|cell: int| 0 <= cell < 256 ==> #[trigger] after.free[cell]
        + indicator(covered(span, cell)) == before.free[cell])
}
pub proof fn acquire_preserves_partition(before: State, after: State, span: Span)
    requires partition(before), acquire_step(before, after, span),
    ensures partition(after),
{
    assert forall|i: int| 0 <= i < after.live.len() implies valid_span(after.live[i]) by {
        if i < before.live.len() { assert(after.live[i] == before.live[i]); }
        else { assert(after.live[i] == span); }
    }
    assert forall|cell: int| 0 <= cell < 256 implies after.free[cell]
        + live_at(after.live, cell) + pending_at(after.pending, cell) + reserved_at(cell) == 1 by {
        live_push_count(before.live, span, cell);
        assert(before.free[cell] + live_at(before.live, cell) + reserved_at(cell) == 1);
        assert(after.free[cell] + indicator(covered(span, cell)) == before.free[cell]);
    }
}

pub open spec fn begin_release_step(before: State, after: State, index: int) -> bool {
    before.pending.is_none() && 0 <= index < before.live.len()
    && after.free == before.free && after.live == before.live.remove(index)
    && after.pending == Some(before.live[index])
}
pub proof fn begin_release_preserves_partition(before: State, after: State, index: int)
    requires partition(before), begin_release_step(before, after, index),
    ensures partition(after),
{
    assert forall|i: int| 0 <= i < after.live.len() implies valid_span(after.live[i]) by {
        let old_i = if i < index { i } else { i + 1 };
        assert(after.live[i] == before.live[old_i]);
    }
    assert forall|cell: int| 0 <= cell < 256 implies after.free[cell]
        + live_at(after.live, cell) + pending_at(after.pending, cell) + reserved_at(cell) == 1 by {
        live_remove_count(before.live, index, cell);
        assert(before.free[cell] + live_at(before.live, cell) + reserved_at(cell) == 1);
    }
}

pub open spec fn coalesce_step(before: State, after: State) -> bool {
    before.pending.is_some() && after.pending.is_some() && valid_span(after.pending.unwrap())
    && after.live == before.live && after.free.len() == 256
    && (forall|cell: int| 0 <= cell < 256 ==> #[trigger] after.free[cell]
        + pending_at(after.pending, cell) == before.free[cell] + pending_at(before.pending, cell))
}
pub proof fn coalesce_preserves_partition(before: State, after: State)
    requires partition(before), coalesce_step(before, after),
    ensures partition(after),
{
    assert forall|cell: int| 0 <= cell < 256 implies after.free[cell]
        + live_at(after.live, cell) + pending_at(after.pending, cell) + reserved_at(cell) == 1 by {
        assert(before.free[cell] + live_at(before.live, cell)
            + pending_at(before.pending, cell) + reserved_at(cell) == 1);
        assert(after.free[cell] + pending_at(after.pending, cell)
            == before.free[cell] + pending_at(before.pending, cell));
    }
}

pub open spec fn finish_release_step(before: State, after: State) -> bool {
    before.pending.is_some() && after.pending.is_none()
    && after.live == before.live && after.free.len() == 256
    && (forall|cell: int| 0 <= cell < 256 ==> #[trigger] after.free[cell]
        == before.free[cell] + pending_at(before.pending, cell))
}
pub proof fn finish_release_preserves_partition(before: State, after: State)
    requires partition(before), finish_release_step(before, after),
    ensures partition(after),
{
    assert forall|cell: int| 0 <= cell < 256 implies after.free[cell]
        + live_at(after.live, cell) + pending_at(after.pending, cell) + reserved_at(cell) == 1 by {
        assert(before.free[cell] + live_at(before.live, cell)
            + pending_at(before.pending, cell) + reserved_at(cell) == 1);
        assert(after.free[cell] == before.free[cell] + pending_at(before.pending, cell));
    }
}

pub enum Action { Acquire { span: Span }, BeginRelease { index: int }, Coalesce, FinishRelease }
pub open spec fn step(before: State, after: State, action: Action) -> bool {
    match action {
        Action::Acquire { span } => acquire_step(before, after, span),
        Action::BeginRelease { index } => begin_release_step(before, after, index),
        Action::Coalesce => coalesce_step(before, after),
        Action::FinishRelease => finish_release_step(before, after),
    }
}
pub proof fn step_preserves_partition(before: State, after: State, action: Action)
    requires partition(before), step(before, after, action),
    ensures partition(after),
{
    match action {
        Action::Acquire { span } => acquire_preserves_partition(before, after, span),
        Action::BeginRelease { index } => begin_release_preserves_partition(before, after, index),
        Action::Coalesce => coalesce_preserves_partition(before, after),
        Action::FinishRelease => finish_release_preserves_partition(before, after),
    }
}

pub proof fn finite_history_partition(states: Seq<State>, actions: Seq<Action>, end: int)
    requires states.len() == actions.len() + 1, partition(states[0]), 0 <= end < states.len(),
        forall|i: int| 0 <= i < actions.len() ==> #[trigger] step(states[i], states[i + 1], actions[i]),
    ensures forall|i: int| 0 <= i <= end ==> #[trigger] partition(states[i]),
    decreases end,
{
    if end > 0 {
        finite_history_partition(states, actions, end - 1);
        assert(0 <= end - 1 < actions.len());
        assert(step(states[end - 1], states[(end - 1) + 1], actions[end - 1]));
        step_preserves_partition(states[end - 1], states[end], actions[end - 1]);
    }
}

pub proof fn merge_chain_bound(orders: Seq<int>, last: int)
    requires 0 < orders.len(), 0 <= last < orders.len(),
        forall|i: int| 0 <= i < orders.len() ==> 0 <= #[trigger] orders[i] <= 7,
        forall|i: int| 0 <= i < orders.len() - 1 ==> #[trigger] orders[i + 1] == orders[i] + 1,
    ensures orders[last] == orders[0] + last, last <= 7 - orders[0],
    decreases last,
{
    assert(0 <= orders[last] <= 7);
    if last > 0 {
        merge_chain_bound(orders, last - 1);
        assert(orders[(last - 1) + 1] == orders[last - 1] + 1);
    }
}

// A concrete nonempty logical history exercises every transition relation.
// The corresponding packed-word/provider/list realization remains a separate
// source-refinement obligation, even when this model trace is checked.
pub open spec fn history_witness(states: Seq<State>, actions: Seq<Action>) -> bool {
    states.len() == 6 && actions.len() == 5
    && partition(states[0]) && partition(states[5])
    && states[5].live.len() == 1 && states[5].pending.is_none()
    && (forall|i: int| 0 <= i < 5 ==> #[trigger] step(states[i], states[i + 1], actions[i]))
}
pub proof fn nonempty_history_exists()
    ensures exists|states: Seq<State>, actions: Seq<Action>| #[trigger] history_witness(states, actions),
{
    let a = Span { first: 4, cells: 4 };
    let b = Span { first: 2, cells: 1 };
    let parent = Span { first: 2, cells: 2 };
    let f0 = Seq::new(256, |p: int| if p < 2 { 0nat } else { 1nat });
    let f1 = Seq::new(256, |p: int| if covered(a, p) { 0nat } else { f0[p] });
    let f2 = Seq::new(256, |p: int| if covered(b, p) { 0nat } else { f1[p] });
    let f4 = Seq::new(256, |p: int| if p == 3 { 0nat } else { f2[p] });
    let f5 = Seq::new(256, |p: int| if covered(parent, p) { 1nat } else { f4[p] });
    let s0 = State { free: f0, live: Seq::empty(), pending: None };
    let s1 = State { free: f1, live: seq![a], pending: None };
    let s2 = State { free: f2, live: seq![a, b], pending: None };
    let s3 = State { free: f2, live: seq![a], pending: Some(b) };
    let s4 = State { free: f4, live: seq![a], pending: Some(parent) };
    let s5 = State { free: f5, live: seq![a], pending: None };
    assert(s0.live.push(a) == s1.live);
    assert(s1.live.push(b) == s2.live);
    assert(s2.live.remove(1) == s3.live);
    assert forall|p: int| 0 <= p < 256 implies f1[p] + indicator(covered(a, p)) == f0[p] by {};
    assert forall|p: int| 0 <= p < 256 implies f2[p] + indicator(covered(b, p)) == f1[p] by {};
    assert forall|p: int| 0 <= p < 256 implies f4[p] + indicator(covered(parent, p))
        == f2[p] + indicator(covered(b, p)) by {};
    assert forall|p: int| 0 <= p < 256 implies f5[p] == f4[p] + indicator(covered(parent, p)) by {};
    let states = seq![s0, s1, s2, s3, s4, s5];
    let actions = seq![Action::Acquire { span: a }, Action::Acquire { span: b },
        Action::BeginRelease { index: 1 }, Action::Coalesce, Action::FinishRelease];
    initial_partition();
    assert(partition(s0));
    assert(step(s0, s1, actions[0]));
    assert(step(s1, s2, actions[1]));
    assert(step(s2, s3, actions[2]));
    assert(step(s3, s4, actions[3]));
    assert(step(s4, s5, actions[4]));
    assert forall|i: int| 0 <= i < 5 implies step(states[i], states[i + 1], actions[i]) by {};
    finite_history_partition(states, actions, 5);
    assert(states[5].live.len() == 1 && states[5].pending.is_none());
    assert(history_witness(states, actions));
    assert(exists|ss: Seq<State>, aa: Seq<Action>| #[trigger] history_witness(ss, aa));
}

}
