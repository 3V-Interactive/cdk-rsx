use vstd::prelude::*;

verus! {

// Conditional ghost model. A consumer must supply ownership of the whole span
// and bind these fields/cells to the actual Slab. No physical capability, source
// method, provider success, or external client's behavior is assumed here.
pub struct Geometry { pub class: int, pub stride: int, pub span: int, pub capacity: int }
pub struct State {
    pub bump: int, pub count: int, pub head: int, pub listed: bool,
    pub free: Seq<int>, pub live: Seq<int>, pub links: Seq<int>,
    pub requested: Seq<int>, pub initialized: Seq<int>,
}
pub open spec fn geometry(g: Geometry) -> bool {
    0 <= g.class < 77 && 8 <= g.stride <= 16384 && 256 <= g.span <= 32768
    && 1 <= g.capacity <= 28 && 32 + g.capacity * g.stride <= g.span
    && g.span < 32 + (g.capacity + 1) * g.stride
}
pub open spec fn bit(value: bool) -> nat { if value { 1 } else { 0 } }
pub open spec fn occurrences(values: Seq<int>, id: int) -> nat
    decreases values.len(),
{
    if values.len() == 0 { 0 }
    else { occurrences(values.drop_last(), id) + bit(values.last() == id) }
}
pub open spec fn head(free: Seq<int>) -> int {
    if free.len() == 0 { 65535 } else { free[0] }
}
pub open spec fn partition(g: Geometry, s: State) -> bool {
    geometry(g) && 0 <= s.bump <= g.capacity && s.count == s.live.len()
    && s.live.len() + s.free.len() == s.bump && s.head == head(s.free)
    && s.listed == (s.count < g.capacity)
    && s.links.len() == g.capacity && s.requested.len() == g.capacity
    && s.initialized.len() == g.capacity
    && (forall|k: int| 0 <= k < s.free.len() ==> 0 <= #[trigger] s.free[k] < s.bump)
    && (forall|k: int| 0 <= k < s.live.len() ==> 0 <= #[trigger] s.live[k] < s.bump)
    && (forall|id: int| 0 <= id < g.capacity ==> #[trigger] occurrences(s.live, id)
        + occurrences(s.free, id) == bit(id < s.bump))
    && (forall|k: int| 0 <= k < s.free.len() ==> #[trigger] s.links[s.free[k]]
        == if k + 1 < s.free.len() { s.free[k + 1] } else { 65535 })
    && (forall|id: int| 0 <= id < g.capacity && occurrences(s.live, id) > 0
        ==> 0 <= #[trigger] s.initialized[id] <= s.requested[id] <= g.stride)
}

pub proof fn push_occurrences(values: Seq<int>, added: int, id: int)
    ensures occurrences(values.push(added), id) == occurrences(values, id) + bit(added == id),
{ assert(values.push(added).drop_last() == values); }

pub proof fn remove_occurrences(values: Seq<int>, index: int, id: int)
    requires 0 <= index < values.len(),
    ensures occurrences(values.remove(index), id) + bit(values[index] == id) == occurrences(values, id),
    decreases values.len(),
{
    if index == values.len() - 1 {
        assert(values.remove(index) == values.drop_last());
        assert(values[index] == values.last());
    } else {
        remove_occurrences(values.drop_last(), index, id);
        assert(values.remove(index).drop_last() =~= values.drop_last().remove(index));
        assert(values.remove(index).last() == values.last());
    }
}

pub proof fn prepend_occurrences(values: Seq<int>, added: int, id: int)
    ensures occurrences(seq![added] + values, id) == occurrences(values, id) + bit(added == id),
{
    let joined = seq![added] + values;
    assert(joined.remove(0) =~= values);
    remove_occurrences(joined, 0, id);
}

pub proof fn member_positive(values: Seq<int>, index: int)
    requires 0 <= index < values.len(),
    ensures occurrences(values, values[index]) > 0,
{ remove_occurrences(values, index, values[index]); }

pub proof fn two_members(values: Seq<int>, i: int, j: int)
    requires 0 <= i < j < values.len(), values[i] == values[j],
    ensures occurrences(values, values[i]) >= 2,
{
    remove_occurrences(values, i, values[i]);
    assert(values.remove(i)[j - 1] == values[j]);
    member_positive(values.remove(i), j - 1);
}

pub proof fn chain_is_acyclic_unique(g: Geometry, s: State, i: int, j: int)
    requires partition(g, s), 0 <= i < j < s.free.len(),
    ensures s.free[i] != s.free[j],
{
    if s.free[i] == s.free[j] {
        two_members(s.free, i, j);
        assert(occurrences(s.live, s.free[i]) + occurrences(s.free, s.free[i]) == 1);
    }
}

pub proof fn issued_ownership_is_unique(g: Geometry, s: State, id: int)
    requires partition(g, s), 0 <= id < g.capacity,
    ensures occurrences(s.live, id) <= 1, occurrences(s.free, id) <= 1,
        !(occurrences(s.live, id) > 0 && occurrences(s.free, id) > 0),
        id >= s.bump ==> occurrences(s.live, id) == 0 && occurrences(s.free, id) == 0,
{}

pub open spec fn fresh(g: Geometry) -> State {
    State { bump: 0, count: 0, head: 65535, listed: true,
        free: Seq::empty(), live: Seq::empty(), links: Seq::new(g.capacity as nat, |i: int| 65535),
        requested: Seq::new(g.capacity as nat, |i: int| 0),
        initialized: Seq::new(g.capacity as nat, |i: int| 0) }
}
pub proof fn conditional_fresh_partition(g: Geometry)
    requires geometry(g),
    ensures partition(g, fresh(g)),
{}

pub open spec fn allocate(g: Geometry, s: State, request: int) -> State {
    let id = if s.free.len() > 0 { s.free[0] } else { s.bump };
    let tail = if s.free.len() > 0 { s.free.remove(0) } else { s.free };
    State { bump: s.bump + if s.free.len() > 0 { 0int } else { 1int }, count: s.count + 1,
        head: head(tail), listed: s.count + 1 < g.capacity, free: tail, live: s.live.push(id),
        links: s.links, requested: s.requested.update(id, request), initialized: s.initialized.update(id, 0) }
}

pub proof fn allocation_preserves_partition(g: Geometry, s: State, request: int)
    requires partition(g, s), s.count < g.capacity, 0 <= request <= g.stride,
    ensures partition(g, allocate(g, s, request)),
        allocate(g, s, request).links == s.links,
        allocate(g, s, request).count == s.count + 1,
        allocate(g, s, request).count == g.capacity ==> !allocate(g, s, request).listed,
{
    let a = allocate(g, s, request);
    let id = if s.free.len() > 0 { s.free[0] } else { s.bump };
    if s.free.len() > 0 {
        member_positive(s.free, 0);
        assert(a.free =~= s.free.subrange(1, s.free.len() as int));
    } else { assert(s.bump < g.capacity); }
    assert(0 <= id < g.capacity);
    assert forall|x: int| 0 <= x < g.capacity implies
        #[trigger] occurrences(a.live, x) + occurrences(a.free, x) == bit(x < a.bump) by {
        push_occurrences(s.live, id, x);
        if s.free.len() > 0 { remove_occurrences(s.free, 0, x); }
        else { assert(occurrences(s.free, x) == 0); }
    }
    assert forall|k: int| 0 <= k < a.free.len() implies
        #[trigger] a.links[a.free[k]] == if k + 1 < a.free.len() { a.free[k + 1] } else { 65535 } by {
        assert(a.free[k] == s.free[k + 1]);
        assert(s.links[s.free[k + 1]] == if k + 2 < s.free.len() { s.free[k + 2] } else { 65535 });
    }
    assert forall|x: int| 0 <= x < g.capacity && occurrences(a.live, x) > 0 implies
        0 <= #[trigger] a.initialized[x] <= a.requested[x] <= g.stride by {
        push_occurrences(s.live, id, x);
    }
}

pub open spec fn release(g: Geometry, s: State, index: int) -> State {
    let id = s.live[index];
    State { bump: s.bump, count: s.count - 1, head: id, listed: true,
        free: seq![id] + s.free, live: s.live.remove(index), links: s.links.update(id, s.head),
        requested: s.requested, initialized: s.initialized }
}

pub proof fn nonfinal_release_preserves_partition(g: Geometry, s: State, index: int)
    requires partition(g, s), s.count > 1, 0 <= index < s.live.len(),
    ensures partition(g, release(g, s, index)),
        release(g, s, index).head == s.live[index],
        release(g, s, index).links[s.live[index]] == s.head,
        release(g, s, index).bump == s.bump,
        release(g, s, index).requested == s.requested,
        release(g, s, index).initialized == s.initialized,
        s.count == g.capacity ==> release(g, s, index).listed,
{
    let a = release(g, s, index);
    let id = s.live[index];
    member_positive(s.live, index);
    assert(0 <= id < s.bump <= g.capacity);
    assert(occurrences(s.free, id) == 0);
    assert forall|x: int| 0 <= x < g.capacity implies
        #[trigger] occurrences(a.live, x) + occurrences(a.free, x) == bit(x < a.bump) by {
        remove_occurrences(s.live, index, x);
        prepend_occurrences(s.free, id, x);
    }
    assert forall|k: int| 0 <= k < a.free.len() implies
        #[trigger] a.links[a.free[k]] == if k + 1 < a.free.len() { a.free[k + 1] } else { 65535 } by {
        if k > 0 {
            assert(a.free[k] == s.free[k - 1]);
            member_positive(s.free, k - 1);
            assert(s.free[k - 1] != id);
            assert(s.links[s.free[k - 1]] == if k < s.free.len() { s.free[k] } else { 65535 });
        }
    }
    assert forall|x: int| 0 <= x < g.capacity && occurrences(a.live, x) > 0 implies
        0 <= #[trigger] a.initialized[x] <= a.requested[x] <= g.stride by {
        remove_occurrences(s.live, index, x);
    }
}

