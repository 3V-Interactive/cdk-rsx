use super::*;
use cdk_rsx_store::{Actor, ChildSlot, MemoryKey, ModuleMemory, Scope, Store};
use cdk_rsx_takt::coordination;
struct Root;
cdk_rsx_store::module_children! {struct Children{
    chain:ChildSlot<cdk_rsx_rechain::memory::Memory>,
    replay:ChildSlot<cdk_rsx_rechain::idempotency::memory::Memory>,
    work:ChildSlot<memory::Memory>,
    runtime:ChildSlot<cdk_rsx_reactor::memory::RuntimeMemory>,
    reactor:ChildSlot<cdk_rsx_reactor::memory::ReactorMemory>,
}}
const KEY: MemoryKey<Root> = unsafe { MemoryKey::new() };
const ABI: cdk_rsx_memory_abi::Physical =
    cdk_rsx_memory_abi::physical::<cdk_rsx_store::PhysicalModule<Root>>();
unsafe impl ModuleMemory for Root {
    type Data = ();
    type Children = Children;
    const CONTRACT: [u8; 32] = cdk_rsx_memory_abi::semantic_source(
        "fourcans/ledger-test-root/v1",
        &[include_str!("tests.rs")],
    );
    fn physical_contract() -> [u8; 32] {
        ABI.digest()
    }
}
struct Services {
    actor: Actor<Root>,
    commands: Commands,
    select: selectors::Selectors,
    chain: Rc<cdk_rsx_rechain::Runtime>,
}
impl Services {
    fn with<R>(&self, run: impl for<'s> FnOnce(&Scope<'s>) -> Result<R>) -> Result<R> {
        self.actor.with(|cx, _| Ok(run(cx)))?
    }
}
fn setup() -> Result<Services> {
    let scheduler = cdk_rsx_reactor::scheduler::Scheduler::new(Default::default())?;
    let canister = Principal::from_slice(&[1, 1]);
    let store = Store::default();
    let actor = store.install(&KEY, |cx| {
        let root = cx.create(&KEY, ())?;
        let children = root.reference().children(cx, &KEY)?;
        children
            .chain
            .attach(cx, cdk_rsx_rechain::memory::new(cx, &chains()).unwrap())?;
        children.replay.attach(
            cx,
            cdk_rsx_rechain::idempotency::memory::new(cx, 0, 100_000).unwrap(),
        )?;
        children
            .work
            .attach(cx, memory::new(cx, Principal::anonymous()).unwrap())?;
        children.runtime.attach(
            cx,
            cdk_rsx_reactor::memory::new_runtime(cx, canister, 1).unwrap(),
        )?;
        children.reactor.attach(
            cx,
            cdk_rsx_reactor::memory::new(cx, Default::default()).unwrap(),
        )?;
        drop(children);
        Ok(root)
    })?;
    let (reactor, chain, replay, work) = actor.read(|cx, root| {
        let children = root.children(cx, &KEY)?;
        let runtime = cdk_rsx_reactor::Runtime::bind(
            cx,
            children.runtime.reference(cx)?.unwrap(),
            canister,
            1,
            scheduler.clone(),
        )
        .unwrap();
        Ok((
            cdk_rsx_reactor::Reactor::bind(
                cx,
                children.reactor.reference(cx)?.unwrap(),
                Default::default(),
                runtime,
            )
            .unwrap(),
            cdk_rsx_rechain::Runtime::bind(cx, children.chain.reference(cx)?.unwrap(), &chains())
                .unwrap(),
            Idempotency::bind(cx, children.replay.reference(cx)?.unwrap(), 0, 100_000).unwrap(),
            Work::bind(cx, children.work.reference(cx)?.unwrap()).unwrap(),
        ))
    })?;
    let coordinator =
        coordination::Coordinator::new(reactor.clone(), coordination::Runtime::new(scheduler));
    Ok(Services {
        actor,
        commands: Commands::new(
            chain.clone(),
            replay,
            work.clone(),
            coordinator,
            reactor,
            Rc::new(cleanup::Cleanup::default()),
            canister,
        ),
        select: selectors::Selectors::new(work),
        chain,
    })
}
fn command(kind: wire::Kind) -> wire::Command {
    wire::Command {
        kind,
        run: 1u32.into(),
        job: 2u32.into(),
        units: 5u32.into(),
        topic: vec![],
        metadata: wire::Metadata {
            memo: Some(vec![kind as u8]),
            created_at_time: Some(100),
            expire_at: Some(1000),
        },
    }
}
#[test]
fn five_actions_replay_rejection_and_cleanup_preserve_owner_boundary() -> Result<()> {
    let s = setup()?;
    s.with(|scope| {
        let commands = s.commands.view(scope);
        let select = s.select.view(scope);
        let chain = s.chain.view(scope);

        for (n, kind) in [
            wire::Kind::Open,
            wire::Kind::Reserve,
            wire::Kind::Deliver,
            wire::Kind::Close,
            wire::Kind::Audit,
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(
                commands.dispatch(Principal::anonymous(), 100, command(kind).as_ref())?,
                Ok((n as u64).into())
            );
            assert_eq!(
                commands.dispatch(Principal::anonymous(), 1001, command(kind).as_ref())?,
                Ok((n as u64).into())
            );
        }
        assert_eq!(select.total()?, cdk_rsx::wire::Nat::from(25u8));
        assert_eq!(commands.retained()?, cdk_rsx::wire::Nat::from(5u32));
        let counts = select.counts()?;
        assert_eq!(
            counts,
            wire::Counts {
                open: 1u32.into(),
                reserve: 1u32.into(),
                deliver: 1u32.into(),
                close: 1u32.into(),
                audit: 1u32.into()
            }
        );
        assert_eq!(
            commands.dispatch(
                Principal::management_canister(),
                100,
                command(wire::Kind::Open).as_ref()
            )?,
            Err(wire::DispatchError::App(wire::BusinessError::Unauthorized))
        );
        let mut invalid = command(wire::Kind::Open);
        invalid.units = 0u32.into();
        assert_eq!(
            commands.dispatch(Principal::anonymous(), 100, invalid.as_ref())?,
            Err(wire::DispatchError::App(wire::BusinessError::InvalidUnits))
        );
        assert_eq!(commands.retained()?, cdk_rsx::wire::Nat::from(5u32));
        assert_eq!(chain.stats(0)?.unwrap().next_index, 5);
        commands
            .collect(100 + cdk_rsx_rechain::idempotency::WINDOW_NANOS)?
            .expect("private cleanup succeeds");
        assert_eq!(commands.retained()?, cdk_rsx::wire::Nat::from(0u8));
        assert_eq!(select.total()?, cdk_rsx::wire::Nat::from(25u8));
        assert_eq!(chain.stats(1)?.unwrap().local_records, 0);
        assert_eq!(select.total()?, cdk_rsx::wire::Nat::from(25u8));
        assert_eq!(select.last_caller()?, Some(Principal::anonymous()));
        Ok(())
    })
}

