type Rows = [Option<Row>; N];
type Request = (u8, Row);

fn image(rows: Rows) -> State {
    let score = |i: usize| rows[i].and_then(|v| v.score);
    let parent = |i: usize| rows[i].and_then(|v| v.parent);
    let unique = Ordered {
        entries: [score(0), score(1), score(2)],
    };
    let foreign = Ordered {
        entries: [parent(0), parent(1), parent(2)],
    };
    State {
        rows,
        indexes: (unique, (foreign, ())),
    }
}

fn exact(state: &State, rows: &Rows) -> bool {
    let slot = |i: usize| {
        state.rows[i] == rows[i]
            && state.indexes.0.entries[i] == rows[i].and_then(|r| r.score)
            && state.indexes.1.0.entries[i] == rows[i].and_then(|r| r.parent)
    };
    slot(0) && slot(1) && slot(2)
}

// Independent sequential specification. Every prefix must be a lawful table.
// No SDK preflight, projection or index lookup participates in this decision.
fn lawful<const SELF: bool>(rows: &Rows, parents: &[bool; N]) -> bool {
    let valid = |row: Option<Row>| match row {
        None => true,
        Some(row) => {
            row.valid
                && row.parent.is_none_or(|k| {
                    let j = k as usize;
                    j < N && if SELF { rows[j].is_some() } else { parents[j] }
                })
        }
    };
    let unique = |i: usize, j: usize| {
        rows[i]
            .and_then(|v| v.score)
            .is_none_or(|s| rows[j].and_then(|v| v.score) != Some(s))
    };
    valid(rows[0])
        && valid(rows[1])
        && valid(rows[2])
        && unique(0, 1)
        && unique(1, 2)
        && unique(0, 2)
}

fn authorized<const SELF: bool>(
    mut before: Rows,
    parents: &[bool; N],
    requests: &[Request],
    limit: usize,
) -> bool {
    if requests.len() > limit {
        return false;
    }
    for &(id, row) in requests {
        if before[id as usize].replace(row).is_some() || !lawful::<SELF>(&before, parents) {
            return false;
        }
    }
    true
}

fn database<const SELF: bool>(rows: Rows, parents: [bool; N]) -> Database<true, SELF> {
    Database {
        handles: Handles {
            state: RefCell::new(image(rows)),
            parents,
        },
    }
}

fn request() -> Request {
    (kani::any::<u8>() % N as u8, kani::any())
}

// Keep each slice length statically visible to the solver. A single
// symbolic allocation size makes CBMC spend most of its time on Vec.
fn check<const SELF: bool, const LEN: usize>(
    witness: impl FnOnce(Rows, [Request; 2], usize, Result<()>),
) {
    let rows: Rows = [kani::any(), kani::any(), kani::any()];
    let parents = [kani::any(), kani::any(), kani::any()];
    if !lawful::<SELF>(&rows, &parents) {
        return;
    }
    let db = database::<SELF>(rows, parents);
    let inputs = [request(), request()];
    let limit = (kani::any::<u8>() % 3) as usize;
    let batch = &inputs[..LEN];
    let expected = authorized::<SELF>(rows, &parents, batch, limit);
    let result = db.check_inserts(&Scope, batch, limit);
    assert!(
        exact(&db.handles.state.borrow(), &rows),
        "preflight preserves complete primary and index state"
    );
    assert!(
        result.is_ok() == expected,
        "admit every legal batch and refuse every illegal batch"
    );
    witness(rows, inputs, limit, result);
    if result.is_ok() {
        let mut prefix = rows;
        let mut gate = RootData { poisoned: false };
        let mut commit = |(id, row): Request| {
            let committed = db.insert(&Scope, id, row, &mut gate);
            prefix[id as usize] = Some(row);
            assert!(
                committed.is_ok() && !gate.poisoned,
                "every admitted prefix commits with a healthy gate"
            );
            assert!(
                exact(&db.handles.state.borrow(), &prefix),
                "exact committed prefix and both indexes with untouched neighbor"
            );
        };
        commit(inputs[0]);
        if LEN == 2 {
            commit(inputs[1]);
        }
    }
}

fn one(_: Rows, _: [Request; 2], _: usize, result: Result<()>) {
    kani::cover!(result.is_ok(), "single insert accepted");
    kani::cover!(
        result == Err(Error::Unique { index: 0 }),
        "existing unique key refused"
    );
    kani::cover!(
        matches!(result, Err(Error::MissingParent { .. })),
        "missing parent refused"
    );
    kani::cover!(result == Err(Error::InvalidKey), "invalid row refused");
}

