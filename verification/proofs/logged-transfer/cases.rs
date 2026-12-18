use crate::{
    Account, KEY, Refusal, TypedOwner, bind, binding::Memory, credit, debit, directory, install,
    reducer, scope,
};

struct Transfers;

impl Chain for Transfers {
    type Action = u64;
    const ID: u8 = 7;
    const CONTRACT: RecordContract = RecordContract {
        commitment: CommitmentMode::Public,
        schema: 5,
    };

    fn record(
        amount: &u64,
        _: &RecordContext,
        hook_data: &[u8],
    ) -> core::result::Result<RecordedPayload, String> {
        if hook_data[0] != 0 {
            return Err("denied");
        }
        Ok(RecordedPayload {
            bytes: amount.to_le_bytes(),
            read_policy: [9],
        })
    }
}

// Replay only the recorded action through the same pure callbacks on
// local copies of the original accounts. No thunk or new history entry.
fn replay(
    mut x: Account,
    mut y: Account,
    payload: [u8; 8],
) -> core::result::Result<(Account, Account), Refusal> {
    let q = u64::from_le_bytes(payload);
    let source = debit(&x, &q)?;
    let destination = credit(&y, &q)?;
    install(&mut x, source);
    install(&mut y, destination);
    Ok((x, y))
}

#[kani::proof]
#[kani::unwind(4)]
fn transfer_commit() {
    let x = Account {
        balance: kani::any(),
        tag: kani::any(),
    };
    let y = Account {
        balance: kani::any(),
        tag: kani::any(),
    };
    let amount: u64 = kani::any();
    let deny: bool = kani::any();
    let short: bool = kani::any();
    let chain = chain(true, SIZE - u64::from(short), 1, deny);
    let left = TypedOwner::new(x);
    let right = TypedOwner::new(y);
    let (store, a, b) = directory(&left, &right);
    let from = Memory::bind(bind(&store, &left, a), &KEY);
    let to = Memory::bind(bind(&store, &right, b), &KEY);
    let mut seen = None;
    let outcome = {
        let cx = scope::Context::fixture_new(&store, false);
        let access = cx.fixture_scope();
        let source = reducer::pure(from.view(&access), debit, install);
        let destination = reducer::pure(to.view(&access), credit, install);
        let tree = recorded::<Transfers, _>((source, (destination,)));
        let reply = chain.dispatch::<Transfers, _>(&amount, &tree, 41, |action, block| {
            let state = chain.state.read()?;
            let saved = &state.chains.0;
            seen = Some((*action, block, saved.next, saved.history.len()));
            Ok(())
        });
        assert!(
            cx.completion().is_ok(),
            "dispatch closes the original Store loans"
        );
        reply.unwrap()
    };
    let (after_x, after_y) = {
        let cx = scope::Context::fixture_new(&store, true);
        let access = cx.fixture_read_scope();
        let source = *from.view(&access).read().unwrap();
        let destination = *to.view(&access).read().unwrap();
        assert!(
            cx.completion().is_ok(),
            "fresh query releases both Store loans"
        );
        (source, destination)
    };
    // These are the supplied initialized allocations. Every guard and both
    // contexts have ended. A shared observation is valid while each owner lives.
    let original_x = unsafe { *(*left.pointer).data.borrow() };
    let original_y = unsafe { *(*right.pointer).data.borrow() };
    assert!(
        (after_x, after_y) == (original_x, original_y),
        "fresh Store views match the original typed cells"
    );

    let q = u128::from(amount);
    let credit = u128::from(y.balance) + q;
    let expected = if q == 0 {
        Err(DispatchError::App(Refusal::Zero))
    } else if q > u128::from(x.balance) {
        Err(DispatchError::App(Refusal::Insufficient))
    } else if credit > u128::from(u64::MAX) {
        Err(DispatchError::App(Refusal::Overflow))
    } else if deny {
        Err(DispatchError::Rechain(LibraryError::RecordTransformFailed(
            "denied",
        )))
    } else if short {
        Err(DispatchError::Rechain(LibraryError::StorageFull))
    } else {
        Ok(0)
    };
    assert!(
        outcome == expected,
        "business and recording refusals have exact precedence"
    );
    let accepted = expected.is_ok();
    assert!(
        seen == accepted.then_some((amount, 0, 1, 1)),
        "only a committed transfer reaches the listener with its amount, block and advanced history"
    );
    let copied = chain.state.read().unwrap().chains.0;
    let saved = &copied;
    let changed_together = if accepted {
        let record = saved.history.entries[0].unwrap();
        let replayed = replay(x, y, record.payload);
        after_x.tag == x.tag
            && after_y.tag == y.tag
            && u128::from(after_x.balance) + q == u128::from(x.balance)
            && u128::from(after_y.balance) == credit
            && saved.next == 1
            && saved.local_bytes == SIZE
            && saved.history.len() == 1
            && saved.phash.get() == Some([amount as u8; 32])
            && record.header == [3, 11, 13, 7, 0, 41, 0, 9]
            && record.opening == [0; 32]
            && record.payload == amount.to_le_bytes()
            && replayed == Ok((after_x, after_y))
    } else {
        (after_x, after_y) == (x, y)
            && saved.next == 0
            && saved.local_bytes == 0
            && saved.history.len() == 0
            && saved.history.entries[0].is_none()
            && saved.phash.get().is_none()
    };
    kani::cover!(
        accepted && amount == u64::MAX,
        "an exact fit records all eight bytes of a maximum transfer"
    );
    kani::cover!(
        accepted && amount > 255 && x.balance > amount && x.tag != y.tag,
        "a partial transfer spans multiple payload bytes"
    );
    kani::cover!(
        matches!(outcome, Err(DispatchError::App(Refusal::Zero))) && deny && short,
        "zero refuses before the record hook and byte limit"
    );
    kani::cover!(
        matches!(outcome, Err(DispatchError::App(Refusal::Insufficient)))
            && credit > u128::from(u64::MAX),
        "debit refuses before an overflowing credit"
    );
    kani::cover!(
        matches!(outcome, Err(DispatchError::App(Refusal::Overflow))),
        "credit refuses after a legal debit"
    );
    kani::cover!(
        matches!(
            outcome,
            Err(DispatchError::Rechain(LibraryError::RecordTransformFailed(
                _
            )))
        ) && short,
        "record hook refuses a prepared tree before capacity"
    );
    kani::cover!(
        matches!(
            outcome,
            Err(DispatchError::Rechain(LibraryError::StorageFull))
        ),
        "one missing byte refuses the prepared tree"
    );
    assert!(
        changed_together && saved.first == 0 && saved.history.entries[1].is_none(),
        "the exact record and both typed owners agree with the transfer and its replay"
    );
}