#[test]
fn prepared_identity_is_not_an_extra_canonical_action_field() {
    let action = wire::Action {
        caller: Principal::anonymous(),
        timestamp: 100u64.into(),
        command: Some(command(wire::Kind::Open)),
    };
    let expected = cdk_rsx_rechain::block::encode(&action).unwrap();
    let prepared = Envelope {
        action: action.as_ref(),
        now: 999,
        identity: vec![9; 100],
    };
    assert_eq!(cdk_rsx_rechain::block::encode(&prepared).unwrap(), expected);
    let decoded: wire::Action = cdk_rsx_rechain::block::decode(&expected).unwrap();
    assert_eq!(decoded.timestamp, cdk_rsx::wire::Int::from(100u64));
    assert_eq!(
        decoded.command.unwrap().units,
        cdk_rsx::wire::Nat::from(5u32)
    );
}

#[test]
fn canonical_wire_action_preserves_fields_and_rejects_noncanonical_suffix() {
    let action = wire::Action {
        caller: Principal::anonymous(),
        timestamp: 100u64.into(),
        command: Some(command(wire::Kind::Open)),
    };
    let bytes = cdk_rsx_rechain::block::encode(&action).unwrap();
    let decoded: wire::Action = cdk_rsx_rechain::block::decode(&bytes).unwrap();
    assert_eq!(decoded.command.as_ref().unwrap().job.try_to_u64(), Some(2));
    assert_eq!(decoded.timestamp.try_to_u64(), Some(100));
    assert_eq!(cdk_rsx_rechain::block::encode(&decoded).unwrap(), bytes);
    let mut suffix = bytes;
    suffix.push(0);
    assert!(cdk_rsx_rechain::block::decode::<wire::Action>(&suffix).is_err());
}

#[test]
fn oversized_wire_units_keep_the_reducer_domain_rejection() -> Result<()> {
    let s = setup()?;
    s.with(|scope| {
        let commands = s.commands.view(scope);
        let select = s.select.view(scope);

        let mut command = command(wire::Kind::Open);
        command.units = cdk_rsx::wire::Nat::from_le_bytes(vec![255; 33]).unwrap();
        let bytes = cdk_rsx_takt::encode_message(&command).unwrap();
        let decoded: wire::Command = cdk_rsx_takt::decode_message(&bytes).unwrap();
        assert_eq!(
            commands.dispatch(Principal::anonymous(), 100, decoded.as_ref())?,
            Err(wire::DispatchError::App(wire::BusinessError::InvalidUnits))
        );
        assert_eq!(select.total()?, cdk_rsx::wire::Nat::from(0u64));
        Ok(())
    })
}

#[test]
fn native_record_errors_preserve_their_distinct_wire_outcomes() {
    use crate::wire::{DispatchError as E, LibraryError as W};
    use cdk_rsx_rechain::{DispatchError as D, LibraryError as L};
    for (native, expected) in [
        (
            L::RecordTransformFailed("refused record".into()),
            W::RecordTransformFailed("refused record".into()),
        ),
        (
            L::ReadTransformFailed("refused disclosure".into()),
            W::ReadTransformFailed("refused disclosure".into()),
        ),
        (L::BlindingKeyUnavailable, W::BlindingKeyUnavailable),
    ] {
        let actual = convert(Err(D::Rechain(native)));
        assert_eq!(actual, Err(E::Rechain(expected)));
        let bytes = cdk_rsx_rechain::block::encode(&actual).unwrap();
        assert_eq!(
            cdk_rsx_rechain::block::decode::<crate::wire::DispatchResult>(&bytes).unwrap(),
            actual
        );
    }
}
