//! A second, independent chain binds the caller and original transfer to its replay index.
pub mod memory;

use cdk_rsx::Principal;
use cdk_rsx_rechain::{
    Chain,
    idempotency::{self, Error, Identify, MetadataRef, Request},
};
#[cfg(target_family = "wasm")]
use cdk_rsx_rechain::{DispatchError, idempotency::ReplayError, reducer::recorded};
use cdk_rsx_store::{Access, Detached, Result, Scope};
use memory::current as Mem;

pub(crate) struct Payments;
impl Chain for Payments {
    const ID: u8 = 1;
    type Action = Submission;
}

#[cdk_rsx::dto]
pub(crate) struct Transfer {
    amount: u64,
    created: Option<u64>,
    expires: u64,
}

// The amount is the only business field. Receiver time and the test fault
// are outside the saved action and the duplicate identity.
#[derive(cdk_rsx::serde::Serialize)]
#[serde(crate = "cdk_rsx::serde")]
pub(crate) struct Submission {
    caller: Principal,
    transfer: Transfer,
    #[serde(skip)]
    identity: [u8; 8],
    #[serde(skip)]
    now: u64,
}

impl Identify for Submission {
    fn request(&self) -> Request<'_> {
        Request {
            caller: self.caller,
            now: self.now,
            metadata: Some(MetadataRef {
                memo: None,
                created_at_time: self.transfer.created,
                expire_at: Some(self.transfer.expires),
            }),
            identity: &self.identity,
        }
    }
}

#[cdk_rsx::service(memory = Mem, view = View)]
pub(crate) struct Credits {
    replay: std::rc::Rc<idempotency::Idempotency>,
}

pub(crate) fn create<'s>(scope: &Scope<'s>) -> Result<Detached<'s, Mem::Memory>> {
    scope.create(&Mem::KEY, 0)
}

impl<'a, A: Access> View<'a, A> {
    fn replay(&self) -> idempotency::View<'a, A> {
        self.service.replay.view(self.access())
    }

    fn balance(&self) -> Result<u64> {
        Ok(*self.memory.read()?)
    }
}

#[cdk_rsx::query]
fn credit_stats() -> (u64, u64, u64) {
    crate::root::read(|app| {
        let records = app
            .history()
            .stats(Payments::ID)
            .unwrap()
            .unwrap()
            .local_records;
        Ok((
            app.credits().balance()?,
            records,
            app.credits().replay().retained_count().unwrap(),
        ))
    })
}

// Test harness controls the receiver's clock independently of the original transfer.
#[cdk_rsx::update]
fn submit(transfer: Transfer, now: u64, fail_listener: bool) -> core::result::Result<u64, Error> {
    let submission = Submission {
        caller: cdk_rsx::api::msg_caller(),
        identity: transfer.amount.to_le_bytes(),
        transfer,
        now,
    };
    crate::root::with(|app| {
        let credit = cdk_rsx_store::reducer::pure(
            app.credits().memory,
            |balance, action: &Submission| balance.checked_add(action.transfer.amount).ok_or(()),
            |balance, next| *balance = next,
        );
        let reducer = app.credits().replay().with(recorded::<Payments, _>(credit));
        let result = app
            .history()
            .dispatch::<Payments, _>(&submission, &reducer, now, |_, _| {
                if fail_listener {
                    cdk_rsx::trap("trap after receipt and balance commit");
                }
                Ok(())
            })
            .expect("submit");
        Ok(match result {
            Ok(id) => Ok(id),
            Err(DispatchError::App(ReplayError::Idempotency(error))) => Err(error),
            Err(_) => cdk_rsx::trap("unexpected transfer rejection"),
        })
    })
}
