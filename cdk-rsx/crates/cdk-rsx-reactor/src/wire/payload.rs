//! Stable open tags with sparse case records and borrowed byte fields.
use super::borrowed::{OriginRef, OutcomeRef, PayloadRef};
use crate::{SharedOutcome, SharedPayload};
use cdk_rsx::Principal;
use cdk_rsx::wire::upstream::{
    Error,
    evolution::{Extensions, OpaqueOpen, ReadContext, WriteContext},
};
use serde::{Deserialize, Serialize};

// These IDs identify transport operations and must remain attached to their meaning.
pub(super) const REQUEST: u32 = 1;
pub(super) const RESPONSE: u32 = 2;
pub(super) const NOTIFY: u32 = 3;
pub(super) const EVENT: u32 = 4;
pub(super) const REPLY: u32 = 1;
pub(super) const EXPIRED: u32 = 2;

#[derive(Serialize, Deserialize)]
pub(super) struct OriginRecord<'a> {
    pub caller: Principal,
    pub issuer: Principal,
    #[serde(borrow, with = "cdk_rsx::wire::bytes")]
    pub operation: &'a [u8],
    #[serde(borrow)]
    pub extensions: Extensions<'a>,
}

impl<'a> OriginRecord<'a> {
    fn empty_extensions((caller, issuer, operation): (Principal, Principal, &'a [u8])) -> Self {
        Self {
            caller,
            issuer,
            operation,
            extensions: Extensions::empty(),
        }
    }

    fn project(self, context: &ReadContext<'_>) -> Result<OriginRef<'a>, Error> {
        skip_additions(self.extensions, context)?;
        Ok(OriginRef {
            caller: self.caller,
            issuer: self.issuer,
            operation: self.operation,
        })
    }
}

#[derive(Serialize, Deserialize)]
pub(super) struct RequestRecord<'a> {
    #[serde(borrow)]
    pub origin: OriginRecord<'a>,
    pub id: u64,
    pub route: &'a str,
    #[serde(borrow, with = "cdk_rsx::wire::bytes")]
    pub body: &'a [u8],
    pub expires_at: Option<u64>,
    #[serde(borrow)]
    pub extensions: Extensions<'a>,
}

#[derive(Serialize, Deserialize)]
pub(super) struct ResponseRecord<'a> {
    pub id: u64,
    pub route: &'a str,
    #[serde(borrow)]
    pub outcome: OpaqueOpen<'a>,
    #[serde(borrow)]
    pub extensions: Extensions<'a>,
}

#[derive(Serialize, Deserialize)]
pub(super) struct NotifyRecord<'a> {
    #[serde(borrow)]
    pub origin: OriginRecord<'a>,
    pub route: &'a str,
    #[serde(borrow, with = "cdk_rsx::wire::bytes")]
    pub body: &'a [u8],
    #[serde(borrow)]
    pub extensions: Extensions<'a>,
}

#[derive(Serialize, Deserialize)]
pub(super) struct EventRecord<'a> {
    pub id: u64,
    #[serde(borrow, with = "cdk_rsx::wire::bytes")]
    pub body: &'a [u8],
    #[serde(borrow)]
    pub extensions: Extensions<'a>,
}

#[derive(Serialize, Deserialize)]
pub(super) struct ReplyRecord<'a> {
    #[serde(borrow, with = "cdk_rsx::wire::bytes")]
    pub body: &'a [u8],
    #[serde(borrow)]
    pub extensions: Extensions<'a>,
}