pub proof fn allocation_payload_frame(g: Geometry, s: State, request: int, other: int)
    requires partition(g, s), s.count < g.capacity, 0 <= request <= g.stride,
        0 <= other < g.capacity, occurrences(s.live, other) > 0,
    ensures allocate(g, s, request).requested[other] == s.requested[other],
        allocate(g, s, request).initialized[other] == s.initialized[other],
{
    let id = if s.free.len() > 0 { s.free[0] } else { s.bump };
    if s.free.len() > 0 { member_positive(s.free, 0); }
    assert(id != other);
}

pub proof fn release_link_frame(g: Geometry, s: State, index: int, other: int)
    requires partition(g, s), s.count > 1, 0 <= index < s.live.len(),
        0 <= other < g.capacity, other != s.live[index],
    ensures release(g, s, index).links[other] == s.links[other],
{}

pub proof fn reserved_stride_disjoint(g: Geometry, a: int, b: int, request: int)
    requires geometry(g), 0 <= a < b < g.capacity, 0 <= request <= g.stride,
    ensures 32 + a * g.stride + request <= 32 + b * g.stride,
        32 <= 32 + a * g.stride, 32 + b * g.stride + g.stride <= g.span,
        32 + a * g.stride + 2 <= 32 + (a + 1) * g.stride,
{
    assert(a + 1 <= b);
    assert((a + 1) * g.stride <= b * g.stride) by (nonlinear_arith)
        requires a + 1 <= b, g.stride >= 8;
    assert((b + 1) * g.stride <= g.capacity * g.stride) by (nonlinear_arith)
        requires b + 1 <= g.capacity, g.stride >= 8;
    assert(a * g.stride >= 0) by (nonlinear_arith) requires a >= 0, g.stride >= 8;
    assert((a + 1) * g.stride == a * g.stride + g.stride) by (nonlinear_arith);
    assert((b + 1) * g.stride == b * g.stride + g.stride) by (nonlinear_arith);
}

