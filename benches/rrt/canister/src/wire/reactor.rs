//! Typed Reactor projections. Rechain's memo and identity Serde stay independent.

use super::{
    BusinessError, Command, CommandRef, DispatchError, DispatchOutput, DispatchResult, Kind,
    LedgerTime, LibraryError, Metadata, Metrics, NatRef, TransactionError, TransactionSize,
};
use cdk_rsx::{
    Principal,
    wire::{
        Nat,
        evolve::Fixed,
        upstream::{
            Bytes, BytesRef, Error as WireError, Wire,
            evolution::{OpaqueOpen, ReadContext, WriteContext, inline},
        },
    },
};
use cdk_rsx_reactor::{
    Context, Decision, Error, Result, typed,
    wire::{MAX_WIRE_BYTES, PAYLOAD_LIMITS},
};
use serde::{Deserialize, Deserializer, de::Error as _};

impl<'de: 'a, 'a> Deserialize<'de> for NatRef<'a> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> core::result::Result<Self, D::Error> {
        let bytes = <&cdk_rsx::wire::bytes::Bytes>::deserialize(deserializer)?;
        let bytes = bytes.as_ref();
        if bytes.last() == Some(&0) {
            return Err(D::Error::custom("nonminimal natural magnitude"));
        }
        Ok(Self(bytes))
    }
}
impl inline::Fixed for NatRef<'_> {}

#[derive(Wire)]
#[wire(crate = "cdk_rsx::wire::upstream")]
struct CommandMetadata<B> {
    memo: Option<B>,
    created_at_time: Option<u64>,
    expire_at: Option<u64>,
}

#[derive(Wire)]
#[wire(crate = "cdk_rsx::wire::upstream")]
struct CommandPayload<N, B> {
    kind: Kind,
    run: N,
    job: N,
    units: N,
    topic: B,
    metadata: CommandMetadata<B>,
}

pub(crate) fn encode_command(command: CommandRef<'_>) -> Result<Vec<u8>> {
    fn admit(bytes: &[u8]) -> Result<BytesRef<'_, MAX_WIRE_BYTES>> {
        BytesRef::new(bytes).map_err(|_| Error::Codec("command bytes"))
    }
    let payload = CommandPayload {
        kind: command.kind,
        run: command.run,
        job: command.job,
        units: command.units,
        topic: admit(command.topic)?,
        metadata: CommandMetadata {
            memo: command.metadata.memo.map(admit).transpose()?,
            created_at_time: command.metadata.created_at_time,
            expire_at: command.metadata.expire_at,
        },
    };
    typed::encode_evolving(&payload, &mut [])
}

pub(crate) fn decode_command(bytes: &[u8]) -> Result<Command> {
    let payload: CommandPayload<Nat, Bytes<MAX_WIRE_BYTES>> = typed::decode_evolving(bytes)?;
    Ok(Command {
        kind: payload.kind,
        run: payload.run,
        job: payload.job,
        units: payload.units,
        topic: payload.topic.into_vec(),
        metadata: Metadata {
            memo: payload.metadata.memo.map(Bytes::into_vec),
            created_at_time: payload.metadata.created_at_time,
            expire_at: payload.metadata.expire_at,
        },
    })
}

#[derive(Wire)]
#[wire(crate = "cdk_rsx::wire::upstream")]
pub(crate) struct Response<T> {
    pub value: T,
    caller: Fixed<Principal>,
    pub metrics: Option<Metrics>,
}

impl<T> Response<T> {
    pub fn new(value: T, caller: Principal, metrics: Option<Metrics>) -> Self {
        Self {
            value,
            caller: Fixed(caller),
            metrics,
        }
    }

    pub fn caller(&self) -> Principal {
        self.caller.0
    }
}

