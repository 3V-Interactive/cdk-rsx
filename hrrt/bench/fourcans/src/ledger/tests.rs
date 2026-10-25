use super::*;
use hrrt_takt::coordination;
struct Services {
    commands: Commands,
    select: selectors::Selectors,
    chain: Rc<hrrt_rechain::Runtime>,
}
fn setup() -> Result<Services> {
    let scheduler = hrrt_reactor::scheduler::Scheduler::new(Default::default())?;
    let canister = Principal::from_slice(&[1, 1]);
    let reactor = hrrt_reactor::Reactor::new(
        Default::default(),
        hrrt_reactor::Runtime::new(canister, 1, scheduler.clone())?,
    )?;
    let coordinator =
        coordination::Coordinator::new(reactor.clone(), coordination::Runtime::new(scheduler));
    let chain = hrrt_rechain::Runtime::new(&chains())?;
    let work = Work::new(Principal::anonymous());
    Ok(Services {
        commands: Commands::new(
            chain.clone(),
            Idempotency::new(0, 100_000)?,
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
            s.commands
                .dispatch(Principal::anonymous(), 100, command(kind))?,
            Ok((n as u64).into())
        );
        assert_eq!(
            s.commands
                .dispatch(Principal::anonymous(), 1001, command(kind))?,
            Ok((n as u64).into())
        );
    }
    assert_eq!(s.select.total()?, cdk_rsx::wire::Nat::from(25u8));
    assert_eq!(s.commands.retained()?, cdk_rsx::wire::Nat::from(5u32));
    let counts = s.select.counts()?;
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
        s.commands.dispatch(
            Principal::management_canister(),
            100,
            command(wire::Kind::Open)
        )?,
        Err(wire::DispatchError::App(wire::BusinessError::Unauthorized))
    );
    let mut invalid = command(wire::Kind::Open);
    invalid.units = 0u32.into();
    assert_eq!(
        s.commands.dispatch(Principal::anonymous(), 100, invalid)?,
        Err(wire::DispatchError::App(wire::BusinessError::InvalidUnits))
    );
    assert_eq!(s.commands.retained()?, cdk_rsx::wire::Nat::from(5u32));
    assert_eq!(s.chain.stats(0)?.unwrap().next_index, 5);
    s.commands
        .collect(100 + hrrt_rechain::idempotency::WINDOW_NANOS)?
        .expect("private cleanup succeeds");
    assert_eq!(s.commands.retained()?, cdk_rsx::wire::Nat::from(0u8));
    assert_eq!(s.select.total()?, cdk_rsx::wire::Nat::from(25u8));
    assert_eq!(s.chain.stats(1)?.unwrap().local_records, 0);
    assert_eq!(s.select.total()?, cdk_rsx::wire::Nat::from(25u8));
    assert_eq!(s.select.last_caller()?, Some(Principal::anonymous()));
    Ok(())
}

#[test]
fn prepared_identity_is_not_an_extra_canonical_action_field() {
    let action = wire::Action {
        caller: Principal::anonymous(),
        timestamp: 100u64.into(),
        command: Some(command(wire::Kind::Open)),
    };
    let expected = hrrt_rechain::block::encode(&action).unwrap();
    let prepared = Envelope {
        action,
        now: 999,
        identity: vec![9; 100],
    };
    assert_eq!(hrrt_rechain::block::encode(&prepared).unwrap(), expected);
    let decoded: wire::Action = hrrt_rechain::block::decode(&expected).unwrap();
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
    let bytes = hrrt_rechain::block::encode(&action).unwrap();
    let decoded: wire::Action = hrrt_rechain::block::decode(&bytes).unwrap();
    assert_eq!(decoded.command.as_ref().unwrap().job.try_to_u64(), Some(2));
    assert_eq!(decoded.timestamp.try_to_u64(), Some(100));
    assert_eq!(hrrt_rechain::block::encode(&decoded).unwrap(), bytes);
    let mut suffix = bytes;
    suffix.push(0);
    assert!(hrrt_rechain::block::decode::<wire::Action>(&suffix).is_err());
}

#[test]
fn oversized_wire_units_keep_the_reducer_domain_rejection() -> Result<()> {
    let s = setup()?;
    let mut command = command(wire::Kind::Open);
    command.units = cdk_rsx::wire::Nat::from_le_bytes(vec![255; 33]).unwrap();
    let bytes = hrrt_takt::encode_message(&command).unwrap();
    let decoded = hrrt_takt::decode_message(&bytes).unwrap();
    assert_eq!(
        s.commands.dispatch(Principal::anonymous(), 100, decoded)?,
        Err(wire::DispatchError::App(wire::BusinessError::InvalidUnits))
    );
    assert_eq!(s.select.total()?, cdk_rsx::wire::Nat::from(0u64));
    Ok(())
}
