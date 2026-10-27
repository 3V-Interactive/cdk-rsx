#![allow(non_snake_case)]
use super::{generated, memory::current as M};
use crate::{
    wire,
    workflows::{self as shared, Seed, Services},
};
use cdk_rsx::Principal;
use cdk_rsx_takt as flow;
pub struct Operations<S: Services> {
    services: S,
}
impl<S: Services> Operations<S> {
    pub fn new(services: S) -> Self {
        Self { services }
    }
    fn local(
        &self,
        context: &flow::Context,
        r: &M::Request,
        kind: wire::Kind,
    ) -> flow::Known<M::Request, M::Error> {
        match self
            .services
            .dispatch(r.caller, context.now, command(r, kind))
            .expect("business storage failure")
        {
            Ok(block) => {
                let mut r = r.clone();
                assert!(r.blocks.len() < 32, "bounded graph block references");
                r.blocks.push(shared::number(&block));
                flow::Known::Ok(r)
            }
            Err(e) => flow::Known::Err(classify(&e)),
        }
    }
}
impl From<Seed> for M::Request {
    fn from(s: Seed) -> Self {
        Self {
            caller: s.caller,
            run: s.run,
            job: s.job,
            left: s.left,
            right: s.right,
            child: s.child,
            units: s.units,
            wake_at: s.wake_at,
            created_at: s.created_at,
            expires_at: s.expires_at,
            topic: shared::bounded_topic(s.topic),
            blocks: Default::default(),
        }
    }
}
fn command(r: &M::Request, kind: wire::Kind) -> wire::Command {
    shared::command(
        "child",
        r.run,
        r.job,
        r.units,
        r.topic.as_slice(),
        r.created_at,
        r.expires_at,
        kind,
        None,
    )
}
fn classify(error: &wire::DispatchError) -> M::Error {
    if shared::is_unavailable(error) {
        M::Error::Unavailable
    } else {
        M::Error::Rejected
    }
}
impl<S: Services> generated::Bindings for Operations<S> {
    fn close(
        &self,
        context: &flow::Context,
        value: &M::Request,
    ) -> flow::Known<M::Request, M::Error> {
        self.local(context, value, wire::Kind::Close)
    }
    type ReactorCoordinator<'a>
        = S::Coordinator<'a>
    where
        Self: 'a;
    fn coordinator(&self) -> Self::ReactorCoordinator<'_> {
        self.services.coordinator()
    }
    fn prepare(
        &self,
        context: &flow::Context,
        value: &M::Request,
    ) -> flow::Known<M::Request, M::Error> {
        #[derive(serde::Serialize)]
        struct Topic {
            canister: Principal,
            key: flow::coordination::EventAddress,
        }
        let mut r = value.clone();
        r.topic = shared::bounded_topic(
            flow::encode_message(&Topic {
                canister: self.services.reactor().caller,
                key: context.key.into(),
            })
            .expect("typed child topic"),
        );
        assert!(r.topic.len() <= 256, "bounded child topic");
        flow::Known::Ok(r)
    }
    fn schedule(&self) -> flow::coordination::Child<'_, M::Request, M::Error> {
        flow::coordination::Child {
            request: Box::new(|r| {
                let child = super::super::scheduled::memory::current::Request {
                    caller: r.caller,
                    run: r.run,
                    job: r.job,
                    left: r.left,
                    right: r.right,
                    child: r.child,
                    units: r.units,
                    wake_at: r.wake_at,
                    created_at: r.created_at,
                    expires_at: r.expires_at,
                    topic: r.topic.clone(),
                    blocks: Default::default(),
                };
                super::super::scheduled::generated::client::CLIENT
                    .plan(
                        r.child,
                        r.caller,
                        &child,
                        super::rules::topic(r),
                        cdk_rsx_reactor::WorkPriority::Interactive,
                    )
                    .expect("typed child plan")
            }),
            error: Box::new(|_| M::Error::Transport),
        }
    }
}
