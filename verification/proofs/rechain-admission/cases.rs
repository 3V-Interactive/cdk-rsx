fn load_action(v: &View, state: &Saved, i: u64, parent: u8, amount: u8) -> (Tx, bool) {
    let record = v.record(state, 7, i, SIZE).unwrap().unwrap();
    let action = Tx {
        amount: !record.payload[0],
        authorized: record.payload[1] == 1,
    };
    let correct = record.header == [3, 11, 13, 7, i as u8, 41 + i as u8, parent, 9]
        && record.size == SIZE
        && record.opening == [0; 32]
        && action.amount == amount
        && action.authorized;
    (action, correct)
}

#[kani::proof]
#[kani::unwind(6)]
fn two_dispatches() {
    let tag: u8 = kani::any();
    let start = (255, tag, 0);
    let account = RefCell::new(start);
    let replay = RefCell::new(start);
    let first = Tx {
        amount: 1 + kani::any::<u8>() % 127,
        authorized: true,
    };
    let second = Tx {
        amount: 1 + kani::any::<u8>() % 128,
        authorized: kani::any(),
    };
    let hook: bool = kani::any();
    let count_full: bool = kani::any();
    let bytes_full: bool = kani::any();
    let v = chain(
        true,
        2 * SIZE - u64::from(bytes_full),
        2 - u64::from(count_full),
        hook,
    );
    let seen = Cell::new(None);
    let first_out = send(&v, &account, &first, 41, &seen);
    let one = (255 - first.amount, tag, first.amount);
    assert!(
        matches!(first_out, Ok(Ok(0))) && seen.get() == Some((one, 0, 1, SIZE)),
        "listener sees committed owner and sequence zero before the next dispatch"
    );
    seen.set(None);
    let result = send(&v, &account, &second, 42, &seen).unwrap();
    let expected = if !second.authorized {
        Err(DispatchError::App(1))
    } else if hook {
        Err(DispatchError::Rechain(LibraryError::RecordTransformFailed(
            "denied",
        )))
    } else if count_full || bytes_full {
        Err(DispatchError::Rechain(LibraryError::StorageFull))
    } else {
        Ok(1)
    };
    let accepted = expected.is_ok();
    let total = if accepted {
        first.amount + second.amount
    } else {
        first.amount
    };
    let end = (255 - total, tag, total);
    let n = 1 + u64::from(accepted);
    let state = v.state.read().unwrap();
    let saved = &state.chains.0;
    let last = if accepted {
        second.amount
    } else {
        first.amount
    };
    assert!(
        result == expected,
        "typed refusal order and sequence for second dispatch"
    );
    assert!(
        *account.borrow() == end && *replay.borrow() == start && account.try_borrow_mut().is_ok(),
        "a later refusal preserves the prior balance transfer and releases the prepared loan"
    );
    assert!(
        seen.get() == accepted.then_some((end, 1, 2, SIZE * 2)),
        "the listener observes only accepted commits"
    );
    assert!(
        saved.next == n
            && saved.local_bytes == n * SIZE
            && saved.history.len() == n as usize
            && saved.phash.get() == Some([!last; 32])
            && saved.history.entries[1].is_some() == accepted,
        "a refusal preserves the history length, tip, next sequence and local byte charge"
    );
    assert!(
        v.record(saved, 7, 0, SIZE - 1).unwrap().is_none(),
        "the retained read budget includes the opening"
    );
    let (original, initial) = load_action(&v, saved, 0, 0, first.amount);
    let local = pure(view(&replay), decide, apply);
    dispatch(&original, &local).unwrap().unwrap();
    let intact = if accepted {
        let (next, intact) = load_action(&v, saved, 1, !first.amount, second.amount);
        dispatch(&next, &local).unwrap().unwrap();
        intact
    } else {
        true
    };
    assert!(
        initial && intact,
        "both retained records have the correct action, context, opening and policy"
    );
    assert!(
        *replay.borrow() == end,
        "replaying exactly the retained transformed actions matches live state"
    );
    kani::cover!(
        accepted && total == 255,
        "the second transfer exhausts the balance and fits both exact limits"
    );
    kani::cover!(
        !second.authorized && hook && count_full,
        "business refusal precedes hook and storage admission"
    );
    kani::cover!(
        second.authorized && hook,
        "transform refusal after an accepted transfer"
    );
    kani::cover!(
        second.authorized && !hook && count_full && !bytes_full,
        "record limit alone refuses the second transfer"
    );
    kani::cover!(
        second.authorized && !hook && !count_full && bytes_full,
        "one byte below capacity refuses the second transfer"
    );
}

