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
        "local",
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
    fn open(
        &self,
        context: &flow::Context,
        value: &M::Request,
    ) -> flow::Known<M::Request, M::Error> {
        self.local(context, value, wire::Kind::Open)
    }
    fn audit(
        &self,
        context: &flow::Context,
        value: &M::Request,
    ) -> flow::Known<M::Request, M::Error> {
        self.local(context, value, wire::Kind::Audit)
    }
}
