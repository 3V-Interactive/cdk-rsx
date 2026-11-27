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
        command: wire::CommandRef<'_>,
    ) -> cdk_rsx_reactor::Result<wire::DispatchResult>;
    fn accepts_peer(&self, peer: Principal) -> bool;
}
#[cfg(not(feature = "tripwire-workload"))]
use crate::wire::{FanoutMemo, Memo, RelayMemo};
fn command<'a>(
    workflow: &'a str,
    run: u64,
    job: u64,
    units: u64,
    topic: &'a [u8],
    created_at: u64,
    expires_at: u64,
    kind: wire::Kind,
    detail: Option<(u64, u64)>,
) -> CommandInput<'a> {
    CommandInput {
        workflow,
        run,
        job,
        units,
        topic,
        created_at,
        expires_at,
        kind,
        detail,
    }
}
/// The workflow's native fields remain typed until their one final encoding.
/// Local dispatch borrows stack magnitudes/memo and the immutable saved topic.
pub(crate) struct CommandInput<'a> {
    workflow: &'a str,
    run: u64,
    job: u64,
    units: u64,
    topic: &'a [u8],
    created_at: u64,
    expires_at: u64,
    kind: wire::Kind,
    detail: Option<(u64, u64)>,
}
impl CommandInput<'_> {
    fn encode_route(&self) -> cdk_rsx_reactor::Result<Vec<u8>> {
        #[cfg(feature = "tripwire-workload")]
        return flow::encode_message(self);
        #[cfg(not(feature = "tripwire-workload"))]
        self.with_ref(wire::reactor::encode_command)
    }

    fn with_ref<R>(&self, consume: impl FnOnce(wire::CommandRef<'_>) -> R) -> R {
        let run = wire::NatBytes::new(self.run);
        let job = wire::NatBytes::new(self.job);
        let units = wire::NatBytes::new(self.units);
        let command = |memo: &[u8]| {
            consume(wire::CommandRef {
                kind: self.kind,
                run: run.as_ref(),
                job: job.as_ref(),
                units: units.as_ref(),
                topic: self.topic,
                metadata: cdk_rsx_rechain::idempotency::MetadataRef {
                    memo: Some(memo),
                    created_at_time: Some(self.created_at),
                    expire_at: Some(self.expires_at),
                },
            })
        };
        #[cfg(feature = "tripwire-workload")]
        {
            crate::protocol::with_workflow_memo(
                self.workflow,
                self.run,
                self.job,
                self.kind,
                self.detail,
                command,
            )
            .expect("typed benchmark memo")
        }
        #[cfg(not(feature = "tripwire-workload"))]
        {
            let Self {
                workflow,
                run,
                job,
                kind,
                detail,
                ..
            } = *self;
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
            command(&memo)
        }
    }
}
impl serde::Serialize for CommandInput<'_> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.with_ref(|command| serde::Serialize::serialize(&command, serializer))
    }
}
#[cfg(feature = "tripwire-workload")]
impl crate::protocol::Encode for CommandInput<'_> {
    fn tripwire_encode(&self) -> cdk_rsx_reactor::Result<Vec<u8>> {
        self.with_ref(|command| crate::protocol::encode(&command))
    }
}
fn dispatch<S: Services>(
    services: &S,
    caller: Principal,
    now: u64,
    command: CommandInput<'_>,
) -> cdk_rsx_reactor::Result<wire::DispatchResult> {
    command.with_ref(|command| services.dispatch(caller, now, command))
}
fn saved_request(
    context: flow::ReactorContext,
    canister: Principal,
    caller: Principal,
    route: &str,
    args: cdk_rsx_reactor::Result<Vec<u8>>,
    expires_at: u64,
) -> flow::Request {
    flow::Request {
        canister,
        caller,
        route: route.into(),
        reader_version: context.reader_version,
        args: args.expect("typed request").into(),
        expires_at: Some(expires_at),
        transport: flow::Transport::Reactor,
        priority: context.priority,
    }
}
fn number(n: &Nat) -> u64 {
    n.try_to_u64().expect("benchmark counters fit u64")
}
fn dispatch_reply(
    bytes: &[u8],
) -> cdk_rsx_reactor::Result<(core::result::Result<u64, wire::DispatchError>, Principal)> {
    #[cfg(feature = "tripwire-workload")]
    {
        crate::protocol::dispatch_reply_numbers(bytes)
    }
    #[cfg(not(feature = "tripwire-workload"))]
    {
        let reply = wire::reactor::decode_dispatch_reply(bytes)
            .map_err(|_| cdk_rsx_reactor::Error::Codec("dispatch reply"))?;
        let caller = reply.caller();
        Ok((reply.value.map(|block| number(&block)), caller))
    }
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
        command: wire::CommandRef<'_>,
    ) -> cdk_rsx_reactor::Result<wire::DispatchResult> {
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
