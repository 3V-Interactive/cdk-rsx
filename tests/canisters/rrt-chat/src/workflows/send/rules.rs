use super::memory::current as M;
use cdk_rsx::Principal;
use cdk_rsx_takt as flow;
pub fn local(r: &M::Request) -> Option<M::Request> {
    (r.destination == r.canister).then(|| r.clone())
}
pub fn remote(r: &M::Request) -> Option<M::Request> {
    (r.destination != r.canister).then(|| r.clone())
}
pub fn copy(r: &M::Request) -> Option<M::Request> {
    (r.direct && r.sender != r.target).then(|| r.clone())
}
pub fn done(r: &M::Request) -> Option<M::Request> {
    (!r.direct || r.sender == r.target).then(|| r.clone())
}
#[cfg(feature = "expiry-pilot")]
#[allow(non_upper_case_globals)]
pub const contract: flow::ParticipantContract = flow::ParticipantContract {
    id: "chat.deliver.expiring.v1",
    safety: flow::Safety::Idempotent,
    evidence: flow::Evidence::Receipt,
};
#[cfg(not(feature = "expiry-pilot"))]
#[allow(non_upper_case_globals)]
pub const contract: flow::ParticipantContract = flow::ParticipantContract {
    id: "chat.deliver.v1",
    safety: flow::Safety::Reconcile,
    evidence: flow::Evidence::Reconcile,
};
pub fn any(_: &M::Error) -> bool {
    true
}
pub fn failed(r: &M::Request, error: &M::Error) -> M::Request {
    M::Request {
        failure: error.clone(),
        ..r.clone()
    }
}
pub fn failure(r: &M::Request) -> M::Error {
    r.failure.clone()
}
pub type Status = crate::api::WorkflowStatus;
pub fn status(snapshot: &flow::Snapshot<M::Progress, M::Error>) -> Status {
    match &snapshot.status {
        #[cfg(feature = "expiry-pilot")]
        flow::Status::Succeeded(M::Progress::Request(r)) if !r.failure.as_str().is_empty() => {
            Status::DeliveredWithoutCopy {
                target: r.target.into(),
                sequence: r.sequence.into(),
                reason: r.failure.as_str().into(),
            }
        }
        flow::Status::Succeeded(M::Progress::Request(r)) => Status::Done {
            target: r.target.into(),
            sequence: r.sequence.into(),
        },
        flow::Status::Failed(error) => Status::Failed(format!("{error:?}")),
        flow::Status::DefinitionChanged => Status::Failed("Definition changed".into()),
        flow::Status::Running => Status::Pending,
    }
}
pub fn authorized(caller: Principal, snapshot: &flow::Snapshot<M::Progress, M::Error>) -> bool {
    let M::Progress::Request(r) = &snapshot.input;
    caller == r.caller
}
pub fn details(_: &M::Progress) -> Vec<flow::InspectionField> {
    vec![]
}
pub fn error(value: &M::Error) -> String {
    value.as_str().into()
}
