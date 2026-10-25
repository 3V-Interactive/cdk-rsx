use candid::{CandidType, Principal};
use serde::Deserialize;

#[derive(CandidType, Deserialize)]
pub struct Envelope {
    pub request_id: String,
    pub actor: Principal,
    pub page: Option<Page>,
    pub criteria: Vec<Criterion>,
    pub records: Vec<Record>,
    pub context: Context,
}
#[derive(CandidType, Deserialize)]
pub struct Page { pub offset: u64, pub size: u32, pub next: Option<Vec<u8>> }
#[derive(CandidType, Deserialize)]
pub enum Criterion {
    Text(String), Range { start: u64, end: u64 }, Owners(Vec<Principal>), Active(bool),
}
#[derive(CandidType, Deserialize)]
pub struct Record {
    pub entity_001: u64,
    pub owner: Principal,
    pub title: String,
    pub description: Option<String>,
    pub labels: Vec<String>,
    pub scores: Vec<u64>,
    pub state: State,
    pub audit: Audit,
}
#[derive(CandidType, Deserialize)]
pub enum State {
    Pending, Live { since: u64, reviewer: Option<Principal> }, Retired { reason: String },
}
#[derive(CandidType, Deserialize)]
pub struct Context {
    pub trace: Vec<u8>, pub tags: Vec<(String, String)>, pub retries: u32, pub delegated: Option<Principal>,
}
#[derive(CandidType, Deserialize)]
pub struct Audit {
    pub created_at: u64, pub updated_at: Option<u64>, pub revision: u32, pub permissions: Vec<Permission>,
}
#[derive(CandidType, Deserialize)]
pub enum Permission { Read, Write, Scoped { scope: String, expires: Option<u64> } }

// Nonempty samples exercise all enum alternatives and both Some/None options.
pub fn sample() -> Envelope {
    let actor = Principal::anonymous();
    Envelope {
        request_id: "sample-request".into(), actor,
        page: Some(Page { offset: 5, size: 20, next: Some(vec![1, 2, 3]) }),
        criteria: vec![Criterion::Text("needle".into()), Criterion::Range { start: 10, end: 50 }, Criterion::Owners(vec![actor]), Criterion::Active(true)],
        records: vec![State::Pending, State::Live { since: 123, reviewer: Some(actor) }, State::Retired { reason: "done".into() }].into_iter().enumerate().map(|(i, state)| Record {
            entity_001: i as u64, owner: actor, title: format!("record-{i}"),
            description: if i == 0 { None } else { Some("medium record".into()) },
            labels: vec!["alpha".into(), "beta".into()], scores: vec![10, 20, 30], state,
            audit: Audit { created_at: 100, updated_at: None, revision: 2, permissions: vec![Permission::Read, Permission::Write, Permission::Scoped { scope: "catalog".into(), expires: Some(999) }] },
        }).collect(),
        context: Context { trace: vec![7, 8, 9], tags: vec![("key".into(), "value".into())], retries: 1, delegated: None },
    }
}

