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
pub fn details(value: &M::Progress) -> Vec<flow::InspectionField> {
    let M::Progress::Request(r) = value;
    vec![
        flow::InspectionField {
            name: "Job".into(),
            text: r.job.to_string(),
        },
        flow::InspectionField {
            name: "Block references".into(),
            text: r.blocks.len().to_string(),
        },
    ]
}
pub fn topic(r: &M::Request) -> flow::coordination::Topic {
    flow::coordination::Topic {
        chain: 0,
        key: r.topic.as_slice().to_vec(),
    }
}
pub const completed: flow::Event<M::Request, M::Request> = flow::Event {
    source: |r| r.child,
    receive: |r, bytes| {
        let event: flow::coordination::Event = flow::decode_message(bytes).ok()?;
        if event.chain != 0 || event.topic != r.topic.as_slice() {
            return None;
        }
        let job: cdk_rsx::wire::Nat = flow::decode_message(&event.payload).ok()?;
        if job != cdk_rsx::wire::Nat::from(r.job) {
            return None;
        }
        let mut r = r.clone();
        if r.blocks.len() >= 32 {
            return None;
        }
        r.blocks.push(event.block);
        Some(r)
    },
};