/// Reuse the caller's scratch for the current frame. A response first stages
/// its outcome, then uses the remaining storage for the complete case.
pub(super) fn prepare<'a>(
    payload: &SharedPayload,
    context: &WriteContext<'_>,
    scratch: &'a mut [u8],
) -> Result<OpaqueOpen<'a>, Error> {
    let extensions = Extensions::empty();
    match payload {
        SharedPayload::Request {
            origin,
            id,
            route,
            body,
            expires_at,
        } => {
            let request = RequestRecord {
                origin: OriginRecord::empty_extensions(origin.wire_parts()),
                id: *id,
                route: route.as_str(),
                body: body.as_slice(),
                expires_at: expires_at.snapshot(),
                extensions,
            };
            OpaqueOpen::write(context, REQUEST, &request, scratch)
        }
        SharedPayload::Response { id, route, outcome } => {
            let outcome_context = context.child().child().child();
            let (outcome, tail) = match outcome {
                SharedOutcome::Reply(body) => {
                    let reply = ReplyRecord {
                        body: body.as_slice(),
                        extensions,
                    };
                    OpaqueOpen::write_in(&outcome_context, REPLY, &reply, scratch)?
                }
                SharedOutcome::Expired => {
                    OpaqueOpen::write_in(&outcome_context, EXPIRED, &extensions, scratch)?
                }
            };
            let response = ResponseRecord {
                id: *id,
                route: route.as_str(),
                outcome,
                extensions,
            };
            OpaqueOpen::write(context, RESPONSE, &response, tail)
        }
        SharedPayload::Notify {
            origin,
            route,
            body,
        } => {
            let notify = NotifyRecord {
                origin: OriginRecord::empty_extensions(origin.wire_parts()),
                route: route.as_str(),
                body: body.as_slice(),
                extensions,
            };
            OpaqueOpen::write(context, NOTIFY, &notify, scratch)
        }
        SharedPayload::Event { id, body } => {
            let event = EventRecord {
                id: *id,
                body: body.as_slice(),
                extensions,
            };
            OpaqueOpen::write(context, EVENT, &event, scratch)
        }
    }
}

pub(super) fn skip_additions(
    extensions: Extensions<'_>,
    context: &ReadContext<'_>,
) -> Result<(), Error> {
    extensions.visit(context, |_, _| Ok(()))
}

/// All Reactor payloads affect delivery state. A well-formed unfamiliar tag
/// cannot become a different operation or a successful acknowledgement.
pub(super) fn project<'a>(
    open: OpaqueOpen<'a>,
    context: &ReadContext<'_>,
) -> Result<PayloadRef<'a>, Error> {
    open.visit(context, |id, field| match id {
        REQUEST => field.project(|value: RequestRecord<'_>, context| {
            skip_additions(value.extensions, context)?;
            Ok(PayloadRef::Request {
                origin: value.origin.project(&context.child())?,
                id: value.id,
                route: value.route,
                body: value.body,
                expires_at: value.expires_at,
            })
        }),
        RESPONSE => field.project(|value: ResponseRecord<'_>, context| {
            skip_additions(value.extensions, context)?;
            Ok(PayloadRef::Response {
                id: value.id,
                route: value.route,
                outcome: project_outcome(value.outcome, &context.child())?,
            })
        }),
        NOTIFY => field.project(|value: NotifyRecord<'_>, context| {
            skip_additions(value.extensions, context)?;
            Ok(PayloadRef::Notify {
                origin: value.origin.project(&context.child())?,
                route: value.route,
                body: value.body,
            })
        }),
        EVENT => field.project(|value: EventRecord<'_>, context| {
            skip_additions(value.extensions, context)?;
            Ok(PayloadRef::Event {
                id: value.id,
                body: value.body,
            })
        }),
        _ => Err(Error::Incompatible),
    })?
    .ok_or(Error::Malformed)
}

fn project_outcome<'a>(
    open: OpaqueOpen<'a>,
    context: &ReadContext<'_>,
) -> Result<OutcomeRef<'a>, Error> {
    open.visit(context, |id, field| match id {
        REPLY => field.project(|value: ReplyRecord<'_>, context| {
            skip_additions(value.extensions, context)?;
            Ok(OutcomeRef::Reply(value.body))
        }),
        EXPIRED => field.project(|extensions: Extensions<'_>, context| {
            skip_additions(extensions, context)?;
            Ok(OutcomeRef::Expired)
        }),
        _ => Err(Error::Incompatible),
    })?
    .ok_or(Error::Malformed)
}
