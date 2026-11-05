#[kani::proof]
#[kani::unwind(20)]
fn actual_update_finishes_after_normal_and_returned_error() {
    let original: [u8; 16] = kani::any();
    let initial = original[3];
    let value: u8 = kani::any();
    let fail: bool = kani::any();
    let mut storage = TraceStorage { bytes: original, events: Cell::new(0) };
    let returned = using(&mut storage, || {
        with_storage(|s| s.write(crate::storage::fixture_block(), 3, &[value]))?;
        if fail { Err(Error::Bounds) } else { Ok(17usize) }
    });
    assert!(outcome(returned, fail, 17));
    // Begin(write), operation, finish; there is no discard on either return.
    assert!(storage.events.get() == 0x123);
    let query: u8 = kani::any();
    kani::assume(query < 16);
    assert!(storage.bytes[query as usize] == if query == 3 { value } else { original[query as usize] });
    assert!(EPOCH.get() == 0 && LOANS.get() == 0);
    assert!(ACTIVE.with(|slot| slot.borrow().is_none()));
    kani::cover!(fail && value != initial && query == 3,
                 "ordinary Err finalizes after a real byte effect");
    kani::cover!(!fail && value != initial && query == 15,
                 "normal completion frames an untouched neighbor");
}

#[kani::proof]
#[kani::unwind(20)]
fn actual_query_discards_and_cannot_obtain_mutable_storage() {
    let original: [u8; 16] = kani::any();
    let initial = original[3];
    let fail: bool = kani::any();
    let storage = TraceStorage { bytes: original, events: Cell::new(0) };
    let called = Cell::new(false);
    let returned = using_read(&storage, || {
        let denied = with_storage(|_| { called.set(true); Ok(()) });
        assert!(matches!(denied, Err(Error::InvalidInput(_))));
        let mut got = [0; 1];
        with_storage_read(|s| s.read(crate::storage::fixture_block(), 3, &mut got))?;
        assert!(got[0] == initial);
        if fail { Err(Error::Bounds) } else { Ok(23usize) }
    });
    assert!(outcome(returned, fail, 23));
    assert!(!called.get());
    // Begin(read), read, discard. In particular frame_finish was never called.
    assert!(storage.events.get() == 0x645);
    let query: u8 = kani::any();
    kani::assume(query < 16);
    assert!(storage.bytes[query as usize] == original[query as usize]);
    assert!(EPOCH.get() == 0 && LOANS.get() == 0);
    assert!(ACTIVE.with(|slot| slot.borrow().is_none()));
    kani::cover!(fail && initial == 0x37, "query Err still discards without a write or finish");
    kani::cover!(!fail && initial == 0xa5, "normal query discards without a write or finish");
}

#[kani::proof]
#[kani::unwind(20)]
fn actual_constructed_loan_ends_before_finalization_and_next_epoch() {
    let mut storage = TraceStorage::new(0);
    let first = using(&mut storage, || {
        let guard = ContextLoan::new()?;
        let epoch = guard.context_id();
        assert!(epoch != 0 && epoch == context_id()?);
        assert!(LOANS.get() == 1 && check_no_loans().is_err());
        assert!(guard.check().is_ok());
        drop(guard);
        assert!(LOANS.get() == 0 && check_no_loans().is_ok());
        Ok(epoch)
    }).unwrap();
    using(&mut storage, || {
        let guard = ContextLoan::new()?;
        assert!(guard.context_id() != first && guard.check().is_ok());
        drop(guard);
        Ok(())
    }).unwrap();
    assert!(storage.events.get() == 0x1313 && EPOCH.get() == 0 && LOANS.get() == 0);
    kani::cover!(first == 1, "two actual context entries construct different live guard epochs");
}

#[kani::proof]
#[kani::unwind(20)]
fn actual_epoch_check_and_drop_have_exact_conditional_scalar_effect() {
    // Method-local predecessor state, not a constructor of an active provider,
    // a stale owning guard or a physical pin. A matching live guard requires a
    // positive counter. The reachable normal constructor is checked above.
    let current: u64 = kani::any();
    let issued: u64 = kani::any();
    let count: usize = kani::any();
    kani::assume(issued != 0 && (current != issued || count > 0));
    EPOCH.set(current);
    LOANS.set(count);
    let guard = ContextLoan { epoch: issued, _local: core::marker::PhantomData };
    assert!(guard.check().is_ok() == (current == issued));
    drop(guard);
    assert!(LOANS.get() == if current == issued { count - 1 } else { count });
    assert!(EPOCH.get() == current);
    kani::cover!(current == 2 && issued == 1 && count == 1,
                 "stale guard check rejects and Drop preserves the later frame counter");
    kani::cover!(current == issued && current == u64::MAX && count == 1,
                 "largest matching epoch drops exactly one scalar loan");
    EPOCH.set(0);
    LOANS.set(0);
}