pub open spec fn trailing_padding(g: Geometry) -> int {
    g.span - 32 - g.capacity * g.stride
}
pub proof fn reservation_and_padding(g: Geometry, id: int, request: int)
    requires geometry(g), 0 <= id < g.capacity, 0 <= request <= g.stride,
    ensures 0 <= trailing_padding(g) < g.stride,
        g.span == 32 + g.capacity * g.stride + trailing_padding(g),
        32 <= 32 + id * g.stride,
        32 + id * g.stride + g.stride <= 32 + g.capacity * g.stride,
        0 <= g.stride - request, 2 <= g.stride,
{
    assert(0 <= g.span - 32 - g.capacity * g.stride < g.stride
        && 0 <= id * g.stride
        && id * g.stride + g.stride <= g.capacity * g.stride) by (nonlinear_arith)
        requires 0 <= id < g.capacity, g.stride >= 8,
            32 + g.capacity * g.stride <= g.span,
            g.span < 32 + (g.capacity + 1) * g.stride;
}

// This is a pre-dispatch theorem only. Actual release_span remains a separate
// consumer of the owned span; no post-release memory/frame claim is made.
pub proof fn final_release_dispatch(g: Geometry, s: State, index: int)
    requires partition(g, s), s.count == 1, 0 <= index < s.live.len(),
    ensures s.live.len() == 1, 0 <= s.live[index] < g.capacity,
        s.count - 1 == 0, (s.count == g.capacity) == (g.capacity == 1),
        g.capacity > 1 ==> s.listed,
{}

