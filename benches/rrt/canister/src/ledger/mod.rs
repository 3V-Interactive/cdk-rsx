//! Source fourcans work reducer and its one bound dispatch composition.
use cdk_rsx_rechain::cleanup;
#[cfg(not(feature = "nested-owners"))]
pub mod memory;
#[cfg(feature = "nested-owners")]
mod nested;
#[cfg(feature = "recorded-owner")]
use cdk_rsx_rechain::reducer::recorded;
#[cfg(feature = "recorded-owner")]
use cdk_rsx_store::reducer::pure;
use cdk_rsx_store::{
    Access, ModuleRef, Scope,
    binding::{Memory as Binding, MemoryView},
};
#[cfg(feature = "nested-owners")]
pub use nested::memory;
pub mod selectors;
use crate::wire;
use cdk_rsx::Principal;
use cdk_rsx_reactor::Result;
use cdk_rsx_rechain::{
    Commit, CommitToken, Prepare,
    idempotency::{Idempotency, Identify, ReplayError, Request},
};
use std::rc::Rc;
pub struct Business<'a>(std::marker::PhantomData<&'a ()>);
impl<'a> cdk_rsx_rechain::Chain for Business<'a> {
    const ID: u8 = 0;
    type Action = Envelope<'a>;
    #[cfg(feature = "tripwire-workload")]
    fn record(
        action: &Envelope<'a>,
        _: &cdk_rsx_rechain::RecordContext,
        _: &[u8],
    ) -> core::result::Result<cdk_rsx_rechain::RecordedPayload, String> {
        crate::protocol::encode_prepared_action(&action.action, &action.identity)
            .map(cdk_rsx_rechain::RecordedPayload::new)
            .map_err(|error| error.to_string())
    }
}
struct Maintenance;
impl cdk_rsx_rechain::Chain for Maintenance {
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
pub struct Envelope<'a> {
    action: wire::ActionRef<'a>,
    now: u64,
    identity: Vec<u8>,
}
// Only the action is canonical; receipt time and prepared transport identity
// remain transient, exactly as the source dispatch contract requires.
impl serde::Serialize for Envelope<'_> {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> core::result::Result<S::Ok, S::Error> {
        serde::Serialize::serialize(&self.action, serializer)
    }
}
impl Identify for Envelope<'_> {
    fn request(&self) -> Request<'_> {
        Request {
            caller: self.action.caller,
            now: self.now,
            metadata: self.action.command.as_ref().map(|c| c.metadata),
            identity: &self.identity,
        }
    }
}
pub struct Work {
    state: Binding<memory::Memory>,
    #[cfg(feature = "nested-owners")]
    summaries: nested::Summaries,
}
pub struct WorkView<'a, A: Access> {
    state: MemoryView<'a, A, memory::Memory>,
}
impl Work {
    pub fn bind(access: &impl Access, reference: ModuleRef<memory::Memory>) -> Result<Rc<Self>> {
        let state = memory::bind(reference);
        {
            let view = state.view(access);
            drop(view.read()?);
        }
        Ok(Rc::new(Self {
            state,
            #[cfg(feature = "nested-owners")]
            summaries: nested::Summaries::bind(reference, access)?,
        }))
    }
    pub fn view<'a, A: Access>(&'a self, access: &'a A) -> WorkView<'a, A> {
        WorkView {
            state: self.state.view(access),
        }
    }
}
// Every control executes these same decisions, in order, before any write.
type Decision<T> = core::result::Result<T, wire::BusinessError>;

fn authorize(owner: Principal, e: &Envelope<'_>) -> Decision<Principal> {
    if e.action.caller != owner || e.action.command.is_none() {
        return Err(wire::BusinessError::Unauthorized);
    }
    Ok(e.action.caller)
}

fn total(previous: u64, e: &Envelope<'_>) -> Decision<u64> {
    use wire::BusinessError::{InvalidUnits, Unauthorized};
    let command = e.action.command.as_ref().ok_or(Unauthorized)?;
    let units = command.units.try_to_u64().ok_or(InvalidUnits)?;
    if !(1..=1_000_000).contains(&units) {
        return Err(InvalidUnits);
    }
    previous.checked_add(units).ok_or(InvalidUnits)
}

fn counts(mut previous: [u64; 5], e: &Envelope<'_>) -> Decision<[u64; 5]> {
    use wire::BusinessError::{InvalidUnits, Unauthorized};
    let command = e.action.command.as_ref().ok_or(Unauthorized)?;
    let index = match command.kind {
        wire::Kind::Open => 0,
        wire::Kind::Reserve => 1,
        wire::Kind::Deliver => 2,
        wire::Kind::Close => 3,
        wire::Kind::Audit => 4,
    };
    previous[index] = previous[index].checked_add(1).ok_or(InvalidUnits)?;
    Ok(previous)
}

