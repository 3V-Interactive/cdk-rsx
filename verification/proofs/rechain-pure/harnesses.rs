#[kani::proof]
#[kani::unwind(6)]
fn bound_transfer() {
    let old: Row = kani::any();
    let other: Row = kani::any();
    let source = RefCell::new(old);
    let neighbor = RefCell::new(other);
    let tx = Tx { authorized: kani::any(), amount: kani::any() };
    let reducer = pure::<Transfers, _, _, _>(view(&source), decide, apply);
    if kani::any::<bool>() {
        // The owner must be readable before making any business decision.
        let writer = view(&source).write().unwrap();
        let busy = reducer.prepare(&tx);
        assert!(matches!(busy, Err(Error::Borrowed)));
        assert!(matches!(view(&source).transition(&tx, decide, apply), Err(Error::Borrowed)));
        assert!(*writer == old && *neighbor.borrow() == other);
        kani::cover!(!tx.authorized, "busy owner precedes business refusal");
        kani::cover!(tx.authorized, "decision blocked by writer");
        return;
    }
    let decision = reducer.prepare(&tx).unwrap();

    // Independent arithmetic on widened values, with the specified refusal order.
    let amount = u16::from(tx.amount);
    let credit = u16::from(old.2) + amount;
    let refusal = if !tx.authorized {
        Some(1)
    } else if amount == 0 {
        Some(2)
    } else if amount > u16::from(old.0) {
        Some(3)
    } else if credit > 255 {
        Some(4)
    } else {
        None
    };
    assert!(decision.as_ref().err().copied() == refusal);
    assert!(*source.borrow() == old && *neighbor.borrow() == other);
    // Apply the same decision to an independent, unlogged owner.
    let local = RefCell::new(old);
    let direct = view(&local).transition(&tx, decide, apply).unwrap();
    assert!(direct.err() == refusal);
    assert!(view(&local).write().is_ok());
    kani::cover!(refusal == Some(1), "authorization refused");
    kani::cover!(refusal == Some(2), "zero transfer refused");
    kani::cover!(refusal == Some(3), "insufficient debit refused");
    kani::cover!(refusal == Some(4), "credit overflow refused");
    let Ok(plan) = decision else {
        assert!(*local.borrow() == old);
        assert!(view(&source).write().is_ok());
        return;
    };
    let direct = *local.borrow();
    assert!(u16::from(direct.0) + amount == u16::from(old.0));
    assert!(u16::from(direct.2) == credit && direct.1 == old.1);

    // The prepared plan alone must block write interference, even via another view.
    let blocked = view(&source).write().is_err();
    assert!(blocked && view(&source).read().is_ok());
    assert!(view(&neighbor).write().is_ok());
    kani::cover!(blocked, "live plan excludes another writer");
    if kani::any::<bool>() {
        // A later refusal can discard an admitted plan before dispatch.
        drop(plan);
        let released = view(&source).write().is_ok();
        assert!(released && *source.borrow() == old);
        kani::cover!(released, "abandoned plan releases loan");
        return;
    }

    // Both the original binding and its write function must travel with the plan.
    let wrapper = pure::<Transfers, _, _, _>(view(&neighbor), decide, wrong_apply);
    let held = kani::any::<bool>().then(|| view(&source).read().unwrap());
    let chain: u8 = kani::any();
    let result = wrapper.commit(plan, 0, &CommitToken { chain });
    let accepted = chain == Transfers::ID && held.is_none();
    assert!(result.is_ok() == accepted);
    assert!(*neighbor.borrow() == other);
    let next = *source.borrow();
    if accepted {
        assert!(next == direct);
    } else {
        assert!(next == old);
    }
    kani::cover!(accepted && next.0 == 0 && next.2 == 255, "exact transfer at both limits");
    kani::cover!(chain != Transfers::ID && held.is_none(), "wrong chain refused");
    kani::cover!(chain == Transfers::ID && held.is_some(), "unrelated reader prevents install");
    drop(held);
    assert!(view(&source).write().is_ok());
}

#[kani::proof]
#[kani::unwind(6)]
fn nested_owners() {
    // First refusal in left-to-right order wins, even with multiple bad rows.
    let parent_ok = kani::any::<bool>();
    let first_ok = kani::any::<bool>();
    let last_ok = kani::any::<bool>();
    let before = (
        (u8::from(parent_ok), 1, 0),
        (1, 2, if first_ok { 254 } else { 255 }),
        (u8::from(last_ok), 3, 7),
    );
    let parent = RefCell::new(before.0);
    let first = RefCell::new(before.1);
    let last = RefCell::new(before.2);
    let owners = (
        pure::<Transfers, _, _, _>(view(&parent), decide, apply),
        (
            pure::<Transfers, _, _, _>(view(&first), decide, apply),
            pure::<Transfers, _, _, _>(view(&last), decide, apply),
        ),
    );
    let tx = Tx { authorized: true, amount: 1 };
    let decision = owners.prepare(&tx).unwrap();
    let refusal = if !parent_ok {
        Some(3)
    } else if !first_ok {
        Some(4)
    } else if !last_ok {
        Some(3)
    } else {
        None
    };
    assert!(decision.as_ref().err().copied() == refusal);
    assert!((*parent.borrow(), *first.borrow(), *last.borrow()) == before);
    kani::cover!(!parent_ok && !first_ok, "parent refusal precedes child refusal");
    kani::cover!(parent_ok && !first_ok && !last_ok, "first child refusal precedes last");
    kani::cover!(parent_ok && first_ok && !last_ok, "last child refuses after two plans");
    if let Ok(plan) = decision {
        assert!(view(&parent).write().is_err());
        assert!(view(&first).write().is_err());
        assert!(view(&last).write().is_err());
        owners.commit(plan, 0, &CommitToken { chain: Transfers::ID }).unwrap();
        assert!(*parent.borrow() == (0, 1, 1));
        assert!(*first.borrow() == (0, 2, 255));
        assert!(*last.borrow() == (0, 3, 8));
        kani::cover!(parent_ok && first_ok && last_ok, "all three owners commit");
    }
    // A refusal of a later leaf also drops every earlier plan.
    assert!(view(&parent).write().is_ok());
    assert!(view(&first).write().is_ok());
    assert!(view(&last).write().is_ok());
}

#[kani::proof]
#[kani::unwind(6)]
fn redirected_plan() {
    // Identical bytes make a stale-value check insufficient to identify an owner.
    let initial = (5, 7, 0);
    let source = RefCell::new(initial);
    let neighbor = RefCell::new(initial);
    let reducer = pure::<Transfers, _, _, _>(view(&source), decide, apply);
    let wrapper = pure::<Transfers, _, _, _>(view(&neighbor), decide, apply);
    let tx = Tx { authorized: true, amount: 1 };
    let plan = reducer.prepare(&tx).unwrap().unwrap();
    wrapper.commit(plan, 0, &CommitToken { chain: Transfers::ID }).unwrap();
    assert!(
        *neighbor.borrow() == initial && *source.borrow() == (4, 7, 1),
        "NEGATIVE_CONTROL_RECHAIN_REDIRECT"
    );
}
