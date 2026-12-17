use binding::Memory;

// Reuse the service bindings in a fresh query and resolve both slots again.
// The old write scope, all guards and the write Context have already ended.
fn readback(
    store: &Store,
    left: &TypedOwner,
    right: &TypedOwner,
    from: &Memory<M>,
    to: &Memory<M>,
) -> (Account, Account) {
    let cx = scope::Context::fixture_new(store, true);
    let access = cx.fixture_read_scope();
    let x = *from.view(&access).read().unwrap();
    let y = *to.view(&access).read().unwrap();
    assert!(
        cx.completion() == Ok(()),
        "fresh readers release every loan"
    );
    // SAFETY: both typed allocations outlive this observation. With no
    // outstanding guards or other frame, ordinary shared borrows are valid.
    let original_x = unsafe { *(*left.pointer).data.borrow() };
    let original_y = unsafe { *(*right.pointer).data.borrow() };
    assert!(
        x == original_x && y == original_y,
        "each view reads its own original allocation"
    );
    (x, y)
}

fn execute(x: Account, y: Account, amount: u64) -> (Outcome, Account, Account) {
    let left = TypedOwner::new(x);
    let right = TypedOwner::new(y);
    let (store, a, b) = directory(&left, &right);
    let from = Memory::bind(bind(&store, &left, a), &KEY);
    let to = Memory::bind(bind(&store, &right, b), &KEY);
    let outcome = {
        let cx = scope::Context::fixture_new(&store, false);
        let access = cx.fixture_scope();
        let outcome = transfer(from.view(&access), to.view(&access), amount);
        assert!(
            cx.count() == 0 && cx.completion() == Ok(()),
            "dispatch releases all its loans"
        );
        outcome
    };
    let (after_x, after_y) = readback(&store, &left, &right, &from, &to);
    (outcome, after_x, after_y)
}

#[kani::proof]
#[kani::unwind(4)]
fn balances() {
    let x = Account {
        balance: kani::any(),
        tag: kani::any(),
    };
    let y = Account {
        balance: kani::any(),
        tag: kani::any(),
    };
    let amount: u64 = kani::any();
    let (outcome, left, right) = execute(x, y, amount);

    // Independent widened arithmetic and an exact error for each refusal.
    let q = u128::from(amount);
    let credit = u128::from(y.balance) + q;
    let expected = if q == 0 {
        Err(Refusal::Zero)
    } else if q > u128::from(x.balance) {
        Err(Refusal::Insufficient)
    } else if credit > u128::from(u64::MAX) {
        Err(Refusal::Overflow)
    } else {
        Ok(())
    };
    assert!(
        outcome == Ok(expected),
        "all legal transfers succeed and refusals have the prescribed order"
    );
    assert!(
        left.tag == x.tag && right.tag == y.tag,
        "both private tags survive the transfer"
    );
    if expected.is_ok() {
        assert!(
            u128::from(left.balance) + q == u128::from(x.balance)
                && u128::from(right.balance) == credit,
            "exact debit and credit in a fresh scope"
        );
    } else {
        assert!(
            left == x && right == y,
            "refusal leaves both original accounts unchanged"
        );
    }
    kani::cover!(
        outcome == Ok(Ok(())) && left.balance == 0 && right.balance == u64::MAX,
        "successful depletion and exact maximum credit"
    );
    kani::cover!(
        outcome == Ok(Ok(())) && left.balance > 0 && left.tag != right.tag,
        "distinct tags survive a partial transfer"
    );
    kani::cover!(outcome == Ok(Err(Refusal::Zero)), "zero amount refused");
    kani::cover!(
        outcome == Ok(Err(Refusal::Insufficient)) && credit > u128::from(u64::MAX),
        "insufficient debit takes precedence over overflow"
    );
    kani::cover!(
        outcome == Ok(Err(Refusal::Overflow)),
        "credit refuses after a successful debit decision"
    );
}

