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
        "sequence",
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
    fn deliver(
        &self,
        context: &flow::Context,
        value: &M::Request,
    ) -> flow::Known<M::Request, M::Error> {
        self.local(context, value, wire::Kind::Deliver)
    }
    fn audit(
        &self,
        context: &flow::Context,
        value: &M::Request,
    ) -> flow::Known<M::Request, M::Error> {
        self.local(context, value, wire::Kind::Audit)
    }
    type OperationReserveRemote<'a>
        = Remote<'a, S>
    where
        Self: 'a;
    fn reserveRemote(&self) -> Remote<'_, S> {
        Remote {
            services: &self.services,
            kind: wire::Kind::Reserve,
            destination: |r| r.left,
            priority: flow::Priority::Interactive,
        }
    }
    type OperationCloseRemote<'a>
        = Remote<'a, S>
    where
        Self: 'a;
    fn closeRemote(&self) -> Remote<'_, S> {
        Remote {
            services: &self.services,
            kind: wire::Kind::Close,
            destination: |r| r.right,
            priority: flow::Priority::Interactive,
        }
    }
}
pub struct Remote<'a, S: Services> {
    services: &'a S,
    kind: wire::Kind,
    destination: fn(&M::Request) -> Principal,
    priority: flow::Priority,
}
impl<S: Services> flow::RemoteOperation<M::Progress, M::Error> for Remote<'_, S> {
    const SAFETY: flow::Safety = flow::Safety::Idempotent;
    type Input = M::Request;
    type Output = M::Request;
    fn input(&self) -> flow::Port<M::Progress, M::Request> {
        generated::ports::request()
    }
    fn output(&self) -> flow::Port<M::Progress, M::Request> {
        generated::ports::request()
    }
    fn prepare(
        &self,
        _: &flow::Context,
        r: &M::Request,
    ) -> flow::RemotePreparation<M::Request, M::Error> {
        let mut context = self.services.reactor();
        context.priority = self.priority;
        flow::RemotePreparation::Request(shared::saved_request(
            context,
            (self.destination)(r),
            r.caller,
            "work.dispatch",
            &command(r, self.kind),
            r.expires_at,
        ))
    }
    fn reply(
        &self,
        r: &M::Request,
        bytes: &[u8],
        _: &flow::Context,
    ) -> flow::Reply<M::Request, M::Error> {
        let Ok(reply) = flow::decode_message::<wire::DispatchOutput>(bytes) else {
            return flow::Reply::Unknown;
        };
        match reply.result {
            Ok(block) => {
                let mut r = r.clone();
                assert!(r.blocks.len() < 32, "bounded graph block references");
                r.blocks.push(shared::number(&block));
                flow::Reply::Ok(r)
            }
            Err(e) if shared::is_too_old(&e) => flow::Reply::Unknown,
            Err(e) => flow::Reply::Resolved(flow::Known::Err(classify(&e))),
        }
    }
    fn safe_until(&self, r: &M::Request) -> Option<u64> {
        Some(r.expires_at)
    }
}
