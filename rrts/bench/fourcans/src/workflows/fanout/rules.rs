#![allow(non_snake_case, non_upper_case_globals)]
use super::memory::current as M;
use cdk_rsx::Principal;
use cdk_rsx::wire::Nat;
use cdk_rsx_takt as flow;
#[derive(Clone, Debug, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct Done {
    pub blocks: Vec<Nat>,
    pub caller: Principal,
    pub observations: Nat,
    #[serde(rename = "observedTotal")]
    pub observed_total: Nat,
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
            observations: r.observations.into(),
            observed_total: r.observed_total.into(),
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
    id: "work.observe.v1",
    safety: flow::Safety::ReadOnly,
    evidence: flow::Evidence::ReadOnly,
};
pub fn details(value: &M::Progress) -> Vec<flow::InspectionField> {
    match value {
        M::Progress::Request(r) => vec![flow::InspectionField {
            name: "Block references".into(),
            text: r.blocks.len().to_string(),
        }],
        M::Progress::Branch(b) => vec![flow::InspectionField {
            name: "Parallel slot".into(),
            text: b.slot.to_string(),
        }],
        M::Progress::Reply(r) => vec![flow::InspectionField {
            name: "Observed total".into(),
            text: r.total.to_string(),
        }],
    }
}
pub fn left0(r: &M::Request) -> M::Branch {
    M::Branch {
        request: r.clone(),
        target: r.left,
        slot: 0,
    }
}
pub fn left1(r: &M::Request) -> M::Branch {
    M::Branch {
        request: r.clone(),
        target: r.left,
        slot: 1,
    }
}
pub fn left2(r: &M::Request) -> M::Branch {
    M::Branch {
        request: r.clone(),
        target: r.left,
        slot: 2,
    }
}
pub fn left3(r: &M::Request) -> M::Branch {
    M::Branch {
        request: r.clone(),
        target: r.left,
        slot: 3,
    }
}
pub fn right0(r: &M::Request) -> M::Branch {
    M::Branch {
        request: r.clone(),
        target: r.right,
        slot: 4,
    }
}
pub fn right1(r: &M::Request) -> M::Branch {
    M::Branch {
        request: r.clone(),
        target: r.right,
        slot: 5,
    }
}
pub fn right2(r: &M::Request) -> M::Branch {
    M::Branch {
        request: r.clone(),
        target: r.right,
        slot: 6,
    }
}
pub fn right3(r: &M::Request) -> M::Branch {
    M::Branch {
        request: r.clone(),
        target: r.right,
        slot: 7,
    }
}
pub fn last0(r: &M::Request) -> M::Branch {
    M::Branch {
        request: r.clone(),
        target: r.child,
        slot: 8,
    }
}
pub fn last1(r: &M::Request) -> M::Branch {
    M::Branch {
        request: r.clone(),
        target: r.child,
        slot: 9,
    }
}
pub fn last2(r: &M::Request) -> M::Branch {
    M::Branch {
        request: r.clone(),
        target: r.child,
        slot: 10,
    }
}
pub fn last3(r: &M::Request) -> M::Branch {
    M::Branch {
        request: r.clone(),
        target: r.child,
        slot: 11,
    }
}
pub fn merge(r: &M::Request, reply: &M::Reply) -> M::Request {
    let mut r = r.clone();
    r.observations += 1;
    r.observed_total = r
        .observed_total
        .checked_add(reply.total)
        .expect("benchmark observed total");
    r
}