pub(crate) fn dispatch(
    context: Context,
    bytes: &[u8],
    handler: impl FnOnce(Context, CommandRef<'_>) -> Result<Decision<DispatchOutput>>,
) -> Result<Decision<Vec<u8>>> {
    let Ok(command) = decode_command(bytes) else {
        return Ok(Decision::Blocked);
    };
    Ok(match handler(context, command.as_ref())? {
        Decision::Reply(value) => Decision::Reply(encode_dispatch_reply(value)?),
        Decision::Later => Decision::Later,
        Decision::Blocked => Decision::Blocked,
    })
}

pub(crate) fn encode_dispatch_reply(reply: DispatchOutput) -> Result<Vec<u8>> {
    let reply = Response::new(reply.result, reply.caller, reply.metrics);
    let Err(error) = &reply.value else {
        return typed::encode_evolving(&reply, &mut []);
    };

    // Three enclosing open cases is the maximum. Each staging step can reuse
    // the admitted logical error size plus its small case and empty-block prefix.
    // Only an error reply needs this staging buffer.
    let bytes = cdk_rsx::wire::encoded_len(error, PAYLOAD_LIMITS)
        .map_err(|_| Error::Codec("dispatch error size"))?;
    let capacity = bytes * 3 + 32; // bytes has already passed MAX_WIRE_BYTES.
    let mut stack = [0; 64];
    if capacity <= stack.len() {
        return typed::encode_evolving(&reply, &mut stack[..capacity]);
    }
    let mut scratch = Vec::new();
    scratch
        .try_reserve_exact(capacity)
        .map_err(|_| Error::Codec("dispatch error scratch"))?;
    scratch.resize(capacity, 0);
    typed::encode_evolving(&reply, &mut scratch)
}

pub(crate) fn decode_dispatch_reply(bytes: &[u8]) -> Result<Response<DispatchResult>> {
    typed::decode_evolving(bytes)
}

type Staged<'s> = core::result::Result<(OpaqueOpen<'s>, &'s mut [u8]), WireError>;

fn prepare_case<'s, 'de>(
    context: &WriteContext<'_>,
    id: u32,
    body: &'s impl inline::Inline<'de>,
    scratch: &'s mut [u8],
) -> Staged<'s> {
    let (body, scratch) = body.prepare(&context.child().child(), scratch)?;
    OpaqueOpen::write_in(context, id, &body, scratch)
}

// The same stable IDs drive both directions and the host schema. Known cases
// use their typed child projections, so case records and nested case sets can
// evolve without touching the surrounding route.
macro_rules! open_cases {
    ($name:ident { $($id:literal => $case:ident $(($ty:ty))?),+ $(,)? }) => {
        impl<'de> inline::Inline<'de> for $name {
            type Encoded<'s> = OpaqueOpen<'s>;
            type Decoded = OpaqueOpen<'de>;

            fn prepare<'s>(
                &'s self,
                context: &WriteContext<'_>,
                scratch: &'s mut [u8],
            ) -> Staged<'s> {
                context.admit_preparation()?;
                match self {
                    $(open_cases!(@pattern body; $case $(($ty))?) =>
                        open_cases!(@prepare body, $id, context, scratch; $($ty)?),)+
                }
            }

            fn project(
                value: Self::Decoded,
                context: &ReadContext<'_>,
            ) -> core::result::Result<Self, WireError> {
                value.visit(context, |id, field| match id {
                    $($id => open_cases!(@project field; $case $(($ty))?),)+
                    _ => Err(WireError::Incompatible),
                })?.ok_or(WireError::Malformed)
            }
        }

        #[cfg(not(target_family = "wasm"))]
        impl cdk_rsx::wire::upstream::typescript::Wire for $name {
            fn schema(
                context: &mut cdk_rsx::wire::upstream::typescript::SchemaContext,
            ) -> core::result::Result<
                cdk_rsx::wire::serde_json::Value,
                cdk_rsx::wire::upstream::typescript::GenerationError,
            > {
                Ok(cdk_rsx::wire::serde_json::json!({
                    "k": "open-variant", "required": true,
                    "variants": [$({
                        "id": $id,
                        "name": stringify!($case),
                        "value": context.describe::<open_cases!(@type $($ty)?)>()?,
                    }),+],
                }))
            }
        }
    };
    (@pattern $body:ident; $case:ident($ty:ty)) => { Self::$case($body) };
    (@pattern $body:ident; $case:ident) => { Self::$case };
    (@prepare $body:ident, $id:literal, $ctx:ident, $scratch:ident; $ty:ty) => {
        prepare_case($ctx, $id, $body, $scratch)
    };
    (@prepare $body:ident, $id:literal, $ctx:ident, $scratch:ident;) => {
        Ok((OpaqueOpen::unit($id)?, $scratch))
    };
    (@project $field:ident; $case:ident($ty:ty)) => {
        $field.project_inline::<$ty>().map(Self::$case)
    };
    (@project $field:ident; $case:ident) => {
        $field.decode::<()>().map(|()| Self::$case)
    };
    (@type $ty:ty) => { $ty };
    (@type) => { () };
}

