//! Source fourcans work reducer and its one bound dispatch composition.
use cdk_rsx_rechain::cleanup;
pub mod memory;
use cdk_rsx_store::{
    Access, ModuleRef, Scope,
    binding::{Memory as Binding, MemoryView},
};
pub mod selectors;
use crate::wire;
use cdk_rsx::Principal;
use cdk_rsx_common::Result;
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
        Ok(Rc::new(Self { state }))
    }
    pub fn view<'a, A: Access>(&'a self, access: &'a A) -> WorkView<'a, A> {
        WorkView {
            state: self.state.view(access),
        }
    }
}
pub struct Plan {
    counts: [u64; 5],
    total: u64,
    caller: Principal,
}
impl<A: Access> Prepare<Envelope<'_>> for WorkView<'_, A> {
    type Error = wire::BusinessError;
    type Plan = Plan;
    fn prepare(&self, e: &Envelope<'_>) -> Result<core::result::Result<Plan, Self::Error>> {
        use wire::BusinessError as Error;
        let state = self.state.read()?;
        if e.action.caller != state.owner {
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
        let Some(total) = state.total.checked_add(units) else {
            return Ok(Err(Error::InvalidUnits));
        };
        let mut counts = state.counts;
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
impl Commit<Envelope<'_>> for WorkView<'_, Scope<'_>> {
    fn commit(&self, plan: Plan, _: u64, _: &CommitToken) -> Result<()> {
        let mut state = self.state.write()?;
        state.counts = plan.counts;
        state.total = plan.total;
        state.has_last_caller = true;
        state.last_caller = plan.caller;
        Ok(())
    }
}
pub struct Commands {
    chain: Rc<cdk_rsx_rechain::Runtime>,
    replay: Rc<Idempotency>,
    work: Rc<Work>,
    coordinator: Rc<cdk_rsx_takt::coordination::Coordinator>,
    reactor: Rc<cdk_rsx_reactor::Reactor>,
    cleanup: Rc<cleanup::Cleanup>,
    canister: Principal,
}
impl Commands {
    pub fn new(
        chain: Rc<cdk_rsx_rechain::Runtime>,
        replay: Rc<Idempotency>,
        work: Rc<Work>,
        coordinator: Rc<cdk_rsx_takt::coordination::Coordinator>,
        reactor: Rc<cdk_rsx_reactor::Reactor>,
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
            .map_err(|_| cdk_rsx_common::Error::InvalidInput("encode replay identity"))?;
        #[cfg(not(feature = "tripwire-workload"))]
        let identity = cdk_rsx_takt::encode_message(&action.command)
            .map_err(|_| cdk_rsx_common::Error::InvalidInput("encode replay identity"))?;
        let envelope = Envelope {
            action,
            now,
            identity,
        };
        let result = self
            .commands
            .chain
            .view(self.access)
            .dispatch::<Business, _>(
                &envelope,
                &self
                    .commands
                    .replay
                    .view(self.access)
                    .with(self.commands.work.view(self.access)),
                now,
                |envelope, block| {
                    let command = envelope.action.command.as_ref().expect("business action");
                    if command.kind == wire::Kind::Audit && !command.topic.is_empty() {
                        let payload = cdk_rsx_takt::encode_message(&command.job).map_err(|_| {
                            cdk_rsx_common::Error::InvalidInput("encode audit notice")
                        })?;
                        self.commands.coordinator.view(self.access).publish(
                            0,
                            block,
                            [cdk_rsx_takt::coordination::Publication {
                                key: command.topic.to_vec(),
                                payload,
                            }],
                            self.commands
                                .reactor
                                .view(self.access)
                                .origin(caller, envelope.identity.clone()),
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
            L::RecordTransformFailed(e) => W::RecordTransformFailed(e),
            L::ReadTransformFailed(e) => W::ReadTransformFailed(e),
            L::BlindingKeyUnavailable => W::BlindingKeyUnavailable,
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
