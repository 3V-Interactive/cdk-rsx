#![allow(non_snake_case, non_upper_case_globals)]
use super::memory::current as M;
use cdk_rsx::Principal;
use cdk_rsx::wire::Nat;
use cdk_rsx_takt as flow;
#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct Done {
    pub blocks: Vec<Nat>,
    pub caller: Principal,
}
#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub enum Status {
    Pending,
    Done(Done),
    Failed,
    Changed,
}
pub fn status(snapshot: &flow::Snapshot<M::Progress, M::Error>) -> Status {
    match &snapshot.status {
        flow::Status::Succeeded(M::Progress::Request(r)) => Status::Done(Done {
            blocks: r.blocks.iter().copied().map(Nat::from).collect(),
            caller: r.caller,
        }),
        flow::Status::Failed(_) => Status::Failed,
        flow::Status::DefinitionChanged => Status::Changed,
        _ => Status::Pending,
    }
}
pub fn authorized(caller: Principal, snapshot: &flow::Snapshot<M::Progress, M::Error>) -> bool {
    matches!(&snapshot.input,M::Progress::Request(r) if r.caller==caller)
}
pub fn error(value: &M::Error) -> String {
    format!("{value:?}")
}
pub fn retryable(value: &M::Error) -> bool {
    matches!(value, M::Error::Unavailable)
}
pub const contract: flow::ParticipantContract = flow::ParticipantContract {
    id: "work.dispatch.v1",
    safety: flow::Safety::Idempotent,
    evidence: flow::Evidence::Receipt,
};
pub fn details(value: &M::Progress) -> Vec<flow::InspectionField> {
    match value {
        M::Progress::Request(r) => vec![
            flow::InspectionField {
                name: "Job".into(),
                text: r.job.to_string(),
            },
            flow::InspectionField {
                name: "Block references".into(),
                text: r.blocks.len().to_string(),
            },
        ],
        M::Progress::Branch(b) => vec![flow::InspectionField {
            name: "Action".into(),
            text: format!("{:?}", b.kind),
        }],
        M::Progress::Reply(r) => vec![flow::InspectionField {
            name: "Block".into(),
            text: r.block.to_string(),
        }],
    }
}
pub fn left(r: &M::Request) -> M::Branch {
    M::Branch {
        request: r.clone(),
        target: r.left,
        kind: M::Kind::Reserve,
    }
}
pub fn right(r: &M::Request) -> M::Branch {
    M::Branch {
        request: r.clone(),
        target: r.right,
        kind: M::Kind::Deliver,
    }
}
pub fn merge(r: &M::Request, reply: &M::Reply) -> M::Request {
    let mut r = r.clone();
    assert!(r.blocks.len() < 32, "bounded graph block references");
    r.blocks.push(reply.block);
    r
}