open_cases!(Kind {
    1 => Open,
    2 => Reserve,
    3 => Deliver,
    4 => Close,
    5 => Audit,
});
open_cases!(TransactionError {
    1 => DuplicateOf(Nat),
    2 => TooOld,
    3 => CreatedInFuture(LedgerTime),
    4 => TransactionExpired(LedgerTime),
    5 => CreatedAtTimeRequired,
    6 => InvalidIdentity(String),
    7 => IdempotencyCapacityExceeded(super::ReplayCapacity),
});
open_cases!(BusinessError {
    1 => Unauthorized,
    2 => InvalidUnits,
    3 => Unavailable,
    4 => Transaction(TransactionError),
});
open_cases!(LibraryError {
    1 => StorageFull,
    2 => StorageUnavailable,
    3 => TransactionTooLarge(TransactionSize),
    4 => PayloadEncodingFailed(String),
    5 => RecordTransformFailed(String),
    6 => ReadTransformFailed(String),
    7 => BlindingKeyUnavailable,
});
open_cases!(DispatchError {
    1 => App(BusinessError),
    2 => Rechain(LibraryError),
});

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Wire)]
    #[wire(crate = "cdk_rsx::wire::upstream")]
    struct MetadataNext<B> {
        memo: Option<B>,
        created_at_time: Option<u64>,
        expire_at: Option<u64>,
        #[wire(id = 7)]
        client_tag: Option<u16>,
    }

    #[derive(Wire)]
    #[wire(crate = "cdk_rsx::wire::upstream")]
    struct CommandNext {
        kind: Kind,
        run: Nat,
        job: Nat,
        units: Nat,
        topic: Bytes<MAX_WIRE_BYTES>,
        metadata: MetadataNext<Bytes<MAX_WIRE_BYTES>>,
    }

    #[test]
    fn command_metadata_can_evolve_without_changing_its_replay_identity() {
        let old = Command {
            kind: Kind::Audit,
            run: 7_u64.into(),
            job: 11_u64.into(),
            units: 3_u64.into(),
            topic: vec![42],
            metadata: Metadata {
                memo: Some(vec![9]),
                created_at_time: Some(11),
                expire_at: None,
            },
        };
        let old_payload = encode_command(old.as_ref()).unwrap();
        let mut next: CommandNext = typed::decode_evolving(&old_payload).unwrap();
        assert_eq!(next.metadata.client_tag, None);

        next.metadata.client_tag = Some(37);
        let payload = typed::encode_evolving(&next, &mut [0; 32]).unwrap();
        let decoded = decode_command(&payload).unwrap();
        assert_eq!(
            cdk_rsx::wire::encode(&old, PAYLOAD_LIMITS).unwrap(),
            cdk_rsx::wire::encode(&decoded, PAYLOAD_LIMITS).unwrap(),
        );

        // The required operation kind is an open, stable case, never a default.
        assert_eq!(payload[0], 10);
        let mut unknown = payload.clone();
        unknown[0] = 126; // unknown unit case ID 63
        let caller = Principal::anonymous();
        let context = Context {
            peer: caller,
            origin: cdk_rsx_reactor::Origin {
                caller,
                issuer: caller,
                operation: vec![],
            },
            priority: cdk_rsx_reactor::Priority::Interactive,
            request: None,
        };
        for invalid in [unknown.as_slice(), &payload[..payload.len() - 1]] {
            assert_eq!(
                dispatch(context.clone(), invalid, |_, _| {
                    panic!("unadmitted command reached the handler")
                })
                .unwrap(),
                Decision::Blocked,
            );
        }
    }

    #[test]
    fn dispatch_error_case_records_and_large_leaves_round_trip() {
        for error in [
            DispatchError::App(BusinessError::Transaction(
                TransactionError::CreatedInFuture(LedgerTime {
                    ledger_time: (-73_i64).into(),
                }),
            )),
            DispatchError::App(BusinessError::Transaction(
                TransactionError::InvalidIdentity("é".repeat(2048)),
            )),
            DispatchError::Rechain(LibraryError::TransactionTooLarge(TransactionSize {
                actual_bytes: u128::MAX.into(),
                max_bytes: 2048_u64.into(),
            })),
        ] {
            let caller = Principal::from_slice(&[7]);
            let reply = encode_dispatch_reply(DispatchOutput {
                result: Err(error.clone()),
                caller,
                metrics: Some(Metrics {
                    instructions: 917,
                    elapsed_nanos: 0,
                }),
            })
            .unwrap();
            let decoded = decode_dispatch_reply(&reply).unwrap();
            assert_eq!(decoded.value, Err(error));
            assert_eq!(decoded.caller(), caller);
            assert_eq!(decoded.metrics.unwrap().instructions, 917);
        }
    }
}