#[kani::proof]
#[kani::unwind(6)]
fn disabled() {
    let v = chain(false, 0, 0, true);
    let start = (17, 7, 0);
    let owner = RefCell::new(start);
    let next: u64 = kani::any();
    v.state.write().unwrap().chains.0.next = next;
    let seen = Cell::new(None);
    let tx = Tx {
        authorized: true,
        amount: 5,
    };
    let outcome = send(&v, &owner, &tx, 41, &seen);
    let state = v.state.read().unwrap();
    let saved = &state.chains.0;
    let legal = next != u64::MAX;
    let end = if legal { (12, 7, 5) } else { start };
    let seq = next.saturating_add(1);
    let right_result = if legal {
        matches!(outcome, Ok(Ok(i)) if i == next)
    } else {
        matches!(outcome, Err(Error::Overflow))
    };
    assert!(
        right_result
            && saved.next == seq
            && *owner.borrow() == end
            && seen.get() == legal.then_some((end, next, seq, 0)),
        "disabled history still advances the sequence on commit and refuses overflow"
    );
    assert!(
        saved.history.len() == 0
            && saved.local_bytes == 0
            && saved.phash.get().is_none()
            && owner.try_borrow_mut().is_ok(),
        "disabled history has no retained record charge or loan"
    );
    kani::cover!(
        next == u64::MAX - 1 && legal,
        "last representable sequence advance with disabled history"
    );
    kani::cover!(
        next == u64::MAX && !legal,
        "sequence exhaustion leaves owner and listener untouched"
    );
}

#[kani::proof]
#[kani::unwind(6)]
fn boundary() {
    let mut v = chain(true, SIZE - u64::from(kani::any::<bool>()), 1, false);
    let small: bool = kani::any();
    if small {
        v.runtime.chains[7]
            .as_mut()
            .unwrap()
            .limits
            .max_payload_bytes = 1;
    }
    let fits = v.runtime.chains[7].as_ref().unwrap().limits.max_local_bytes == SIZE;
    let tx = Tx {
        amount: 7,
        authorized: true,
    };
    let owner = RefCell::new((8, 29, 1));
    let seen = Cell::new(None);
    let result = send(&v, &owner, &tx, 41, &seen).unwrap();
    let saved = v.state.read().unwrap().chains.0;
    let outcome = if small {
        Err(DispatchError::Rechain(LibraryError::TransactionTooLarge {
            actual_bytes: 2,
            max_bytes: 1,
        }))
    } else if !fits {
        Err(DispatchError::Rechain(LibraryError::StorageFull))
    } else {
        Ok(0)
    };
    let good = if outcome.is_ok() {
        saved.next == 1
            && saved.history.len() == 1
            && saved.local_bytes == SIZE
            && saved.history.get(0).is_some_and(|b| b.payload == [!7u8, 1])
            && *owner.borrow() == (1, 29, 8)
            && seen.get() == Some(((1, 29, 8), 0, 1, SIZE))
    } else {
        saved.next == 0
            && saved.history.len() == 0
            && saved.local_bytes == 0
            && saved.phash.get().is_none()
            && *owner.borrow() == (8, 29, 1)
            && seen.get().is_none()
    };
    kani::cover!(
        small && !fits,
        "payload refusal takes precedence over byte capacity"
    );
    kani::cover!(!small && fits, "both exact admission boundaries reached");
    kani::cover!(!small && !fits, "insufficient local bytes reached");
    assert!(
        result == outcome && good && owner.try_borrow_mut().is_ok(),
        "only an admitted transformed action may advance its owner and history together"
    );
}
