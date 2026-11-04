use vstd::prelude::*;

verus! {

// The abstract authority relates every logical page to one exact owned run.
// This is a specification layer; executable correspondence is a separate gate.
pub struct Run {
    pub start: int,
    pub count: int,
    pub owner: int,
}

pub open spec fn covers(r: Run, p: int) -> bool {
    r.start <= p < r.start + r.count
}

pub open spec fn overlaps(a: Run, b: Run) -> bool {
    a.start < b.start + b.count && b.start < a.start + a.count
}

pub open spec fn valid_run(r: Run, committed: int) -> bool {
    0 <= r.start && 0 < r.count && r.start + r.count <= committed && 1 <= r.owner <= 3
}

pub open spec fn valid_runs(runs: Seq<Run>, committed: int) -> bool {
    0 < committed <= 98304
    && (forall|i: int| 0 <= i < runs.len() ==> #[trigger] valid_run(runs[i], committed))
    && (forall|i: int, j: int| 0 <= i < j < runs.len() ==> !#[trigger] overlaps(runs[i], runs[j]))
}

pub open spec fn covering_index(runs: Seq<Run>, p: int) -> int {
    choose|i: int| 0 <= i < runs.len() && #[trigger] covers(runs[i], p)
}

pub open spec fn owner_at(runs: Seq<Run>, p: int) -> int {
    if exists|i: int| 0 <= i < runs.len() && #[trigger] covers(runs[i], p) {
        runs[covering_index(runs, p)].owner
    } else { 0 }
}

pub open spec fn same_run(a: Run, b: Run) -> bool {
    a.start == b.start && a.count == b.count && a.owner == b.owner
}

pub proof fn covering_runs_overlap(a: Run, b: Run, p: int)
    requires covers(a, p), covers(b, p),
    ensures overlaps(a, b),
{}

pub proof fn unique_cover(runs: Seq<Run>, committed: int, p: int, i: int, j: int)
    requires valid_runs(runs, committed),
        0 <= i < runs.len(), 0 <= j < runs.len(), covers(runs[i], p), covers(runs[j], p),
    ensures i == j,
{
    if i < j {
        covering_runs_overlap(runs[i], runs[j], p);
    } else if j < i {
        covering_runs_overlap(runs[j], runs[i], p);
    }
}

pub proof fn owner_of_cover(runs: Seq<Run>, committed: int, p: int, i: int)
    requires valid_runs(runs, committed), 0 <= i < runs.len(), covers(runs[i], p),
    ensures owner_at(runs, p) == runs[i].owner,
{
    assert(exists|j: int| 0 <= j < runs.len() && covers(runs[j], p));
    let j = covering_index(runs, p);
    assert(0 <= j < runs.len() && covers(runs[j], p));
    unique_cover(runs, committed, p, i, j);
}

pub proof fn append_disjoint_run(runs: Seq<Run>, old_committed: int, new_committed: int, r: Run)
    requires valid_runs(runs, old_committed), old_committed <= new_committed <= 98304,
        valid_run(r, new_committed),
        forall|i: int| 0 <= i < runs.len() ==> !#[trigger] overlaps(runs[i], r),
    ensures valid_runs(runs.push(r), new_committed),
        forall|p: int| covers(r, p) ==> owner_at(runs.push(r), p) == r.owner,
        forall|p: int| !covers(r, p) ==> owner_at(runs.push(r), p) == owner_at(runs, p),
{
    let next = runs.push(r);
    assert forall|i: int| 0 <= i < next.len() implies valid_run(next[i], new_committed) by {
        if i < runs.len() {
            assert(next[i] == runs[i]);
            assert(valid_run(runs[i], old_committed));
        } else { assert(next[i] == r); }
    }
    assert forall|i: int, j: int| 0 <= i < j < next.len() implies !overlaps(next[i], next[j]) by {
        if j == runs.len() { assert(next[j] == r); }
        else { assert(next[i] == runs[i] && next[j] == runs[j]); }
    }
    assert forall|p: int| covers(r, p) implies owner_at(next, p) == r.owner by {
        owner_of_cover(next, new_committed, p, runs.len() as int);
    }
    assert forall|p: int| !covers(r, p) implies owner_at(next, p) == owner_at(runs, p) by {
        if exists|i: int| 0 <= i < runs.len() && covers(runs[i], p) {
            let i = choose|i: int| 0 <= i < runs.len() && covers(runs[i], p);
            owner_of_cover(runs, old_committed, p, i);
            owner_of_cover(next, new_committed, p, i);
        } else {
            assert(!(exists|i: int| 0 <= i < next.len() && covers(next[i], p))) by {
                if exists|i: int| 0 <= i < next.len() && covers(next[i], p) {
                    let i = choose|i: int| 0 <= i < next.len() && covers(next[i], p);
                    assert(i < runs.len());
                }
            }
        }
    }
}

pub proof fn remove_exact_run(runs: Seq<Run>, committed: int, index: int)
    requires valid_runs(runs, committed), 0 <= index < runs.len(),
    ensures valid_runs(runs.remove(index), committed),
        forall|p: int| covers(runs[index], p) ==> owner_at(runs.remove(index), p) == 0,
        forall|p: int| !covers(runs[index], p) ==> owner_at(runs.remove(index), p) == owner_at(runs, p),
{
    let next = runs.remove(index);
    assert forall|i: int| 0 <= i < next.len() implies valid_run(next[i], committed) by {
        let old_i = if i < index { i } else { i + 1 };
        assert(next[i] == runs[old_i]);
    }
    assert forall|i: int, j: int| 0 <= i < j < next.len() implies !overlaps(next[i], next[j]) by {
        let old_i = if i < index { i } else { i + 1 };
        let old_j = if j < index { j } else { j + 1 };
        assert(next[i] == runs[old_i] && next[j] == runs[old_j]);
    }
    assert forall|p: int| covers(runs[index], p) implies owner_at(next, p) == 0 by {
        assert(!(exists|i: int| 0 <= i < next.len() && covers(next[i], p))) by {
            if exists|i: int| 0 <= i < next.len() && covers(next[i], p) {
                let i = choose|i: int| 0 <= i < next.len() && covers(next[i], p);
                let old_i = if i < index { i } else { i + 1 };
                assert(next[i] == runs[old_i]);
                unique_cover(runs, committed, p, old_i, index);
            }
        }
    }
    assert forall|p: int| !covers(runs[index], p) implies owner_at(next, p) == owner_at(runs, p) by {
        if exists|i: int| 0 <= i < runs.len() && covers(runs[i], p) {
            let i = choose|i: int| 0 <= i < runs.len() && covers(runs[i], p);
            assert(i != index);
            let new_i = if i < index { i } else { i - 1 };
            assert(next[new_i] == runs[i]);
            owner_of_cover(runs, committed, p, i);
            owner_of_cover(next, committed, p, new_i);
        } else {
            assert(!(exists|i: int| 0 <= i < next.len() && covers(next[i], p))) by {
                if exists|i: int| 0 <= i < next.len() && covers(next[i], p) {
                    let i = choose|i: int| 0 <= i < next.len() && covers(next[i], p);
                    let old_i = if i < index { i } else { i + 1 };
                    assert(next[i] == runs[old_i]);
                }
            }
        }
    }
}


pub open spec fn has_runtime(runs: Seq<Run>) -> bool {
    exists|i: int| 0 <= i < runs.len() && #[trigger] runtime_run(runs[i])
}

pub open spec fn runtime_run(r: Run) -> bool { r.owner == 1 }

pub open spec fn runtime_index(runs: Seq<Run>) -> int {
    choose|i: int| 0 <= i < runs.len() && #[trigger] runtime_run(runs[i])
}

pub open spec fn recovered(runs: Seq<Run>) -> Seq<Run>
    decreases runs.len(),
{
    if has_runtime(runs) {
        recovered(runs.remove(runtime_index(runs)))
    } else { runs }
}

pub proof fn recovery_preserves_partition_and_other_owners(runs: Seq<Run>, committed: int)
    requires valid_runs(runs, committed),
    ensures valid_runs(recovered(runs), committed),
        !has_runtime(recovered(runs)),
        forall|p: int| owner_at(recovered(runs), p)
            == if owner_at(runs, p) == 1 { 0 } else { owner_at(runs, p) },
        forall|i: int| 0 <= i < runs.len() && runs[i].owner != 1
            ==> exists|j: int| 0 <= j < recovered(runs).len()
                && #[trigger] same_run(recovered(runs)[j], runs[i]),
    decreases runs.len(),
{
    if has_runtime(runs) {
        let index = runtime_index(runs);
        assert(0 <= index < runs.len() && runs[index].owner == 1);
        let next = runs.remove(index);
        remove_exact_run(runs, committed, index);
        recovery_preserves_partition_and_other_owners(next, committed);
        assert(recovered(runs) == recovered(next));
        assert forall|p: int| owner_at(recovered(runs), p)
            == if owner_at(runs, p) == 1 { 0 } else { owner_at(runs, p) } by {
            if covers(runs[index], p) {
                owner_of_cover(runs, committed, p, index);
            }
        }
        assert forall|i: int| 0 <= i < runs.len() && runs[i].owner != 1
            implies exists|j: int| 0 <= j < recovered(runs).len()
                && #[trigger] same_run(recovered(runs)[j], runs[i]) by {
            assert(i != index);
            let new_i = if i < index { i } else { i - 1 };
            assert(0 <= new_i < next.len());
            assert(next[new_i] == runs[i]);
            assert(exists|j: int| 0 <= j < recovered(next).len()
                && same_run(recovered(next)[j], next[new_i]));
        }
    } else {
        assert(recovered(runs) == runs);
        assert forall|p: int| owner_at(runs, p) != 1 by {
            if exists|i: int| 0 <= i < runs.len() && covers(runs[i], p) {
                let i = covering_index(runs, p);
                assert(0 <= i < runs.len() && covers(runs[i], p));
                assert(!runtime_run(runs[i]));
                owner_of_cover(runs, committed, p, i);
            }
        }
        assert forall|i: int| 0 <= i < runs.len() && runs[i].owner != 1
            implies exists|j: int| 0 <= j < runs.len()
                && #[trigger] same_run(runs[j], runs[i]) by {
            assert(same_run(runs[i], runs[i]));
        }
    }
}

