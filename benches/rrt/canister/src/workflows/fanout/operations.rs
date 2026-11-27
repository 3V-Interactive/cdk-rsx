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
        match shared::dispatch(&self.services, r.caller, context.now, command(r, kind))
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
            observations: 0,
            observed_total: 0,
        }
    }
}
fn command(r: &M::Request, kind: wire::Kind) -> shared::CommandInput<'_> {
    shared::command(
        "fanout",
        r.run,
        r.job,
        r.units,
        r.topic.as_slice(),
        r.created_at,
        r.expires_at,
        kind,
        Some((r.observations, r.observed_total)),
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
    const SAFETY: flow::Safety = flow::Safety::ReadOnly;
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
        #[cfg(feature = "tripwire-workload")]
        let input = crate::protocol::ObserveNumbers {
            run: r.run,
            job: r.job,
            slot: b.slot,
        };
        #[cfg(not(feature = "tripwire-workload"))]
        let input = wire::ObserveInput {
            run: r.run.into(),
            job: r.job.into(),
            slot: b.slot.into(),
        };
        #[cfg(feature = "tripwire-workload")]
        let args = flow::encode_message(&input);
        #[cfg(not(feature = "tripwire-workload"))]
        let args = cdk_rsx_reactor::typed::encode_evolving(&input, &mut []);
        flow::RemotePreparation::Request(shared::saved_request(
            self.services.reactor(),
            b.target,
            r.caller,
            "work.observe",
            args,
            r.expires_at,
        ))
    }
    fn reply(
        &self,
        _: &M::Branch,
        bytes: &[u8],
        _: &flow::Context,
    ) -> flow::Reply<M::Reply, M::Error> {
        #[cfg(feature = "tripwire-workload")]
        let Ok((total, caller)) = crate::protocol::observe_reply_numbers(bytes) else {
            return flow::Reply::Unknown;
        };
        #[cfg(not(feature = "tripwire-workload"))]
        let (total, caller) = {
            let Ok(reply) =
                cdk_rsx_reactor::typed::decode_evolving::<wire::reactor::Response<cdk_rsx::wire::Nat>>(bytes)
            else {
                return flow::Reply::Unknown;
            };
            (shared::number(&reply.value), reply.caller())
        };
        flow::Reply::Ok(M::Reply { total, caller })
    }
    fn safe_until(&self, b: &M::Branch) -> Option<u64> {
        Some(b.request.expires_at)
    }
}
