pub(super) use super::SendView;
use super::{error, generated, memory::current as M};
use crate::{
    chat::{Action, Command, Operation, Rejection},
    wire,
};
use cdk_rsx_rechain::{Chain, DispatchError};
use cdk_rsx_store::Scope;
use cdk_rsx_takt::{self as flow, Known, Reply};
pub struct Business;
impl Chain for Business {
    const ID: u8 = 0;
    type Action = Action;
}
fn command(r: &M::Request) -> Command {
    Command {
        sender: r.sender,
        target: r.target,
        nonce: r.nonce,
        body: r.body.as_slice().into(),
        timestamp: r.timestamp,
    }
}
fn required<T>(r: cdk_rsx_reactor::Result<T>) -> T {
    r.unwrap_or_else(|e| panic!("chat storage failure: {e}"))
}
impl generated::Bindings for SendView<'_, Scope<'_>> {
    #[cfg(feature = "addressed-keep")]
    const LOCAL_UPGRADE_SOURCE: Option<[u8; 32]> = Some(crate::root::SEND_GRAPH);

    fn deliver(
        &self,
        context: &flow::Context,
        request: &M::Request,
    ) -> Known<M::Request, M::Error> {
        let command = command(request);
        match required(self.chain().dispatch::<Business, _>(
            &Action {
                caller: request.caller,
                now: context.now,
                operation: Operation::Deliver(command),
            },
            &self.chat(),
            context.now,
            |_, _| Ok(()),
        )) {
            Ok(_) => {
                let sequence = required(self.select().receipt(
                    request.target,
                    request.sender,
                    request.nonce,
                ))
                .expect("committed message receipt");
                Known::Ok(M::Request {
                    sequence,
                    ..request.clone()
                })
            }
            Err(DispatchError::App(Rejection::Duplicate(sequence))) => Known::Ok(M::Request {
                sequence,
                ..request.clone()
            }),
            Err(rejection) => Known::Err(error(format!("{rejection:?}"))),
        }
    }
    fn copy(&self, context: &flow::Context, request: &M::Request) -> Known<M::Request, M::Error> {
        match required(self.chain().dispatch::<Business, _>(
            &Action {
                caller: request.caller,
                now: context.now,
                operation: Operation::CopyDirect(command(request)),
            },
            &self.chat(),
            context.now,
            |_, _| Ok(()),
        )) {
            Ok(_) | Err(DispatchError::App(Rejection::Duplicate(_))) => Known::Ok(request.clone()),
            // Delivery is already confirmed. Preserve its sequence even if
            // the local mirror cannot accept a late or over-capacity write.
            #[cfg(feature = "expiry-pilot")]
            Err(rejection) => Known::Ok(M::Request {
                failure: error(format!("{rejection:?}")),
                ..request.clone()
            }),
            #[cfg(not(feature = "expiry-pilot"))]
            Err(rejection) => Known::Err(error(format!("{rejection:?}"))),
        }
    }
    type OperationRemote<'a>
        = Remote
    where
        Self: 'a;
    fn remote(&self) -> Remote {
        Remote
    }
}
pub struct Remote;
impl flow::RemoteOperation<M::Progress, M::Error> for Remote {
    #[cfg(not(feature = "expiry-pilot"))]
    const SAFETY: flow::Safety = flow::Safety::Reconcile;
    #[cfg(feature = "expiry-pilot")]
    const SAFETY: flow::Safety = flow::Safety::Idempotent;
    #[cfg(feature = "expiry-pilot")]
    fn safe_until(&self, input: &M::Request) -> Option<u64> {
        Some(crate::chat::expires_at(input.timestamp).expect("admitted transaction"))
    }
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
        let input = wire::DeliverInput {
            sender: r.sender.into(),
            target: r.target.into(),
            nonce: r.nonce.into(),
            body: r.body.as_slice().into(),
            timestamp: r.timestamp.into(),
        };
        let bytes = flow::encode_message(&input).expect("typed chat request");
        flow::RemotePreparation::Request(flow::Request {
            canister: r.destination,
            caller: r.caller,
            route: wire::DELIVER_ROUTE.try_into().unwrap(),
            reader_version: 1,
            args: bytes.try_into().expect("bounded request"),
            expires_at: self.safe_until(r),
            priority: flow::Priority::Interactive,
            transport: flow::Transport::Reactor,
        })
    }
    fn reply(
        &self,
        request: &M::Request,
        bytes: &[u8],
        _: &flow::Context,
    ) -> Reply<M::Request, M::Error> {
        match flow::decode_message::<wire::DeliverOutput>(bytes) {
            Ok(wire::DeliverOutput::Ok(reply)) => match reply.sequence.try_to_u64() {
                Some(sequence) => Reply::Ok(M::Request {
                    sequence,
                    ..request.clone()
                }),
                None => Reply::Unknown,
            },
            // Refusal of a later attempt cannot resolve an earlier unknown.
            #[cfg(feature = "expiry-pilot")]
            Ok(wire::DeliverOutput::Err(message)) => Reply::Err(error(message)),
            #[cfg(not(feature = "expiry-pilot"))]
            Ok(wire::DeliverOutput::Err(message)) => Reply::Resolved(Known::Err(error(message))),
            Err(_) => Reply::Unknown,
        }
    }
}
