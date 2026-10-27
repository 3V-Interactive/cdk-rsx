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
        "parallel",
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
    type Output = M::Reply;
    fn input(&self) -> flow::Port<M::Progress, M::Branch> {
        generated::ports::branch()
    }
    fn output(&self) -> flow::Port<M::Progress, M::Reply> {
        generated::ports::reply()
    }
    fn prepare(
        &self,
        _: &flow::Context,
        b: &M::Branch,
    ) -> flow::RemotePreparation<M::Reply, M::Error> {
        let r = &b.request;
        flow::RemotePreparation::Request(shared::saved_request(
            self.services.reactor(),
            b.target,
            r.caller,
            "work.dispatch",
            &command(
                r,
                match b.kind {
                    M::Kind::Open => wire::Kind::Open,
                    M::Kind::Reserve => wire::Kind::Reserve,
                    M::Kind::Deliver => wire::Kind::Deliver,
                    M::Kind::Close => wire::Kind::Close,
                    M::Kind::Audit => wire::Kind::Audit,
                },
            ),
            r.expires_at,
        ))
    }
    fn reply(
        &self,
        _b: &M::Branch,
        bytes: &[u8],
        _: &flow::Context,
    ) -> flow::Reply<M::Reply, M::Error> {
        let Ok(reply) = flow::decode_message::<wire::DispatchOutput>(bytes) else {
            return flow::Reply::Unknown;
        };
        match reply.result {
            Ok(block) => flow::Reply::Ok(M::Reply {
                block: shared::number(&block),
                caller: reply.caller,
            }),
            Err(e) if shared::is_too_old(&e) => flow::Reply::Unknown,
            Err(e) => flow::Reply::Resolved(flow::Known::Err(classify(&e))),
        }
    }
    fn safe_until(&self, b: &M::Branch) -> Option<u64> {
        Some(b.request.expires_at)
    }
}
