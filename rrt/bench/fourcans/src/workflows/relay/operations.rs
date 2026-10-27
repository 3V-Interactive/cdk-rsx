#![allow(non_snake_case)]
use super::{generated, memory::current as M};
use crate::{
    wire,
    workflows::{self as shared, Seed, Services},
};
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
                r.hop += 1;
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
            hop: 0,
        }
    }
}
fn command(r: &M::Request, kind: wire::Kind) -> wire::Command {
    shared::command(
        "relay",
        r.run,
        r.job,
        r.units,
        r.topic.as_slice(),
        r.created_at,
        r.expires_at,
        kind,
        Some((r.hop, 0)),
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
    fn audit(
        &self,
        context: &flow::Context,
        value: &M::Request,
    ) -> flow::Known<M::Request, M::Error> {
        self.local(context, value, wire::Kind::Audit)
    }
    type OperationBranch<'a>
        = Remote<'a, S>
    where
        Self: 'a;
    fn branch(&self) -> Remote<'_, S> {
        Remote {
            services: &self.services,
        }
    }
}
pub struct Remote<'a, S: Services> {
    services: &'a S,
}
impl<S: Services> flow::RemoteOperation<M::Progress, M::Error> for Remote<'_, S> {
    const SAFETY: flow::Safety = flow::Safety::Idempotent;
    type Input = M::Branch;
    type Output = M::Request;
    fn input(&self) -> flow::Port<M::Progress, M::Branch> {
        generated::ports::branch()
    }
    fn output(&self) -> flow::Port<M::Progress, M::Request> {
        generated::ports::request()
    }
    fn prepare(
        &self,
        _: &flow::Context,
        b: &M::Branch,
    ) -> flow::RemotePreparation<M::Request, M::Error> {
        let r = &b.request;
        flow::RemotePreparation::Request(shared::saved_request(
            self.services.reactor(),
            b.target,
            r.caller,
            "work.dispatch",
            &command(r, wire::Kind::Audit),
            r.expires_at,
        ))
    }
    fn reply(
        &self,
        b: &M::Branch,
        bytes: &[u8],
        _: &flow::Context,
    ) -> flow::Reply<M::Request, M::Error> {
        let Ok(reply) = flow::decode_message::<wire::DispatchOutput>(bytes) else {
            return flow::Reply::Unknown;
        };
        match reply.result {
            Ok(block) => flow::Reply::Ok({
                let mut r = b.request.clone();
                assert!(r.blocks.len() < 32, "bounded graph block references");
                r.blocks.push(shared::number(&block));
                r.hop += 1;
                r
            }),
            Err(e) if shared::is_too_old(&e) => flow::Reply::Unknown,
            Err(e) => flow::Reply::Resolved(flow::Known::Err(classify(&e))),
        }
    }
    fn safe_until(&self, b: &M::Branch) -> Option<u64> {
        Some(b.request.expires_at)
    }
}
