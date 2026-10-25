//! Heap replay index, exact fingerprint and 24-hour rules preserved.
use crate::{Commit, CommitToken, Prepare};
use cdk_rsx::Principal;
use hrrt_common::Result;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    cell::RefCell,
    collections::{BTreeSet, HashMap},
    rc::Rc,
};
pub const WINDOW_NANOS: u64 = 86_400_000_000_000;
pub const MAX_PRUNE: usize = 1000;
pub const FINGERPRINT_FORMAT: &str = "rechain:idempotency:v3";
#[derive(Clone, Debug, PartialEq, Eq, cdk_rsx::WireType, Serialize, serde::Deserialize)]
pub struct Metadata {
    #[serde(with = "cdk_rsx::wire::bytes")]
    pub memo: Option<Vec<u8>>,
    pub created_at_time: Option<u64>,
    #[serde(rename = "expireAt")]
    pub expire_at: Option<u64>,
}
#[derive(Clone, Debug, PartialEq, Eq, cdk_rsx::WireType, Serialize, serde::Deserialize)]
pub enum Error {
    DuplicateOf(u64),
    TooOld,
    CreatedInFuture { ledger_time: u64 },
    TransactionExpired { ledger_time: u64 },
    CreatedAtTimeRequired,
    Capacity { max_records: u64 },
}
#[derive(Clone, Debug, PartialEq, Eq, cdk_rsx::WireType, Serialize, serde::Deserialize)]
pub enum ReplayError<E> {
    Idempotency(Error),
    App(E),
}

pub fn fingerprint(caller: Principal, metadata: &Metadata, identity: &[u8]) -> [u8; 32] {
    fn framed(hash: &mut Sha256, bytes: &[u8]) {
        hash.update((bytes.len() as u64).to_be_bytes());
        hash.update(bytes)
    }
    fn number(hash: &mut Sha256, n: Option<u64>) {
        hash.update([u8::from(n.is_some())]);
        if let Some(n) = n {
            hash.update(n.to_be_bytes())
        }
    }
    let mut hash = Sha256::new();
    hash.update(FINGERPRINT_FORMAT.as_bytes());
    framed(&mut hash, caller.as_slice());
    hash.update([u8::from(metadata.memo.is_some())]);
    if let Some(memo) = &metadata.memo {
        framed(&mut hash, memo)
    }
    number(&mut hash, metadata.created_at_time);
    number(&mut hash, metadata.expire_at);
    framed(&mut hash, identity);
    hash.finalize().into()
}
/// Owned action fields; never includes receipt time in the fingerprint.
pub struct Request<'a> {
    pub caller: Principal,
    pub now: u64,
    pub metadata: Option<&'a Metadata>,
    pub identity: &'a [u8],
}
pub trait Identify {
    fn request(&self) -> Request<'_>;
}

