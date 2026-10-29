//! Seven original JSON workflows. Every instance has separate typed heap execution state.
pub mod child;
pub mod fanout;
pub mod local;
pub mod parallel;
pub mod relay;
pub mod scheduled;
pub mod sequence;
use crate::wire;
use cdk_rsx::Principal;
use cdk_rsx::wire::Nat;
use cdk_rsx_takt as flow;
/// Owned admission data; each workflow admits an immutable typed payload.
#[derive(Clone)]
pub struct Seed {
    pub caller: Principal,
    pub run: u64,
    pub job: u64,
    pub left: Principal,
    pub right: Principal,
    pub child: Principal,
    pub units: u64,
    pub wake_at: u64,
    pub created_at: u64,
    pub expires_at: u64,
    pub topic: Vec<u8>,
}
/// Application services shared through ordinary references.
pub trait Services {
    type Coordinator<'a>: flow::coordination::Coordination
    where
        Self: 'a;
    fn coordinator(&self) -> Self::Coordinator<'_>;
    fn reactor(&self) -> flow::ReactorContext;
    fn dispatch(
        &self,
        caller: Principal,
        now: u64,
        command: wire::Command,
    ) -> cdk_rsx_common::Result<wire::DispatchResult>;
    fn accepts_peer(&self, peer: Principal) -> bool;
}
use crate::wire::{FanoutMemo, Memo, RelayMemo};
fn command(
    workflow: &str,
    run: u64,
    job: u64,
    units: u64,
    topic: &[u8],
    created_at: u64,
    expires_at: u64,
    kind: wire::Kind,
    detail: Option<(u64, u64)>,
) -> wire::Command {
    let memo = match workflow {
        "fanout" => {
            let (observations, observed_total) = detail.unwrap();
            flow::encode_message(&FanoutMemo {
                workflow: "fanout".into(),
                run: run.into(),
                job: job.into(),
                slot: 12u64.into(),
                observations: observations.into(),
                observed_total: observed_total.into(),
            })
        }
        "relay" => flow::encode_message(&RelayMemo {
            workflow: "relay".into(),
            run: run.into(),
            job: job.into(),
            hop: detail.unwrap().0.into(),
        }),
        _ => flow::encode_message(&Memo {
            workflow: workflow.into(),
            run: run.into(),
            job: job.into(),
            kind,
        }),
    }
    .expect("typed benchmark memo");
    wire::Command {
        kind,
        run: run.into(),
        job: job.into(),
        units: units.into(),
        topic: topic.to_vec(),
        metadata: wire::Metadata {
            memo: Some(memo),
            created_at_time: Some(created_at),
            expire_at: Some(expires_at),
        },
    }
}
fn saved_request<T: flow::coordination::MessageEncode>(
    context: flow::ReactorContext,
    canister: Principal,
    caller: Principal,
    route: &str,
    args: &T,
    expires_at: u64,
) -> flow::Request {
    flow::Request {
        canister,
        caller,
        route: route.into(),
        reader_version: context.reader_version,
        args: flow::encode_message(args).expect("typed request").into(),
        expires_at: Some(expires_at),
        transport: flow::Transport::Reactor,
        priority: context.priority,
    }
}
fn number(n: &Nat) -> u64 {
    n.try_to_u64().expect("benchmark counters fit u64")
}
fn is_unavailable(error: &wire::DispatchError) -> bool {
    matches!(
        error,
        wire::DispatchError::App(wire::BusinessError::Unavailable)
    )
}
fn is_too_old(error: &wire::DispatchError) -> bool {
    matches!(
        error,
        wire::DispatchError::App(wire::BusinessError::Transaction(
            wire::TransactionError::TooOld
        ))
    )
}

impl<T: Services + ?Sized> Services for &T {
    type Coordinator<'a>
        = T::Coordinator<'a>
    where
        Self: 'a;
    fn coordinator(&self) -> Self::Coordinator<'_> {
        (**self).coordinator()
    }
    fn reactor(&self) -> flow::ReactorContext {
        (**self).reactor()
    }
    fn dispatch(
        &self,
        caller: Principal,
        now: u64,
        command: wire::Command,
    ) -> cdk_rsx_common::Result<wire::DispatchResult> {
        (**self).dispatch(caller, now, command)
    }
    fn accepts_peer(&self, peer: Principal) -> bool {
        (**self).accepts_peer(peer)
    }
}

fn bounded_topic(topic: Vec<u8>) -> cdk_rsx_collections::nyxus::Vec<u8> {
    assert!(topic.len() <= 256, "bounded benchmark topic");
    cdk_rsx_collections::nyxus::Vec::from_transient(topic)
}

#[cfg(test)]
mod tests;

fn child_topic(canister: Principal, key: flow::coordination::EventAddress) -> Vec<u8> {
    #[cfg(feature = "tripwire-workload")]
    {
        crate::protocol::child_topic(canister, key).expect("typed child topic")
    }
    #[cfg(not(feature = "tripwire-workload"))]
    {
        #[derive(serde::Serialize)]
        struct Topic {
            canister: Principal,
            key: flow::coordination::EventAddress,
        }
        flow::encode_message(&Topic { canister, key }).expect("typed child topic")
    }
}