fn two(rows: Rows, inputs: [Request; 2], limit: usize, result: Result<()>) {
    kani::cover!(
        result.is_ok() && rows[0].is_some(),
        "two inserts preserve a neighbor"
    );
    kani::cover!(
        limit == 1 && result == Err(Error::Limit),
        "bounded scratch refused"
    );
    kani::cover!(
        inputs[0].0 == inputs[1].0 && result == Err(Error::DuplicatePrimary),
        "duplicate id refused"
    );
    kani::cover!(
        inputs[0].1.score == inputs[1].1.score
            && rows[0].is_none()
            && rows[1].is_none()
            && rows[2].is_none()
            && result == Err(Error::Unique { index: 0 }),
        "cross-row duplicate refused"
    );
    kani::cover!(
        result.is_ok() && inputs[1].1.parent == Some(inputs[0].0),
        "second row references first id"
    );
    kani::cover!(
        result.is_ok() && inputs[0].1.parent == Some(inputs[0].0),
        "first row references own id"
    );
}

#[kani::proof]
#[kani::unwind(3)]
fn empty() {
    // No parent lookup participates when there are no inputs.
    let rows: Rows = [kani::any(), kani::any(), kani::any()];
    let parents = [kani::any(), kani::any(), kani::any()];
    let limit = kani::any::<usize>();
    let local = database::<true>(rows, parents);
    let external = database::<false>(rows, parents);
    let a = local.check_inserts(&Scope, &[], limit);
    let b = external.check_inserts(&Scope, &[], limit);
    assert!(a.is_ok() && b.is_ok(), "empty request always accepted");
    assert!(
        exact(&local.handles.state.borrow(), &rows)
            && exact(&external.handles.state.borrow(), &rows),
        "empty request preserves both complete states"
    );
    kani::cover!(
        limit == 0 && a.is_ok() && b.is_ok(),
        "empty request with zero limit"
    );
}

#[kani::proof]
#[kani::unwind(3)]
fn self_foreign() {
    check::<true, 2>(two);
}

#[kani::proof]
#[kani::unwind(3)]
fn native_entry() {
    check::<false, 2>(two);
}

#[kani::proof]
#[kani::unwind(3)]
fn self_single() {
    check::<true, 1>(one);
}

#[kani::proof]
#[kani::unwind(3)]
fn external_single() {
    check::<false, 1>(one);
}

fn pair() -> [Request; 2] {
    [
        (
            1,
            Row {
                score: Some(11),
                parent: None,
                valid: true,
            },
        ),
        (
            2,
            Row {
                score: Some(12),
                parent: Some(1),
                valid: true,
            },
        ),
    ]
}

#[kani::proof]
#[kani::unwind(4)]
fn missing_unique() {
    let db = database::<true>([None; N], [false; N]);
    let mut batch = pair();
    batch[1].1.score = batch[0].1.score;
    let result = db.check_inserts(&Scope, &batch, 2);
    kani::cover!(result.is_ok(), "broken cross-row check admits duplicate");
    assert!(
        result == Err(Error::Unique { index: 0 }),
        "NEGATIVE_BATCH_UNIQUE"
    );
}

#[kani::proof]
#[kani::unwind(4)]
fn reject_legal() {
    let db = database::<true>([None; N], [false; N]);
    let result = db.check_inserts(&Scope, &pair(), 2);
    kani::cover!(result == Err(Error::Limit), "wrong bound rejects exact fit");
    assert!(result.is_ok(), "NEGATIVE_BATCH_LIMIT");
}

#[kani::proof]
#[kani::unwind(4)]
fn stale_input() {
    let db = database::<true>([None; N], [false; N]);
    let mut batch = pair();
    let mut gate = RootData { poisoned: false };
    let approved = db.check_inserts(&Scope, &batch, 2);
    batch[1].1.score = batch[0].1.score;
    let first = db.insert(&Scope, batch[0].0, batch[0].1, &mut gate);
    let second = db.insert(&Scope, batch[1].0, batch[1].1, &mut gate);
    kani::cover!(
        approved.is_ok() && first.is_ok() && second == Err(Error::Unique { index: 0 }),
        "approval reserves nothing after an input changes"
    );
    assert!(second.is_ok(), "NEGATIVE_BATCH_CHANGED_INPUT");
}

#[kani::proof]
#[kani::unwind(4)]
fn reverse_parent() {
    let db = database::<true>([None; N], [false; N]);
    let batch = pair();
    let approved = db.check_inserts(&Scope, &batch, 2);
    let mut gate = RootData { poisoned: false };
    let result = db.insert(&Scope, batch[1].0, batch[1].1, &mut gate);
    kani::cover!(
        approved.is_ok() && result == Err(Error::MissingParent { table: TABLE }),
        "approval depends on insertion order"
    );
    assert!(result.is_ok(), "NEGATIVE_BATCH_REVERSE_PARENT");
}

#[kani::proof]
#[kani::unwind(4)]
fn skip_index() {
    let db = database::<false>([None; N], [false; N]);
    let batch = pair();
    let approved = db.check_inserts(&Scope, &batch[..1], 1);
    let mut gate = RootData { poisoned: false };
    let (id, row) = batch[0];
    let committed = db.insert(&Scope, id, row, &mut gate);
    let state = db.handles.state.borrow();
    kani::cover!(
        approved.is_ok() && committed.is_ok() && state.rows[1] == Some(row),
        "primary installed despite skipped unique index"
    );
    assert!(
        exact(&state, &[None, Some(row), None]),
        "NEGATIVE_BATCH_INDEX"
    );
}