pub struct Plan {
    now: u64,
    identity: Option<([u8; 32], u64)>,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct ExpiryKey {
    until: u64,
    identity: [u8; 32],
}
#[derive(Clone, Copy)]
struct Record {
    block: u64,
    until: u64,
}
struct State {
    records: HashMap<[u8; 32], Record>,
    expiration: BTreeSet<ExpiryKey>,
}
pub struct Idempotency {
    chain: u8,
    max_records: u64,
    state: RefCell<State>,
}
impl Idempotency {
    pub fn new(chain: u8, max_records: u64) -> Result<Rc<Self>> {
        Ok(Rc::new(Self {
            chain,
            max_records,
            state: RefCell::new(State {
                records: HashMap::new(),
                expiration: BTreeSet::new(),
            }),
        }))
    }
    pub fn retained_count(&self) -> Result<u64> {
        Ok(self.state.borrow().records.len() as u64)
    }
    pub fn next_expiry(&self) -> Result<Option<u64>> {
        Ok(self.state.borrow().expiration.first().map(|key| key.until))
    }
    pub fn prepare_request(
        &self,
        request: Request<'_>,
    ) -> Result<core::result::Result<Plan, Error>> {
        let now = request.now;
        let Some(metadata) = request.metadata else {
            return Ok(Ok(Plan {
                now,
                identity: None,
            }));
        };
        let state = self.state.borrow();
        let identity = if let Some(created) = metadata.created_at_time {
            if now as u128 >= created as u128 + WINDOW_NANOS as u128 {
                return Ok(Err(Error::TooOld));
            }
            if created > now {
                return Ok(Err(Error::CreatedInFuture { ledger_time: now }));
            }
            let identity = fingerprint(request.caller, metadata, request.identity);
            if let Some(record) = state.records.get(&identity) {
                if now < record.until {
                    return Ok(Err(Error::DuplicateOf(record.block)));
                }
            }
            Some((
                identity,
                created
                    .checked_add(WINDOW_NANOS)
                    .ok_or(hrrt_common::Error::Overflow)?,
            ))
        } else {
            if metadata.memo.is_some() {
                return Ok(Err(Error::CreatedAtTimeRequired));
            }
            None
        };
        if metadata.expire_at.is_some_and(|until| until <= now) {
            return Ok(Err(Error::TransactionExpired { ledger_time: now }));
        }
        if identity.is_some() {
            let max = self.max_records;
            let count = state.records.len() as u64;
            if max == 0 {
                return Ok(Err(Error::Capacity { max_records: max }));
            }
            if count >= max {
                let needed = count - max + 1;
                if needed > MAX_PRUNE as u64 {
                    return Ok(Err(Error::Capacity { max_records: max }));
                }
                let through = ExpiryKey {
                    until: now,
                    identity: [u8::MAX; 32],
                };
                let available = state
                    .expiration
                    .range(..=through)
                    .take(needed as usize)
                    .count() as u64;
                if available < needed {
                    return Ok(Err(Error::Capacity { max_records: max }));
                }
            }
        }
        Ok(Ok(Plan { now, identity }))
    }
    pub fn with<R>(&self, reducer: R) -> WithReplay<'_, R> {
        WithReplay {
            idempotency: self,
            reducer,
        }
    }
    fn commit_plan(&self, plan: Plan, block: u64, authority: &CommitToken) -> Result<()> {
        if plan.identity.is_some() && self.chain != authority.chain() {
            return Err(hrrt_common::Error::InvalidInput(
                "idempotency belongs to another chain",
            ));
        }
        let mut state = self.state.borrow_mut();
        for _ in 0..MAX_PRUNE {
            let Some(key) = state
                .expiration
                .first()
                .filter(|key| key.until <= plan.now)
                .copied()
            else {
                break;
            };
            state.expiration.pop_first();
            state.records.remove(&key.identity);
        }
        if let Some((identity, until)) = plan.identity {
            state.expiration.insert(ExpiryKey { identity, until });
            state.records.insert(identity, Record { block, until });
        }
        Ok(())
    }
}
pub struct WithReplay<'a, R> {
    idempotency: &'a Idempotency,
    reducer: R,
}
impl<T: Identify, R: Prepare<T>> Prepare<T> for WithReplay<'_, R> {
    type Error = ReplayError<R::Error>;
    type Plan = (Plan, R::Plan);
    fn prepare(&self, action: &T) -> Result<core::result::Result<Self::Plan, Self::Error>> {
        let replay = match self.idempotency.prepare_request(action.request())? {
            Ok(plan) => plan,
            Err(error) => return Ok(Err(ReplayError::Idempotency(error))),
        };
        Ok(match self.reducer.prepare(action)? {
            Ok(plan) => Ok((replay, plan)),
            Err(error) => Err(ReplayError::App(error)),
        })
    }
}
impl<T: Identify, R: Commit<T>> Commit<T> for WithReplay<'_, R> {
    fn commit(&self, plan: Self::Plan, block: u64, authority: &CommitToken) -> Result<()> {
        self.idempotency.commit_plan(plan.0, block, authority)?;
        self.reducer.commit(plan.1, block, authority)
    }
}