#[kani::proof]
#[kani::unwind(4)]
fn conflicting_destination() {
    let x = Account {
        balance: 3,
        tag: kani::any(),
    };
    let y = Account {
        balance: 7,
        tag: kani::any(),
    };
    let left = TypedOwner::new(x);
    let right = TypedOwner::new(y);
    let (store, a, b) = directory(&left, &right);
    let stale: bool = kani::any();
    let to = Memory::bind(bind(&store, &right, b), &KEY);
    // Reissue only the directory entry. Reuse the same still-live fixture
    // allocation to ensure that pointer equality alone cannot admit it.
    let current = if stale {
        store.directory(|d| {
            metadata_remove(d, b).unwrap();
            metadata_insert(d, right.address(), M::physical_contract()).unwrap()
        })
    } else {
        b
    };
    let from = Memory::bind(bind(&store, &left, a), &KEY);
    let current_to = Memory::bind(bind(&store, &right, current), &KEY);
    let outcome = {
        let cx = scope::Context::fixture_new(&store, false);
        let access = cx.fixture_scope();
        let writer = current_to.view(&access).write().unwrap();
        let outcome = transfer(from.view(&access), to.view(&access), 2);
        let expected = if stale { Error::Stale } else { Error::Borrowed };
        assert!(
            outcome == Err(expected),
            "generation checked before borrowing the destination"
        );
        assert!(
            cx.count() == 1 && cx.completion() == Err(Error::Borrowed) && *writer == y,
            "late refusal drops the debit plan and preserves the incoming writer"
        );
        drop(writer);
        assert!(
            cx.completion() == Ok(()),
            "writer release opens the completion fence"
        );
        outcome
    };
    let (after_x, after_y) = readback(&store, &left, &right, &from, &current_to);
    assert!(
        after_x == x && after_y == y,
        "a destination error cannot publish either update"
    );
    kani::cover!(
        outcome == Err(Error::Stale)
            && current.slot == b.slot
            && current.generation != b.generation,
        "same-slot same-address stale destination refused"
    );
    kani::cover!(
        outcome == Err(Error::Borrowed),
        "live competing destination writer refused"
    );
}

#[kani::proof]
#[kani::unwind(4)]
fn wrong_commit() {
    let x = Account {
        balance: 10,
        tag: 1,
    };
    let y = Account {
        balance: 10,
        tag: 2,
    };
    let (outcome, left, right) = execute(x, y, 3);
    kani::cover!(
        outcome == Ok(Ok(())),
        "misapplied transfer still returns success"
    );
    assert!(
        left.balance == 7 && right.balance == 13,
        "NEGATIVE_CONTROL_TYPED_DISPATCH_AMOUNT"
    );
}

#[kani::proof]
#[kani::unwind(4)]
fn premature_debit() {
    let x = Account {
        balance: 10,
        tag: 1,
    };
    let y = Account {
        balance: u64::MAX,
        tag: 2,
    };
    let (outcome, left, right) = execute(x, y, 3);
    kani::cover!(
        outcome == Ok(Err(Refusal::Overflow)),
        "second dispatch reports overflow"
    );
    assert!(
        left == x && right == y,
        "NEGATIVE_CONTROL_TYPED_DISPATCH_EARLY"
    );
}

#[kani::proof]
#[kani::unwind(4)]
fn leaked_counter() {
    let left = TypedOwner::new(Account { balance: 3, tag: 1 });
    let right = TypedOwner::new(Account { balance: 0, tag: 2 });
    let (store, a, b) = directory(&left, &right);
    let cx = scope::Context::fixture_new(&store, false);
    let access = cx.fixture_scope();
    let from = Memory::bind(bind(&store, &left, a), &KEY);
    let to = Memory::bind(bind(&store, &right, b), &KEY);
    let outcome = transfer(from.view(&access), to.view(&access), 2);
    kani::cover!(
        outcome == Ok(Ok(())) && cx.count() == 2,
        "both writes left their counters outstanding"
    );
    assert!(
        cx.completion() == Ok(()),
        "NEGATIVE_CONTROL_TYPED_DISPATCH_LOAN"
    );
}