#[cfg(not(feature = "nested-owners"))]
pub struct Plan {
    counts: [u64; 5],
    total: u64,
    caller: Principal,
}

#[cfg(not(feature = "nested-owners"))]
fn decide(state: &memory::v1::Data, e: &Envelope<'_>) -> Decision<Plan> {
    Ok(Plan {
        caller: authorize(state.owner, e)?,
        total: total(state.total, e)?,
        counts: counts(state.counts, e)?,
    })
}

#[cfg(not(feature = "nested-owners"))]
fn apply(state: &mut memory::v1::Data, plan: Plan) {
    state.counts = plan.counts;
    state.total = plan.total;
    state.has_last_caller = true;
    state.last_caller = plan.caller;
}

#[cfg(not(feature = "recorded-owner"))]
impl<A: Access> Prepare<Envelope<'_>, CommitToken> for WorkView<'_, A> {
    type Error = wire::BusinessError;
    type Plan = Plan;
    fn prepare(&self, e: &Envelope<'_>) -> Result<Decision<Plan>> {
        Ok(decide(&*self.state.read()?, e))
    }
}
#[cfg(not(feature = "recorded-owner"))]
impl Commit<Envelope<'_>, CommitToken> for WorkView<'_, Scope<'_>> {
    fn commit(&self, plan: Self::Plan, _: &CommitToken) -> Result<()> {
        apply(&mut *self.state.write()?, plan);
        Ok(())
    }
}
pub struct Commands {
    chain: Rc<cdk_rsx_rechain::Runtime>,
    replay: Rc<Idempotency>,
    work: Rc<Work>,
    coordinator: Rc<cdk_rsx_takt::coordination::Coordinator>,
    cleanup: Rc<cleanup::Cleanup>,
    canister: Principal,
}
impl Commands {
    pub fn new(
        chain: Rc<cdk_rsx_rechain::Runtime>,
        replay: Rc<Idempotency>,
        work: Rc<Work>,
        coordinator: Rc<cdk_rsx_takt::coordination::Coordinator>,
        cleanup: Rc<cleanup::Cleanup>,
        canister: Principal,
    ) -> Self {
        Self {
            chain,
            replay,
            work,
            coordinator,
            cleanup,
            canister,
        }
    }
}
pub struct CommandsView<'a, A: Access> {
    commands: &'a Commands,
    access: &'a A,
}
impl Commands {
    pub fn view<'a, A: Access>(&'a self, access: &'a A) -> CommandsView<'a, A> {
        CommandsView {
            commands: self,
            access,
        }
    }
    pub fn cleanup_handle(&self) -> Rc<cleanup::Cleanup> {
        self.cleanup.clone()
    }
}
impl<A: Access> CommandsView<'_, A> {
    pub fn retained(&self) -> Result<cdk_rsx::wire::Nat> {
        Ok(self
            .commands
            .replay
            .view(self.access)
            .retained_count()?
            .into())
    }
    pub fn next_expiry(&self) -> Result<Option<u64>> {
        self.commands.replay.view(self.access).next_expiry()
    }
    pub fn cleanup_handle(&self) -> Rc<cleanup::Cleanup> {
        self.commands.cleanup.clone()
    }
}
impl CommandsView<'_, Scope<'_>> {
    pub fn dispatch(
        &self,
        caller: Principal,
        now: u64,
        command: wire::CommandRef<'_>,
    ) -> Result<wire::DispatchResult> {
        let timestamp = wire::NatBytes::new(now);
        let action = wire::ActionRef {
            caller,
            timestamp: wire::IntRef(false, timestamp.as_ref()),
            command: Some(command),
        };
        #[cfg(feature = "tripwire-workload")]
        let identity = crate::protocol::encode_command_option(&action.command)
            .map_err(|_| cdk_rsx_reactor::Error::InvalidInput("encode replay identity"))?;
        #[cfg(not(feature = "tripwire-workload"))]
        let identity = cdk_rsx_takt::encode_message(&action.command)
            .map_err(|_| cdk_rsx_reactor::Error::InvalidInput("encode replay identity"))?;
        let envelope = Envelope {
            action,
            now,
            identity,
        };
        let work = self.commands.work.view(self.access);
        #[cfg(not(feature = "recorded-owner"))]
        let reducer = work;
        #[cfg(all(feature = "recorded-owner", not(feature = "nested-owners")))]
        let reducer = recorded::<Business<'_>, _>(pure(work.state, decide, apply));
        #[cfg(feature = "nested-owners")]
        let reducer = recorded::<Business<'_>, _>((
            pure(
                work.state,
                |data, e| authorize(data.owner, e),
                |data, caller| {
                    data.has_last_caller = true;
                    data.last_caller = caller;
                },
            ),
            self.commands.work.summaries.changes(self.access),
        ));
        let result = self
            .commands
            .chain
            .view(self.access)
            .dispatch::<Business, _>(
                &envelope,
                &self.commands.replay.view(self.access).with(reducer),
                now,
                |envelope, block| {
                    let command = envelope.action.command.as_ref().expect("business action");
                    if command.kind == wire::Kind::Audit && !command.topic.is_empty() {
                        let payload = cdk_rsx_takt::encode_message(&command.job).map_err(|_| {
                            cdk_rsx_reactor::Error::InvalidInput("encode audit notice")
                        })?;
                        self.commands.coordinator.view(self.access).publish(
                            0,
                            block,
                            [cdk_rsx_takt::coordination::Publication {
                                key: command.topic.to_vec(),
                                payload,
                            }],
                        )?;
                    }
                    Ok(())
                },
            )?;
        self.commands
            .cleanup
            .changed(self.commands.replay.view(self.access).next_expiry()?);
        Ok(convert(result))
    }
    pub fn collect(
        &self,
        now: u64,
    ) -> Result<cdk_rsx_rechain::DispatchResult<ReplayError<wire::BusinessError>>> {
        let envelope = MaintenanceAction {
            caller: self.commands.canister,
            now,
        };
        let guard = PruneOnly {
            canister: self.commands.canister,
        };
        self.commands
            .chain
            .view(self.access)
            .dispatch::<Maintenance, _>(
                &envelope,
                &self.commands.replay.view(self.access).with(guard),
                now,
                |_, _| Ok(()),
            )
    }
}
struct PruneOnly {
    canister: Principal,
}
impl Prepare<MaintenanceAction, CommitToken> for PruneOnly {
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
impl Commit<MaintenanceAction, CommitToken> for PruneOnly {
    fn commit(&self, _: Self::Plan, _: &CommitToken) -> Result<()> {
        Ok(())
    }
}
fn convert(
    value: cdk_rsx_rechain::DispatchResult<ReplayError<wire::BusinessError>>,
) -> wire::DispatchResult {
    use cdk_rsx_rechain::{DispatchError as D, LibraryError as L, idempotency::Error as I};
    use wire::{DispatchError as E, LibraryError as W, TransactionError as T};
    match value {
        Ok(id) => Ok(id.into()),
        Err(D::App(ReplayError::Idempotency(I::DuplicateOf(id)))) => Ok(id.into()),
        Err(D::App(ReplayError::App(e))) => Err(E::App(e)),
        Err(D::App(ReplayError::Idempotency(e))) => {
            Err(E::App(wire::BusinessError::Transaction(match e {
                I::DuplicateOf(id) => T::DuplicateOf(id.into()),
                I::TooOld => T::TooOld,
                I::CreatedInFuture { ledger_time } => T::CreatedInFuture(wire::LedgerTime {
                    ledger_time: ledger_time.into(),
                }),
                I::TransactionExpired { ledger_time } => T::TransactionExpired(wire::LedgerTime {
                    ledger_time: ledger_time.into(),
                }),
                I::CreatedAtTimeRequired => T::CreatedAtTimeRequired,
                I::Capacity { max_records } => {
                    T::IdempotencyCapacityExceeded(wire::ReplayCapacity {
                        max_records: max_records.into(),
                    })
                }
            })))
        }
        Err(D::Rechain(e)) => Err(E::Rechain(match e {
            L::UnknownChain(_) => W::StorageUnavailable,
            L::StorageFull => W::StorageFull,
            L::PayloadEncodingFailed(e) => W::PayloadEncodingFailed(e),
            L::RecordTransformFailed(e) => W::RecordTransformFailed(e),
            L::ReadTransformFailed(e) => W::ReadTransformFailed(e),
            L::BlindingKeyUnavailable => W::BlindingKeyUnavailable,
            L::TransactionTooLarge {
                actual_bytes,
                max_bytes,
            } => W::TransactionTooLarge(wire::TransactionSize {
                actual_bytes: actual_bytes.into(),
                max_bytes: max_bytes.into(),
            }),
        })),
    }
}
pub fn chains() -> [cdk_rsx_rechain::ChainConfig<'static>; 2] {
    use cdk_rsx_rechain::{ChainConfig, Limits};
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
