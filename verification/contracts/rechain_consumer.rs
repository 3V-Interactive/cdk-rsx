//! A public-API dispatch through a recorded Store transition and a replay owner.
use cdk_rsx::Principal;
use cdk_rsx_rechain::{
    Chain, ChainConfig, DispatchError, Limits, Runtime,
    idempotency::{
        self, Error, Idempotency, Identify, MetadataRef, ReplayError, Request, WINDOW_NANOS,
    },
    memory,
    reducer::recorded,
};
use cdk_rsx_store::{Store, binding::Memory, reducer::pure};

cdk_rsx_store::module_memory! {
    owner = crate, data = u64, dependencies = [];
    struct Root;
    struct Children { history: memory::Memory, replay: idempotency::memory::Memory }
}

#[derive(serde::Serialize)]
struct Debit {
    amount: u8,
    now: u64,
}

impl Identify for Debit {
    fn request(&self) -> Request<'_> {
        Request {
            caller: Principal::anonymous(),
            now: self.now,
            metadata: Some(MetadataRef {
                created_at_time: Some(10),
                expire_at: Some(20),
                memo: None,
            }),
            identity: std::slice::from_ref(&self.amount),
        }
    }
}

struct Payments;
impl Chain for Payments {
    const ID: u8 = 0;
    type Action = Debit;
}

#[test]
fn replay_expiry_and_refusal_preserve_balance_and_history() {
    let configs = [ChainConfig::of::<Payments>(
        "pay",
        "debit",
        Limits::default(),
    )];
    let actor = Store::default()
        .install(&KEY, |s| {
            let root = s.create(&KEY, 5)?;
            let children = root.reference().children(s, &KEY)?;
            children
                .history
                .attach(s, memory::new(s, &configs).unwrap())?;
            children
                .replay
                .attach(s, idempotency::memory::new(s, 0, 2).unwrap())?;
            Ok(root)
        })
        .unwrap();
    let balance = Memory::bind(actor.root(), &KEY);
    let (history, replay) = actor
        .read(|s, root| {
            let children = root.children(s, &KEY)?;
            Ok((
                Runtime::bind(s, children.history.reference(s)?.unwrap(), &configs).unwrap(),
                Idempotency::bind(s, children.replay.reference(s)?.unwrap(), 0, 2).unwrap(),
            ))
        })
        .unwrap();
    let mut listeners = 0;
    let denied = |error| Err(DispatchError::App(ReplayError::Idempotency(error)));
    for (amount, now, result, count) in [
        (6, 10, Err(DispatchError::App(ReplayError::App(()))), 0),
        (3, 10, Ok(0), 1),
        (3, 19, denied(Error::DuplicateOf(0)), 1),
        (3, 20, denied(Error::DuplicateOf(0)), 1),
        (
            2,
            20,
            denied(Error::TransactionExpired { ledger_time: 20 }),
            1,
        ),
        (3, 10 + WINDOW_NANOS, denied(Error::TooOld), 1),
    ] {
        actor
            .with(|s, _| {
                let tree = pure(
                    balance.view(s),
                    |v: &u64, a: &Debit| v.checked_sub(u64::from(a.amount)).ok_or(()),
                    |v: &mut u64, next| *v = next,
                );
                let reducers = replay.view(s).with(recorded::<Payments, _>(tree));
                let chain = history.view(s);
                let got = chain
                    .dispatch::<Payments, _>(&Debit { amount, now }, &reducers, now, |_, _| {
                        listeners += 1;
                        Ok(())
                    })
                    .unwrap();
                assert_eq!(got, result);
                assert_eq!(listeners, count);
                assert_eq!(chain.stats(0).unwrap().unwrap().next_index, count);
                assert_eq!(replay.view(s).retained_count().unwrap(), count);
                assert_eq!(*balance.view(s).read()?, 5 - count * 3);
                Ok(())
            })
            .unwrap();
    }
}