pub open spec fn step(g: Geometry, before: State, after: State) -> bool {
    (exists|request: int| 0 <= request <= g.stride && before.count < g.capacity
        && after == allocate(g, before, request))
    || (exists|index: int| 0 <= index < before.live.len() && before.count > 1
        && after == release(g, before, index))
}
pub proof fn step_preserves_partition(g: Geometry, before: State, after: State)
    requires partition(g, before), step(g, before, after),
    ensures partition(g, after),
{
    if exists|request: int| 0 <= request <= g.stride && before.count < g.capacity
        && after == allocate(g, before, request) {
        let request = choose|request: int| 0 <= request <= g.stride && before.count < g.capacity
            && after == allocate(g, before, request);
        allocation_preserves_partition(g, before, request);
    } else {
        let index = choose|index: int| 0 <= index < before.live.len() && before.count > 1
            && after == release(g, before, index);
        nonfinal_release_preserves_partition(g, before, index);
    }
}
pub proof fn finite_history_partition(g: Geometry, history: Seq<State>, end: int)
    requires 0 <= end < history.len(), partition(g, history[0]),
        forall|i: int| 0 <= i < history.len() - 1 ==> #[trigger] step(g, history[i], history[i + 1]),
    ensures forall|i: int| 0 <= i <= end ==> #[trigger] partition(g, history[i]),
    decreases end,
{
    if end > 0 {
        finite_history_partition(g, history, end - 1);
        assert(step(g, history[end - 1], history[(end - 1) + 1]));
        step_preserves_partition(g, history[end - 1], history[end]);
    }
}

