//! Scoped Nyxus replay index; BLAKE3 field framing and 24-hour rules.
pub mod memory;
use crate::{Commit, CommitToken, Prepare};
use cdk_rsx::Principal;
use cdk_rsx_reactor::Result;
use cdk_rsx_store::{
    Access, ModuleRef, Scope,
    binding::{Memory as Binding, MemoryView},
};
use memory::v1::{ExpiryKey, Record};
use serde::Serialize;
use std::rc::Rc;
pub const WINDOW_NANOS: u64 = 86_400_000_000_000;
pub const MAX_PRUNE: usize = 1000;
mod identity;
pub use identity::{FINGERPRINT_FORMAT, fingerprint};
#[derive(Clone, Debug, PartialEq, Eq, cdk_rsx::WireType, Serialize, serde::Deserialize)]
pub struct Metadata {
    #[serde(with = "cdk_rsx::wire::bytes")]
    pub memo: Option<Vec<u8>>,
    pub created_at_time: Option<u64>,
    #[serde(rename = "expireAt")]
    pub expire_at: Option<u64>,
}
/// Scoped replay metadata. Exact memo bytes stay with the admitted request owner.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct MetadataRef<'a> {
    #[serde(with = "cdk_rsx::wire::bytes")]
    pub memo: Option<&'a [u8]>,
    pub created_at_time: Option<u64>,
    #[serde(rename = "expireAt")]
    pub expire_at: Option<u64>,
}
impl Metadata {
    pub fn as_ref(&self) -> MetadataRef<'_> {
        MetadataRef {
            memo: self.memo.as_deref(),
            created_at_time: self.created_at_time,
            expire_at: self.expire_at,
        }
    }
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

/// Scoped action fields; never includes receipt time in the fingerprint.
pub struct Request<'a> {
    pub caller: Principal,
    pub now: u64,
    pub metadata: Option<MetadataRef<'a>>,
    pub identity: &'a [u8],
}
pub trait Identify {
    fn request(&self) -> Request<'_>;
}

pub struct Plan {
    now: u64,
    identity: Option<([u8; 32], u64)>,
}

pub struct Idempotency {
    chain: u8,
    max_records: u64,
    state: Binding<memory::Memory>,
}
/// A read projection cannot construct a dispatch commit reducer:
/// ```compile_fail
/// use cdk_rsx_rechain::idempotency::Idempotency;
/// fn query(replay: &Idempotency, scope: &cdk_rsx_store::ReadScope<'_>) {
///     let _ = replay.view(scope).with(());
/// }
/// ```
pub struct View<'a, A: Access> {
    owner: &'a Idempotency,
    state: MemoryView<'a, A, memory::Memory>,
}
impl<A: Access> Copy for View<'_, A> {}
impl<A: Access> Clone for View<'_, A> {
    fn clone(&self) -> Self {
        *self
    }
}
impl Idempotency {
    pub fn bind(
        access: &impl Access,
        state: ModuleRef<memory::Memory>,
        chain: u8,
        max_records: u64,
    ) -> Result<Rc<Self>> {
        let state = memory::bind(state);
        {
            let view = state.view(access);
            let saved = view.read()?;
            if saved.chain != chain || saved.max_records != max_records {
                return Err(cdk_rsx_reactor::Error::InvalidInput(
                    "replay configuration differs from saved contract",
                ));
            }
        }
        Ok(Rc::new(Self {
            chain,
            max_records,
            state,
        }))
    }
    pub fn view<'a, A: Access>(&'a self, access: &'a A) -> View<'a, A> {
        View {
            owner: self,
            state: self.state.view(access),
        }
    }
}
impl<'a, 's> View<'a, Scope<'s>> {
    pub fn with<R>(&self, reducer: R) -> WithReplay<'a, 's, R> {
        WithReplay {
            view: *self,
            reducer,
        }
    }
    fn commit_plan(&self, plan: Plan, authority: &CommitToken) -> Result<()> {
        if plan.identity.is_some() && self.owner.chain != authority.chain() {
            return Err(cdk_rsx_reactor::Error::InvalidInput(
                "idempotency belongs to another chain",
            ));
        }
        let mut state = self.state.write()?;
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
            state.records.insert(
                identity,
                Record {
                    block: authority.block(),
                    until,
                },
            );
        }
        Ok(())
    }
}
impl<A: Access> View<'_, A> {
    pub fn retained_count(&self) -> Result<u64> {
        Ok(self.state.read()?.records.len() as u64)
    }
    pub fn next_expiry(&self) -> Result<Option<u64>> {
        Ok(self.state.read()?.expiration.first().map(|key| key.until))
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
        let state = self.state.read()?;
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
                    .ok_or(cdk_rsx_reactor::Error::Overflow)?,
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
            let max = self.owner.max_records;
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
}
pub struct WithReplay<'a, 's, R> {
    view: View<'a, Scope<'s>>,
    reducer: R,
}
impl<T: Identify, R: Prepare<T, CommitToken>> Prepare<T, CommitToken> for WithReplay<'_, '_, R> {
    type Error = ReplayError<R::Error>;
    type Plan = (Plan, R::Plan);
    fn prepare(&self, action: &T) -> Result<core::result::Result<Self::Plan, Self::Error>> {
        let replay = match self.view.prepare_request(action.request())? {
            Ok(plan) => plan,
            Err(error) => return Ok(Err(ReplayError::Idempotency(error))),
        };
        Ok(match self.reducer.prepare(action)? {
            Ok(plan) => Ok((replay, plan)),
            Err(error) => Err(ReplayError::App(error)),
        })
    }
}
impl<T: Identify, R: Commit<T, CommitToken>> Commit<T, CommitToken> for WithReplay<'_, '_, R> {
    fn commit(&self, plan: Self::Plan, authority: &CommitToken) -> Result<()> {
        self.view.commit_plan(plan.0, authority)?;
        self.reducer.commit(plan.1, authority)
    }
}
