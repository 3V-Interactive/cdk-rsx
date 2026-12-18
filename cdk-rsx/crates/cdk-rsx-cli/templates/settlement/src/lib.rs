//! Install this image twice, as an escrow desk and as its credit vault.
#![cfg_attr(not(target_family = "wasm"), allow(dead_code, unused_imports))]
#![feature(arbitrary_self_types_pointers)]

mod book;
mod root;
mod runtime;
mod workflows;

use cdk_rsx::{Principal, api, call::Call};
use cdk_rsx_takt::{Key, Known, Phase, Problem, Reply, Status};
use workflows::payout::{
    Operations, generated,
    memory::current::{Payment, Progress},
    rules,
};

#[cdk_rsx::update(guard = cdk_rsx::guards::controller)]
fn configure(peer: Principal, is_vault: bool, withhold_ack: bool, spender: Principal) -> bool {
    if peer == api::canister_self() {
        return false;
    }
    root::with(|app| {
        Ok(app
            .book()
            .configure(peer, is_vault, withhold_ack, spender)?)
    })
}

#[cdk_rsx::update(guard = cdk_rsx::guards::controller)]
fn submit(order: u64, amount: u64, expires: u64) -> bool {
    let now = api::time();
    root::with(|app| {
        let Some(payment) = app.book().payment(order, amount, expires, now)? else {
            return Ok(false);
        };
        // Budget zero queues work. No peer can observe a partially reserved order.
        let workflow = generated::Workflow::new(Operations(app.book()));
        let Ok(id) = app
            .payouts()
            .send(&workflow, Progress::Payment(payment), now, 0)?
        else {
            return Ok(false);
        };
        app.book().reserve(payment, id, now)?;
        Ok(true)
    })
}

#[cdk_rsx::update]
fn withdraw(amount: u64) -> bool {
    root::with(|app| Ok(app.book().withdraw(api::msg_caller(), amount)?))
}

#[cdk_rsx::update]
fn credit(order: u64, amount: u64, expires: u64) -> (u64, u64, u64) {
    root::with(|app| {
        Ok(app
            .book()
            .credit(api::msg_caller(), (order, amount, expires), api::time())?)
    })
}

#[cdk_rsx::update]
fn receipt() -> (u64, u64, u64) {
    root::read(|app| Ok(app.book().receipt(api::msg_caller())?))
}

#[cdk_rsx::dto]
pub enum Retry {
    Unsafe,
    Accepted,
    Unavailable,
}

#[cdk_rsx::update(guard = cdk_rsx::guards::controller)]
fn retry() -> Retry {
    root::with(|app| {
        let Some(id) = app.book().execution()? else {
            return Ok(Retry::Unavailable);
        };
        Ok(match app.payouts().retry_execution(id, api::time())? {
            Ok(()) => Retry::Accepted,
            Err(Problem::UnsafeRetry) => Retry::Unsafe,
            Err(_) => Retry::Unavailable,
        })
    })
}

fn blocked() -> Option<(Key, Payment)> {
    root::read(|app| {
        let Some(id) = app.book().execution()? else {
            return Ok(None);
        };
        let Some(snapshot) = app.payouts().snapshot(id)? else {
            return Ok(None);
        };
        Ok(snapshot.nodes.iter().find_map(|node| {
            if !matches!(node.phase, Phase::Blocked(_)) || !node.uncertain {
                return None;
            }
            let Progress::Payment(payment) = node.data;
            Some((node.operation_key?, payment))
        }))
    })
}

#[cdk_rsx::update(guard = cdk_rsx::guards::controller)]
async fn reconcile() -> bool {
    // Only owned values cross the await. A caller cannot supply the evidence.
    let Some((key, payment)) = blocked() else {
        return false;
    };
    let Ok(response) = Call::bounded_wait(payment.vault, "receipt").await else {
        return false;
    };
    let Ok(receipt) = response.wire::<rules::Receipt>() else {
        return false;
    };
    let Reply::Ok(confirmed) = rules::accept(&payment, (receipt,)) else {
        return false;
    };
    if blocked() != Some((key, payment)) {
        return false;
    }
    root::with(|app| {
        Ok(app
            .payouts()
            .resolve(key, Known::Ok(Progress::Payment(confirmed)), api::time())?
            .is_ok())
    })
}

#[cdk_rsx::dto]
pub struct Account {
    pub execution: Option<u64>,
    pub order: u64,
    pub amount: u64,
    pub expires: u64,
    pub withdrawn: u64,
    pub available: u64,
    pub held: u64,
    pub settled: u64,
    pub credited: u64,
    pub blocked: bool,
    pub attempts: u32,
    pub succeeded: bool,
}

#[cdk_rsx::query]
fn account() -> Account {
    root::read(|app| {
        let mut result = app.book().account()?;
        if let Some(id) = result.execution
            && let Some(snapshot) = app.payouts().snapshot(id)?
        {
            result.succeeded = matches!(snapshot.status, Status::Succeeded(_));
            for node in snapshot.nodes {
                if matches!(node.phase, Phase::Blocked(_)) && node.uncertain {
                    result.blocked = true;
                    result.attempts = node.attempt;
                }
            }
        }
        Ok(result)
    })
}