pub open spec fn filled(g: Geometry, n: nat) -> State {
    State { bump: n as int, count: n as int, head: 65535, listed: n < g.capacity,
        free: Seq::empty(), live: Seq::new(n, |i: int| i),
        links: Seq::new(g.capacity as nat, |i: int| 65535),
        requested: Seq::new(g.capacity as nat, |i: int| 0),
        initialized: Seq::new(g.capacity as nat, |i: int| 0) }
}
pub proof fn ascending_occurrences(n: nat, id: int)
    ensures occurrences(Seq::new(n, |i: int| i), id) == bit(0 <= id < n),
    decreases n,
{
    if n > 0 {
        ascending_occurrences((n - 1) as nat, id);
        let values = Seq::new(n, |i: int| i);
        assert(values.drop_last() =~= Seq::new((n - 1) as nat, |i: int| i));
        assert(values.last() == n - 1);
    }
}
pub proof fn filled_partition(g: Geometry, n: nat)
    requires geometry(g), n <= g.capacity,
    ensures partition(g, filled(g, n)),
{
    assert forall|id: int| 0 <= id < g.capacity implies
        #[trigger] occurrences(filled(g, n).live, id) + occurrences(filled(g, n).free, id) == bit(id < n) by {
        ascending_occurrences(n, id);
    }
}
pub proof fn final_bump_and_full_to_partial(g: Geometry)
    requires geometry(g),
    ensures partition(g, allocate(g, filled(g, (g.capacity - 1) as nat), 1)),
        !allocate(g, filled(g, (g.capacity - 1) as nat), 1).listed,
        allocate(g, filled(g, (g.capacity - 1) as nat), 1).bump == g.capacity,
        g.capacity > 1 ==> partition(g, release(g, filled(g, g.capacity as nat), 0)),
{
    filled_partition(g, (g.capacity - 1) as nat);
    allocation_preserves_partition(g, filled(g, (g.capacity - 1) as nat), 1);
    if g.capacity > 1 {
        filled_partition(g, g.capacity as nat);
        nonfinal_release_preserves_partition(g, filled(g, g.capacity as nat), 0);
    }
}

pub open spec fn witness_geometry() -> Geometry {
    Geometry { class: 0, stride: 8, span: 256, capacity: 28 }
}
pub open spec fn chain_witness() -> State {
    let g = witness_geometry();
    release(g, release(g, release(g, filled(g, 28), 27), 0), 6)
}
pub proof fn nonmonotone_chain_exists()
    ensures partition(witness_geometry(), chain_witness()),
        chain_witness().free == seq![7, 0, 27], chain_witness().bump == 28,
        chain_witness().count == 25, chain_witness().links[7] == 0,
        chain_witness().links[0] == 27, chain_witness().links[27] == 65535,
{
    let g = witness_geometry();
    filled_partition(g, 28);
    let a = release(g, filled(g, 28), 27);
    nonfinal_release_preserves_partition(g, filled(g, 28), 27);
    let b = release(g, a, 0);
    nonfinal_release_preserves_partition(g, a, 0);
    nonfinal_release_preserves_partition(g, b, 6);
    assert(chain_witness().free == seq![7, 0, 27]);
}

pub proof fn nonempty_and_boundary_states_exist()
{
    let g = Geometry { class: 0, stride: 8, span: 256, capacity: 28 };
    conditional_fresh_partition(g);
    let a = allocate(g, fresh(g), 1);
    allocation_preserves_partition(g, fresh(g), 1);
    assert(partition(g, a) && a.count == 1 && a.bump == 1 && a.initialized[0] == 0);
    let b = allocate(g, a, 8);
    allocation_preserves_partition(g, a, 8);
    nonfinal_release_preserves_partition(g, b, 0);
    let c = release(g, b, 0);
    assert(partition(g, c) && c.free == seq![0] && c.live == seq![1]);
    allocation_preserves_partition(g, c, 1);
    assert(allocate(g, c, 1).bump == 2 && allocate(g, c, 1).live == seq![1, 0]);
    let single = Geometry { class: 76, stride: 16384, span: 32768, capacity: 1 };
    conditional_fresh_partition(single);
    allocation_preserves_partition(single, fresh(single), 1);
    let full = allocate(single, fresh(single), 1);
    final_release_dispatch(single, full, 0);
    assert(partition(single, full) && full.count == 1 && !full.listed);
}