pub open spec fn controls(runs: Seq<Run>, p: int, reserved: int, protected: Run) -> bool {
    owner_at(runs, p) == 3 <==> (0 <= p < reserved || covers(protected, p))
}

pub proof fn fresh_control_partition(reserved: int, protected: Run, committed: int)
    requires 0 < reserved <= committed <= 98304,
        reserved <= protected.start, 0 < protected.count,
        protected.start + protected.count <= committed, protected.owner == 3,
    ensures
        valid_runs(seq![Run { start: 0, count: reserved, owner: 3 }, protected], committed),
        forall|p: int| controls(seq![Run { start: 0, count: reserved, owner: 3 }, protected],
            p, reserved, protected),
{
    let prefix = Run { start: 0, count: reserved, owner: 3 };
    let empty = Seq::<Run>::empty();
    assert(valid_runs(empty, committed));
    append_disjoint_run(empty, committed, committed, prefix);
    let one = empty.push(prefix);
    append_disjoint_run(one, committed, committed, protected);
    let both = one.push(protected);
    assert(both =~= seq![prefix, protected]);
    assert forall|p: int| controls(both, p, reserved, protected) by {
        if covers(prefix, p) {
            owner_of_cover(both, committed, p, 0);
        } else if covers(protected, p) {
            owner_of_cover(both, committed, p, 1);
        } else {
            assert(!(exists|i: int| 0 <= i < both.len() && covers(both[i], p))) by {
                if exists|i: int| 0 <= i < both.len() && covers(both[i], p) {
                    let i = choose|i: int| 0 <= i < both.len() && covers(both[i], p);
                    assert(i == 0 || i == 1);
                }
            }
        }
    }
}


