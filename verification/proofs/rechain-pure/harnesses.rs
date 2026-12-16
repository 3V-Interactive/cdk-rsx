#[kani::proof]
#[kani::unwind(6)]
fn bound_transfer() {
    let old: Row = kani::any();
    let other: Row = kani::any();
    let source = RefCell::new(old);
    let neighbor = RefCell::new(other);
    let tx = Tx { authorized: kani::any(), amount: kani::any() };
    let reducer = pure::<Transfers, _, _, _>(view(&source), select, reduce);
    if kani::any::<bool>() {
        // A selection refusal must win even when no snapshot could be read.
        let writer = view(&source).write().unwrap();
        let busy = reducer.prepare(&tx);
        assert!(matches!(busy, Ok(Err(1))) == !tx.authorized);
        assert!(matches!(busy, Err(Error::Borrowed)) == tx.authorized);
        assert!(*writer == old);
        kani::cover!(!tx.authorized, "selection refused despite busy owner");
        kani::cover!(tx.authorized, "snapshot blocked by writer");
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
    kani::cover!(refusal == Some(1), "selection refused");
    kani::cover!(refusal == Some(2), "zero transfer refused");
    kani::cover!(refusal == Some(3), "insufficient debit refused");
    kani::cover!(refusal == Some(4), "credit overflow refused");
    let Ok(plan) = decision else {
        assert!(view(&source).write().is_ok());
        return;
    };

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

    // A wrapper of the same type may receive this plan but must not redirect it.
    let wrapper = pure::<Transfers, _, _, _>(view(&neighbor), select, reduce);
    let held = kani::any::<bool>().then(|| view(&source).read().unwrap());
    let chain: u8 = kani::any();
    let result = wrapper.commit(plan, 0, &CommitToken { chain });
    let accepted = chain == Transfers::ID && held.is_none();
    assert!(result.is_ok() == accepted);
    assert!(*neighbor.borrow() == other);
    let next = *source.borrow();
    if accepted {
        assert!(u16::from(next.0) + amount == u16::from(old.0));
        assert!(u16::from(next.2) == credit && next.1 == old.1);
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
fn redirected_plan() {
    // Identical bytes make a stale-value check insufficient to identify an owner.
    let initial = (5, 7, 0);
    let source = RefCell::new(initial);
    let neighbor = RefCell::new(initial);
    let reducer = pure::<Transfers, _, _, _>(view(&source), select, reduce);
    let wrapper = pure::<Transfers, _, _, _>(view(&neighbor), select, reduce);
    let tx = Tx { authorized: true, amount: 1 };
    let plan = reducer.prepare(&tx).unwrap().unwrap();
    wrapper.commit(plan, 0, &CommitToken { chain: Transfers::ID }).unwrap();
    assert!(
        *neighbor.borrow() == initial && *source.borrow() == (4, 7, 1),
        "NEGATIVE_CONTROL_RECHAIN_REDIRECT"
    );
}
