//! Source fourcans work reducer and its one bound dispatch composition.
use hrrt_rechain::cleanup;
pub mod selectors;
use crate::wire;
use cdk_rsx::Principal;
use hrrt_common::Result;
use hrrt_rechain::{
    Commit, CommitToken, Prepare,
    idempotency::{Idempotency, Identify, ReplayError, Request},
};
use std::{cell::RefCell, rc::Rc};
pub struct Business;
impl hrrt_rechain::Chain for Business {
    const ID: u8 = 0;
    type Action = Envelope;
}
struct Maintenance;
impl hrrt_rechain::Chain for Maintenance {
    const ID: u8 = 1;
    type Action = MaintenanceAction;
}
#[derive(serde::Serialize)]
struct MaintenanceAction {
    caller: Principal,
    now: u64,
}
impl Identify for MaintenanceAction {
    fn request(&self) -> Request<'_> {
        Request {
            caller: self.caller,
            now: self.now,
            metadata: None,
            identity: &[],
        }
    }
}
/// Prepared transport identity is transient and absent from canonical payload.
pub struct Envelope {
    action: wire::Action,
    now: u64,
    identity: Vec<u8>,
}
// Only the action is canonical; receipt time and prepared transport identity
// remain transient, exactly as the source dispatch contract requires.
impl serde::Serialize for Envelope {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> core::result::Result<S::Ok, S::Error> {
        serde::Serialize::serialize(&self.action, serializer)
    }
}
impl Identify for Envelope {
    fn request(&self) -> Request<'_> {
        Request {
            caller: self.action.caller,
            now: self.now,
            metadata: self.action.command.as_ref().map(|c| &c.metadata),
            identity: &self.identity,
        }
    }
}
struct State {
    owner: Principal,
    counts: [u64; 5],
    total: u64,
    last_caller: Option<Principal>,
}
pub struct Work {
    state: RefCell<State>,
}
impl Work {
    pub fn new(owner: Principal) -> Rc<Self> {
        Rc::new(Self {
            state: RefCell::new(State {
                owner,
                counts: [0; 5],
                total: 0,
                last_caller: None,
            }),
        })
    }
}
pub struct Plan {
    counts: [u64; 5],
    total: u64,
    caller: Principal,
}
impl Prepare<Envelope> for Work {
    type Error = wire::BusinessError;
    type Plan = Plan;
    fn prepare(&self, e: &Envelope) -> Result<core::result::Result<Plan, Self::Error>> {
        use wire::BusinessError as Error;
        if e.action.caller != self.state.borrow().owner {
            return Ok(Err(Error::Unauthorized));
        }
        let Some(command) = &e.action.command else {
            return Ok(Err(Error::Unauthorized));
        };
        let Some(units) = command.units.try_to_u64() else {
            return Ok(Err(Error::InvalidUnits));
        };
        if !(1..=1_000_000).contains(&units) {
            return Ok(Err(Error::InvalidUnits));
        }
        let Some(total) = self.state.borrow().total.checked_add(units) else {
            return Ok(Err(Error::InvalidUnits));
        };
        let mut counts = self.state.borrow().counts;
        let index = match command.kind {
            wire::Kind::Open => 0,
            wire::Kind::Reserve => 1,
            wire::Kind::Deliver => 2,
            wire::Kind::Close => 3,
            wire::Kind::Audit => 4,
        };
        let Some(next) = counts[index].checked_add(1) else {
            return Ok(Err(Error::InvalidUnits));
        };
        counts[index] = next;
        Ok(Ok(Plan {
            counts,
            total,
            caller: e.action.caller,
        }))
    }
}
impl Commit<Envelope> for Work {
    fn commit(&self, plan: Plan, _: u64, _: &CommitToken) -> Result<()> {
        let mut state = self.state.borrow_mut();
        state.counts = plan.counts;
        state.total = plan.total;
        state.last_caller = Some(plan.caller);
        Ok(())
    }
}
pub struct Commands {
    chain: Rc<hrrt_rechain::Runtime>,
    replay: Rc<Idempotency>,
    work: Rc<Work>,
    coordinator: Rc<hrrt_takt::coordination::Coordinator>,
    reactor: Rc<hrrt_reactor::Reactor>,
    cleanup: Rc<cleanup::Cleanup>,
    canister: Principal,
}
impl Commands {
    pub fn new(
        chain: Rc<hrrt_rechain::Runtime>,
        replay: Rc<Idempotency>,
        work: Rc<Work>,
        coordinator: Rc<hrrt_takt::coordination::Coordinator>,
        reactor: Rc<hrrt_reactor::Reactor>,
        cleanup: Rc<cleanup::Cleanup>,
        canister: Principal,
    ) -> Self {
        Self {
            chain,
            replay,
            work,
            coordinator,
            reactor,
            cleanup,
            canister,
        }
    }
}
impl Commands {
    pub fn retained(&self) -> Result<cdk_rsx::wire::Nat> {
        Ok(self.replay.retained_count()?.into())
    }
    pub fn next_expiry(&self) -> Result<Option<u64>> {
        self.replay.next_expiry()
    }
    pub fn cleanup_handle(&self) -> Rc<cleanup::Cleanup> {
        self.cleanup.clone()
    }
}
impl Commands {
    pub fn dispatch(
        &self,
        caller: Principal,
        now: u64,
        command: wire::Command,
    ) -> Result<wire::DispatchResult> {
        let action = wire::Action {
            caller,
            timestamp: now.into(),
            command: Some(command),
        };
        let identity = hrrt_takt::encode_message(&action.command)
            .map_err(|_| hrrt_common::Error::InvalidInput("encode replay identity"))?;
        let envelope = Envelope {
            action,
            now,
            identity,
        };
        let result = self.chain.dispatch::<Business, _>(
            &envelope,
            &self.replay.with(self.work.as_ref()),
            now,
            |envelope, block| {
                let command = envelope.action.command.as_ref().expect("business action");
                if command.kind == wire::Kind::Audit && !command.topic.is_empty() {
                    let payload = hrrt_takt::encode_message(&command.job)
                        .map_err(|_| hrrt_common::Error::InvalidInput("encode audit notice"))?;
                    self.coordinator.publish(
                        0,
                        block,
                        [hrrt_takt::coordination::Publication {
                            key: command.topic.clone(),
                            payload,
                        }],
                        self.reactor.origin(caller, envelope.identity.clone()),
                    )?;
                }
                Ok(())
            },
        )?;
        self.cleanup.changed(self.replay.next_expiry()?);
        Ok(convert(result))
    }
    pub fn collect(
        &self,
        now: u64,
    ) -> Result<hrrt_rechain::DispatchResult<ReplayError<wire::BusinessError>>> {
        let envelope = MaintenanceAction {
            caller: self.canister,
            now,
        };
        let guard = PruneOnly {
            canister: self.canister,
        };
        self.chain
            .dispatch::<Maintenance, _>(&envelope, &self.replay.with(guard), now, |_, _| Ok(()))
    }
}
struct PruneOnly {
    canister: Principal,
}
impl Prepare<MaintenanceAction> for PruneOnly {
    type Error = wire::BusinessError;
    type Plan = ();
    fn prepare(&self, e: &MaintenanceAction) -> Result<core::result::Result<(), Self::Error>> {
        Ok(if e.caller == self.canister {
            Ok(())
        } else {
            Err(wire::BusinessError::Unauthorized)
        })
    }
}
impl Commit<MaintenanceAction> for PruneOnly {
    fn commit(&self, _: (), _: u64, _: &CommitToken) -> Result<()> {
        Ok(())
    }
}
fn convert(
    value: hrrt_rechain::DispatchResult<ReplayError<wire::BusinessError>>,
) -> wire::DispatchResult {
    use hrrt_rechain::{DispatchError as D, LibraryError as L, idempotency::Error as I};
    use wire::{DispatchError as E, LibraryError as W, TransactionError as T};
    match value {
        Ok(id) => Ok(id.into()),
        Err(D::App(ReplayError::Idempotency(I::DuplicateOf(id)))) => Ok(id.into()),
        Err(D::App(ReplayError::App(e))) => Err(E::App(e)),
        Err(D::App(ReplayError::Idempotency(e))) => {
            Err(E::App(wire::BusinessError::Transaction(match e {
                I::DuplicateOf(id) => T::DuplicateOf(id.into()),
                I::TooOld => T::TooOld,
                I::CreatedInFuture { ledger_time } => T::CreatedInFuture {
                    ledger_time: ledger_time.into(),
                },
                I::TransactionExpired { ledger_time } => T::TransactionExpired {
                    ledger_time: ledger_time.into(),
                },
                I::CreatedAtTimeRequired => T::CreatedAtTimeRequired,
                I::Capacity { max_records } => T::IdempotencyCapacityExceeded {
                    max_records: max_records.into(),
                },
            })))
        }
        Err(D::Rechain(e)) => Err(E::Rechain(match e {
            L::UnknownChain(_) => W::StorageUnavailable,
            L::StorageFull => W::StorageFull,
            L::PayloadEncodingFailed(e) => W::PayloadEncodingFailed(e),
            L::TransactionTooLarge {
                actual_bytes,
                max_bytes,
            } => W::TransactionTooLarge {
                actual_bytes: actual_bytes.into(),
                max_bytes: max_bytes.into(),
            },
        })),
    }
}
pub fn chains() -> [hrrt_rechain::ChainConfig<'static>; 2] {
    use hrrt_rechain::{ChainConfig, Limits};
    [
        ChainConfig::of::<Business>(
            "work",
            "Five benchmark actions, committed once",
            Limits::default(),
        ),
        ChainConfig::of::<Maintenance>(
            "maintenance",
            "Bounded fingerprint pruning",
            Limits {
                record: false,
                ..Default::default()
            },
        ),
    ]
}

#[cfg(test)]
mod tests;