pub proof fn free_interval_is_disjoint(runs: Seq<Run>, committed: int, r: Run)
    requires valid_runs(runs, committed), 0 < r.count,
        forall|p: int| covers(r, p) ==> #[trigger] owner_at(runs, p) == 0,
    ensures forall|i: int| 0 <= i < runs.len() ==> !#[trigger] overlaps(runs[i], r),
{
    assert forall|i: int| 0 <= i < runs.len() implies !overlaps(runs[i], r) by {
        assert(valid_run(runs[i], committed));
        if overlaps(runs[i], r) {
            let p = if runs[i].start >= r.start { runs[i].start } else { r.start };
            assert(covers(runs[i], p) && covers(r, p));
            owner_of_cover(runs, committed, p, i);
            assert(owner_at(runs, p) == 0);
        }
    }
}

pub proof fn claim_preserves_control_coverage(
    runs: Seq<Run>, committed: int, new_committed: int, r: Run, reserved: int, protected: Run,
)
    requires valid_runs(runs, committed), committed <= new_committed <= 98304,
        valid_run(r, new_committed), 1 <= r.owner <= 2,
        forall|p: int| covers(r, p) ==> #[trigger] owner_at(runs, p) == 0,
        forall|p: int| controls(runs, p, reserved, protected),
    ensures valid_runs(runs.push(r), new_committed),
        forall|p: int| controls(runs.push(r), p, reserved, protected),
{
    free_interval_is_disjoint(runs, committed, r);
    append_disjoint_run(runs, committed, new_committed, r);
    assert forall|p: int| controls(runs.push(r), p, reserved, protected) by {
        assert(controls(runs, p, reserved, protected));
        if covers(r, p) {
            assert(owner_at(runs, p) == 0);
            assert(owner_at(runs.push(r), p) == r.owner);
        } else {
            assert(owner_at(runs.push(r), p) == owner_at(runs, p));
        }
    }
}