// Canonical mutants are shared by positive invalidity theorems and the exact
// wrong-assertion controls. A rejected assertion alone is not an invalidity proof.
pub open spec fn mutant_cycle() -> State {
    let s = chain_witness();
    State { links: s.links.update(7, 7), ..s }
}
pub open spec fn mutant_duplicate() -> State {
    let s = chain_witness();
    State { live: s.live.push(7), count: s.count + 1, ..s }
}
pub open spec fn mutant_lost_tail() -> State {
    let s = chain_witness();
    State { free: seq![7], ..s }
}
pub open spec fn mutant_cardinality() -> State {
    let s = chain_witness();
    State { count: s.count + 1, ..s }
}
pub open spec fn mutant_live_prefix() -> State {
    let after = release(witness_geometry(), chain_witness(), 0);
    State { initialized: after.initialized.update(2, 1),
        requested: after.requested.update(2, 8), ..after }
}

pub proof fn cycle_is_invalid()
    ensures partition(witness_geometry(), chain_witness()),
        mutant_cycle().free[0] == 7, mutant_cycle().free[1] == 0,
        mutant_cycle().links[7] == 7,
        !partition(witness_geometry(), mutant_cycle()),
{
    nonmonotone_chain_exists();
    let bad = mutant_cycle();
    if partition(witness_geometry(), bad) {
        assert(bad.links[bad.free[0]] == bad.free[1]);
    }
}

pub proof fn duplicate_is_invalid()
    ensures partition(witness_geometry(), chain_witness()),
        occurrences(mutant_duplicate().live, 7) > 0,
        occurrences(mutant_duplicate().free, 7) > 0,
        !partition(witness_geometry(), mutant_duplicate()),
{
    nonmonotone_chain_exists();
    let bad = mutant_duplicate();
    member_positive(bad.live, bad.live.len() - 1);
    member_positive(bad.free, 0);
    if partition(witness_geometry(), bad) {
        issued_ownership_is_unique(witness_geometry(), bad, 7);
    }
}

pub proof fn lost_tail_is_invalid()
    ensures partition(witness_geometry(), chain_witness()),
        mutant_lost_tail().free.len() == 1, mutant_lost_tail().live.len() == 25,
        mutant_lost_tail().bump == 28,
        !partition(witness_geometry(), mutant_lost_tail()),
{
    nonmonotone_chain_exists();
}

pub proof fn cardinality_is_invalid()
    ensures partition(witness_geometry(), chain_witness()),
        mutant_cardinality().count == 26, mutant_cardinality().live.len() == 25,
        !partition(witness_geometry(), mutant_cardinality()),
{
    nonmonotone_chain_exists();
}

pub proof fn live_prefix_is_not_a_step()
    ensures partition(witness_geometry(), chain_witness()),
        partition(witness_geometry(), mutant_live_prefix()),
        mutant_live_prefix().live[0] == 2,
        mutant_live_prefix().requested[2] == 8, chain_witness().requested[2] == 0,
        !step(witness_geometry(), chain_witness(), mutant_live_prefix()),
{
    nonmonotone_chain_exists();
    let g = witness_geometry();
    let s = chain_witness();
    nonfinal_release_preserves_partition(g, s, 0);
    let bad = mutant_live_prefix();
    assert(partition(g, bad));
    if step(g, s, bad) {
        if exists|request: int| 0 <= request <= g.stride && s.count < g.capacity
            && bad == allocate(g, s, request) {
            let request = choose|request: int| 0 <= request <= g.stride && s.count < g.capacity
                && bad == allocate(g, s, request);
            assert(bad.count == s.count + 1);
            assert(bad.count == s.count - 1);
        } else {
            let index = choose|index: int| 0 <= index < s.live.len() && s.count > 1
                && bad == release(g, s, index);
            assert(bad.requested[2] == s.requested[2]);
        }
    }
}

}