pub proof fn release_preserves_control_coverage(
    runs: Seq<Run>, committed: int, index: int, reserved: int, protected: Run,
)
    requires valid_runs(runs, committed), 0 <= index < runs.len(), runs[index].owner != 3,
        forall|p: int| controls(runs, p, reserved, protected),
    ensures valid_runs(runs.remove(index), committed),
        forall|p: int| controls(runs.remove(index), p, reserved, protected),
{
    remove_exact_run(runs, committed, index);
    assert forall|p: int| controls(runs.remove(index), p, reserved, protected) by {
        assert(controls(runs, p, reserved, protected));
        if covers(runs[index], p) {
            owner_of_cover(runs, committed, p, index);
            assert(owner_at(runs.remove(index), p) == 0);
        } else {
            assert(owner_at(runs.remove(index), p) == owner_at(runs, p));
        }
    }
}

pub proof fn recovery_preserves_control_coverage(
    runs: Seq<Run>, committed: int, reserved: int, protected: Run,
)
    requires valid_runs(runs, committed),
        forall|p: int| controls(runs, p, reserved, protected),
    ensures valid_runs(recovered(runs), committed), !has_runtime(recovered(runs)),
        forall|p: int| controls(recovered(runs), p, reserved, protected),
{
    recovery_preserves_partition_and_other_owners(runs, committed);
    assert forall|p: int| controls(recovered(runs), p, reserved, protected) by {
        assert(controls(runs, p, reserved, protected));
        assert(owner_at(recovered(runs), p) == if owner_at(runs, p) == 1 { 0 } else { owner_at(runs, p) });
    }
}

}
