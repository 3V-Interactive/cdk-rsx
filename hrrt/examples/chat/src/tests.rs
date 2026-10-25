//! Source business, generated-workflow and real heap-Reactor regression tests.
use super::*;
use hrrt_rechain::{ChainConfig, DispatchError, Limits, Runtime};
use std::rc::Rc;
fn setup() -> Result<(Rc<root::Root>, Principal, Principal)> {
    let owner = Principal::anonymous();
    let canister = cdk_rsx_dcid::decode(&Nat::from(200u64)).unwrap();
    Ok((make(owner, canister)?, owner, canister))
}
fn make(owner: Principal, canister: Principal) -> Result<Rc<root::Root>> {
    root::Root::new(
        owner,
        64u8.into(),
        1_000_000_000,
        10u8.into(),
        1_900_000u64.into(),
        40u8.into(),
        canister,
    )
}
fn read<T>(app: &root::Root, f: impl FnOnce(&root::Root) -> Result<T>) -> Result<T> {
    f(app)
}
fn id(canister: Principal, object: u64) -> u128 {
    chat::identity(&cdk_rsx_dcid::encode_with_id(&canister, &object.into()).unwrap()).unwrap()
}
fn apply(
    app: &root::Root,
    caller: Principal,
    now: u64,
    operation: Operation,
) -> Result<hrrt_rechain::DispatchResult<Rejection>> {
    app.rechain().dispatch::<Business, _>(
        &Action {
            caller,
            now,
            operation,
        },
        app.chat().as_ref(),
        now,
        |_, _| Ok(()),
    )
}
#[test]
fn source_authorization_duplicate_and_conflicting_nonce() -> Result<()> {
    let (app, owner, canister) = setup()?;
    let user = Principal::self_authenticating(b"user");
    let u = id(canister, 2);
    let c = id(canister, 1);
    assert!(apply(&app, owner, 1, Operation::Users(vec![(u, user)]))?.is_ok());
    assert!(apply(&app, owner, 1, Operation::Channels(vec![c]))?.is_ok());
    assert!(apply(&app, owner, 1, Operation::Members(vec![(u, c, user)]))?.is_ok());
    let command = Command {
        sender: u,
        target: c,
        nonce: 1,
        body: b"hello".to_vec().into(),
        timestamp: 1,
    };
    assert!(matches!(
        apply(
            &app,
            Principal::anonymous(),
            2,
            Operation::Deliver(command.clone())
        )?,
        Err(DispatchError::App(Rejection::NotMember))
    ));
    assert!(apply(&app, user, 2, Operation::Deliver(command.clone()))?.is_ok());
    assert!(matches!(
        apply(&app, user, 3, Operation::Deliver(command.clone()))?,
        Err(DispatchError::App(Rejection::Duplicate(1)))
    ));
    let mut changed = command;
    changed.body = b"different".to_vec().into();
    assert!(matches!(
        apply(&app, user, 4, Operation::Deliver(changed))?,
        Err(DispatchError::App(Rejection::NonceConflict))
    ));
    read(&app, |a| {
        assert_eq!(a.select().counts()?.channel_messages, Nat::from(1u8));
        assert_eq!(a.select().history(c, 0, 100)?.len(), 1);
        assert_eq!(a.select().receipt(c, u, 1)?, Some(1));
        assert!(a.select().readable(user, c)?);
        assert!(
            !a.select()
                .readable(Principal::self_authenticating(b"outsider"), c)?
        );
        Ok(())
    })
}
#[test]
fn source_exact_channel_and_direct_retention_windows() -> Result<()> {
    let (app, owner, canister) = setup()?;
    let user = Principal::self_authenticating(b"user");
    let sender = id(canister, 2);
    let recipient = id(canister, 4);
    let channel = id(canister, 1);
    apply(
        &app,
        owner,
        1,
        Operation::Users(vec![(sender, user), (recipient, user)]),
    )?
    .unwrap();
    apply(&app, owner, 1, Operation::Channels(vec![channel]))?.unwrap();
    apply(
        &app,
        owner,
        1,
        Operation::Members(vec![(sender, channel, user)]),
    )?
    .unwrap();
    for (target, limit) in [(channel, 3000), (recipient, 300)] {
        for nonce in 0..=limit {
            apply(
                &app,
                user,
                nonce as u64 + 100,
                Operation::Deliver(Command {
                    sender,
                    target,
                    nonce,
                    body: vec![9].into(),
                    timestamp: 1,
                }),
            )?
            .unwrap();
        }
        read(&app, |a| {
            let w = a.select().window_info(target)?;
            assert_eq!(w.retained, Nat::from(limit));
            assert_eq!(w.next, Nat::from(limit + 2));
            let page = a.select().history(target, 0, 1)?;
            assert_eq!(page[0].sequence, Nat::from(2u8));
            Ok(())
        })?;
    }
    read(&app, |a| {
        let counts = a.select().counts()?;
        assert_eq!(counts.evicted, Nat::from(2u8));
        assert_eq!(counts.retained_messages, Nat::from(3300u64));
        Ok(())
    })
}
#[test]
fn invalid_population_batch_has_no_partial_writes() -> Result<()> {
    let (app, owner, canister) = setup()?;
    let other = cdk_rsx_dcid::decode(&Nat::from(201u64)).unwrap();
    let result = apply(
        &app,
        owner,
        1,
        Operation::Users(vec![(id(canister, 2), owner), (id(other, 4), owner)]),
    )?;
    assert!(matches!(
        result,
        Err(DispatchError::App(Rejection::InvalidId))
    ));
    read(&app, |a| {
        assert_eq!(a.select().counts()?.users, Nat::from(0u8));
        assert_eq!(a.rechain().stats(0)?.unwrap().next_index, 0);
        Ok(())
    })
}

#[test]
fn direct_copy_retention_counts_and_duplicate_preserve_delivery_latency() -> Result<()> {
    let (app, owner, canister) = setup()?;
    let principal = Principal::self_authenticating(b"sender");
    let sender = id(canister, 2);
    let recipient = id(canister, 4);
    apply(&app, owner, 1, Operation::Users(vec![(sender, principal)]))?.unwrap();
    let mut command = Command {
        sender,
        target: recipient,
        nonce: 0,
        body: b"sender copy".to_vec().into(),
        timestamp: 1,
    };
    for nonce in 0..=300 {
        command.nonce = nonce;
        apply(&app, principal, 10, Operation::CopyDirect(command.clone()))?.unwrap();
    }
    assert_eq!(
        apply(&app, principal, 20, Operation::CopyDirect(command),)?,
        Err(DispatchError::App(Rejection::Duplicate(301)))
    );
    read(&app, |a| {
        let counts = a.select().counts()?;
        assert_eq!(counts.direct_copies, Nat::from(301u64));
        assert_eq!(counts.direct_messages, Nat::from(0u8));
        assert_eq!(counts.channel_messages, Nat::from(0u8));
        assert_eq!(counts.retained_messages, Nat::from(300u64));
        assert_eq!(counts.evicted, Nat::from(1u8));
        assert_eq!(a.select().latency()?.count, Nat::from(0u8));
        let window = a.select().window_info(sender)?;
        assert_eq!(window.next, Nat::from(302u64));
        assert_eq!(window.retained, Nat::from(300u64));
        assert_eq!(
            a.select().history(sender, 0, 1)?[0].sequence,
            Nat::from(2u8)
        );
        Ok(())
    })
}

#[test]
fn workflow_status_enforces_authority_and_expiry_before_cleanup() -> Result<()> {
    use hrrt_takt::{Context, Definition, Step};
    use workflows::send::{data as M, error};
    struct Complete;
    impl Definition for Complete {
        type Data = M::Progress;
        type Error = M::Error;
        const ID: &'static str = "chat.query-retention";
        const VERSION: u32 = 1;
        const START: u32 = 0;
        fn step(&self, _: u32, data: &Self::Data, _: &Context) -> Step<Self::Data, Self::Error> {
            Step::Succeed(data.clone())
        }
    }
    let (app, owner, canister) = setup()?;
    let sender = Principal::self_authenticating(b"sender");
    let other = Principal::self_authenticating(b"other");
    let input = M::Progress::Request(M::Request {
        caller: sender,
        canister,
        destination: canister,
        direct: false,
        sender: 2,
        target: 1,
        nonce: 1,
        body: Rc::new(b"hello".to_vec()),
        timestamp: 100,
        sequence: 7,
        failure: error(""),
    });
    let engine = app.send().engine();
    let id = engine.send(&Complete, input, 100, 32)?.unwrap();
    let expires = engine.snapshot(id)?.unwrap().expires_at.unwrap();
    assert!(matches!(
        app.send().status(sender, id, expires - 1)?,
        api::WorkflowStatus::Done { .. }
    ));
    assert!(matches!(
        app.send().status(owner, id, expires - 1)?,
        api::WorkflowStatus::Done { .. }
    ));
    assert!(matches!(
        app.send().status(other, id, expires - 1)?,
        api::WorkflowStatus::Missing
    ));
    assert!(matches!(
        app.send().status(sender, id, expires)?,
        api::WorkflowStatus::Missing
    ));
    assert!(engine.snapshot(id)?.is_some());
    Ok(())
}

#[test]
fn failed_workflow_status_preserves_exact_source_rust_text() -> Result<()> {
    let (app, owner, canister) = setup()?;
    let caller = Principal::self_authenticating(b"non-member");
    let sender = id(canister, 2);
    let channel = id(canister, 1);
    apply(&app, owner, 0, Operation::Users(vec![(sender, caller)]))?.unwrap();
    apply(&app, owner, 0, Operation::Channels(vec![channel]))?.unwrap();
    let api::Outcome::Ok(execution) = app.send().submit(
        caller,
        api::SendInput {
            sender: sender.into(),
            target: channel.into(),
            nonce: 1u64.into(),
            body: vec![1],
        },
        100,
    )?
    else {
        panic!("non-member workflow admission")
    };
    let api::WorkflowStatus::Failed(text) =
        app.send()
            .status(caller, execution.try_to_u64().unwrap(), 100)?
    else {
        panic!("non-member workflow must fail")
    };
    assert_eq!(text, "App(BoundedString(\"App(NotMember)\"))");
    assert_eq!(
        format!("{:?}", crate::workflows::send::error("a\n\"b")),
        "BoundedString(\"a\\n\\\"b\")"
    );
    Ok(())
}

#[test]
fn generated_local_send_enforces_admission_and_exact_direct_copy_counts() -> Result<()> {
    let (app, owner, canister) = setup()?;
    let caller = Principal::self_authenticating(b"sender");
    let sender = id(canister, 2);
    let recipient = id(canister, 4);
    let channel = id(canister, 1);
    apply(
        &app,
        owner,
        0,
        Operation::Users(vec![(sender, caller), (recipient, caller)]),
    )?
    .unwrap();
    apply(&app, owner, 0, Operation::Channels(vec![channel]))?.unwrap();
    apply(
        &app,
        owner,
        0,
        Operation::Members(vec![(sender, channel, caller)]),
    )?
    .unwrap();
    let make = |target, nonce, body: Vec<u8>| api::SendInput {
        sender: sender.into(),
        target: Nat::from(target),
        nonce: Nat::from(nonce),
        body,
    };
    assert!(matches!(
        app.send().submit(owner, make(channel, 0u64, vec![1]), 1)?,
        api::Outcome::Err(_)
    ));
    assert!(matches!(
        app.send().submit(caller, make(channel, 0u64, vec![]), 1)?,
        api::Outcome::Err(_)
    ));
    assert!(matches!(
        app.send()
            .submit(caller, make(channel, 0u64, vec![0; 4097]), 1)?,
        api::Outcome::Err(_)
    ));
    let api::Outcome::Ok(channel_run) =
        app.send()
            .submit(caller, make(channel, 1u64, vec![1]), 100)?
    else {
        panic!("channel admission")
    };
    let channel_run = channel_run.try_to_u64().unwrap();
    assert!(matches!(
        app.send().status(caller, channel_run, 100)?,
        api::WorkflowStatus::Done { .. }
    ));
    assert!(matches!(
        app.send()
            .submit(caller, make(recipient, 2u64, vec![2]), 100)?,
        api::Outcome::Ok(_)
    ));
    assert!(matches!(
        app.send()
            .submit(caller, make(sender, 3u64, vec![3]), 100)?,
        api::Outcome::Ok(_)
    ));
    let c = app.select().counts()?;
    assert_eq!(c.channel_messages, Nat::from(1u8));
    assert_eq!(c.direct_messages, Nat::from(2u8));
    assert_eq!(c.direct_copies, Nat::from(1u8));
    assert_eq!(app.send().admitted()?, 3);
    assert_eq!(app.send().rejected()?, 3);
    assert_eq!(app.flow().workflow_metrics().succeeded, 3);
    assert_eq!(app.select().latency()?.count, Nat::from(3u8));
    Ok(())
}
fn exchange(from: &root::Root, to: &root::Root, now: u64, repeat: bool) -> Result<bool> {
    let Some(p) = from
        .reactor()
        .runtime_handle()
        .outgoing_readiness(now)
        .priority
    else {
        return Ok(false);
    };
    let Some(mut ex) = from.reactor().prepare_exchange(p, now)? else {
        return Ok(false);
    };
    let sender = from.reactor().runtime_handle().canister;
    let ack = to
        .reactor()
        .receive(sender, (&ex.batch.to_batch()).into(), now, || 0)?;
    if repeat {
        let duplicate = to
            .reactor()
            .receive(sender, (&ex.batch.to_batch()).into(), now, || 0)?;
        assert_eq!(ack, duplicate);
    }
    from.reactor().finish_exchange(&mut ex, Some(ack), now)?;
    Ok(true)
}
fn incoming(app: &root::Root, now: u64) -> Result<bool> {
    let mut progressed = false;
    while let Some(p) = app
        .reactor()
        .runtime_handle()
        .incoming_readiness(now)
        .priority
    {
        progressed |= app.reactor().process_one(p, now, |context, route, bytes| {
            route_at(app, context, route, bytes, now)
        })?;
    }
    Ok(progressed)
}
#[test]
fn remote_generated_send_uses_real_batches_exact_replay_and_sender_copy() -> Result<()> {
    let (a, owner, source) = setup()?;
    let destination = cdk_rsx_dcid::decode(&201u64.into()).unwrap();
    let b = make(owner, destination)?;
    let caller = Principal::self_authenticating(b"sender");
    let sender = id(source, 2);
    let recipient = id(destination, 4);
    apply(&a, owner, 0, Operation::Users(vec![(sender, caller)]))?.unwrap();
    apply(&b, owner, 0, Operation::Users(vec![(recipient, caller)]))?.unwrap();
    a.reactor().add_peer(destination, 0)?;
    b.reactor().add_peer(source, 0)?;
    a.send().start_driver(a.reactor().clone())?;
    let api::Outcome::Ok(run) = a.send().submit(
        caller,
        api::SendInput {
            sender: sender.into(),
            target: recipient.into(),
            nonce: 91u64.into(),
            body: b"remote hello".to_vec(),
        },
        100,
    )?
    else {
        panic!("remote admission")
    };
    let run = run.try_to_u64().unwrap();
    assert!(matches!(
        a.send().status(caller, run, 100)?,
        api::WorkflowStatus::Pending
    ));
    for _ in 0..16 {
        a.reactor().runtime_handle().scheduler.run(|| 100, || 0)?;
        exchange(&a, &b, 100, true)?;
        incoming(&b, 100)?;
        exchange(&b, &a, 100, true)?;
        incoming(&a, 100)?;
        a.reactor().runtime_handle().scheduler.run(|| 100, || 0)?;
        if matches!(
            a.send().status(caller, run, 100)?,
            api::WorkflowStatus::Done { .. }
        ) {
            break;
        }
    }
    assert!(matches!(
        a.send().status(caller, run, 100)?,
        api::WorkflowStatus::Done { .. }
    ));
    assert_eq!(b.select().counts()?.direct_messages, Nat::from(1u8));
    assert_eq!(a.select().counts()?.direct_copies, Nat::from(1u8));
    assert_eq!(a.select().history(sender, 0, 10)?[0].body, b"remote hello");
    assert_eq!(
        b.select().history(recipient, 0, 10)?[0].body,
        b"remote hello"
    );
    assert_eq!(b.reactor().runtime_handle().metrics().duplicate_frames, 1);
    assert_eq!(a.reactor().runtime_handle().metrics().duplicate_frames, 1);
    assert_eq!(a.flow().stats()?.logical_calls, 0);
    Ok(())
}

#[test]
fn workflow_payload_sizes_preserve_source_framing_at_exact_limits() -> Result<()> {
    use hrrt_common::PayloadSize;
    use workflows::send::{data as M, error};
    let (app, _, canister) = setup()?;
    let input = M::Progress::Request(M::Request {
        caller: Principal::anonymous(),
        canister,
        destination: canister,
        direct: false,
        sender: 2,
        target: 1,
        nonce: 9,
        body: Rc::new(b"hello".to_vec()),
        timestamp: 100,
        sequence: 7,
        failure: error("err"),
    });
    // Source record12+11*8, Principal3*30, bool1,u1283*16,u64*2, body5,error3; enum16.
    assert_eq!(input.payload_bytes(), 279);
    assert_eq!(error("err").payload_bytes(), 3);
    let definition = app.send().definition();
    for (namespace, limit, accepted) in [(2, 278, false), (3, 279, true)] {
        let engine = hrrt_takt::Engine::new(
            namespace,
            hrrt_takt::Settings {
                max_data_bytes: limit,
                ..Default::default()
            },
            app.flow().clone(),
        )?;
        assert_eq!(
            engine.send(&definition, input.clone(), 100, 0)?,
            if accepted {
                Ok(0)
            } else {
                Err(hrrt_takt::Problem::PayloadTooLarge)
            }
        );
    }
    assert_eq!(error("💬".repeat(300)).as_str().len(), 1024);
    assert_eq!(error("a".repeat(1023) + "💬").as_str().len(), 1023);
    Ok(())
}
#[test]
fn shared_body_keeps_owned_wire_action_bytes_and_block_hash() -> Result<()> {
    // Independent equivalent Wire contract uses an owned byte buffer.
    #[derive(serde::Serialize)]
    struct SourceCommand {
        sender: u128,
        target: u128,
        nonce: u128,
        #[serde(with = "cdk_rsx::wire::bytes")]
        body: Vec<u8>,
        timestamp: u64,
    }
    #[derive(serde::Serialize)]
    #[allow(dead_code)]
    enum SourceOperation {
        Users(Vec<(u128, Principal)>),
        Channels(Vec<u128>),
        Members(Vec<(u128, u128, Principal)>),
        Deliver(SourceCommand),
        CopyDirect(SourceCommand),
    }
    #[derive(serde::Serialize)]
    struct SourceAction {
        caller: Principal,
        now: u64,
        operation: SourceOperation,
    }
    let owner = Principal::anonymous();
    let canister = cdk_rsx_dcid::decode(&200u64.into()).unwrap();
    let caller = Principal::self_authenticating(b"sender");
    let sender = id(canister, 2);
    let recipient = id(canister, 4);
    let body = vec![0, 1, 127, 128, 255];
    let action = Action {
        caller,
        now: 11,
        operation: Operation::Deliver(Command {
            sender,
            target: recipient,
            nonce: 77,
            body: Rc::new(body.clone()),
            timestamp: 9,
        }),
    };
    let source = SourceAction {
        caller,
        now: 11,
        operation: SourceOperation::Deliver(SourceCommand {
            sender,
            target: recipient,
            nonce: 77,
            body,
            timestamp: 9,
        }),
    };
    let expected = hrrt_rechain::block::encode(&source).unwrap();
    let actual = hrrt_rechain::block::encode(&action).unwrap();
    assert_eq!(actual, expected);
    let chat = chat::Chat::new(owner, canister);
    let chain = Runtime::new(&[ChainConfig::of::<Business>(
        "chat",
        "Canonical message test",
        Limits::default(),
    )])?;
    chain
        .dispatch::<Business, _>(
            &Action {
                caller: owner,
                now: 1,
                operation: Operation::Users(vec![(sender, caller), (recipient, caller)]),
            },
            chat.as_ref(),
            1,
            |_, _| Ok(()),
        )?
        .unwrap();
    let previous = chain.stats(0)?.unwrap().phash;
    assert_eq!(
        chain.dispatch::<Business, _>(&action, chat.as_ref(), 11, |_, _| Ok(()))?,
        Ok(1)
    );
    let blocks = chain
        .get_blocks(
            0,
            &[hrrt_rechain::TransactionRange {
                start: 1,
                length: 1,
            }],
        )?
        .unwrap();
    assert_eq!(blocks.blocks.len(), 1);
    assert_eq!(blocks.blocks[0].block.payload, expected);
    assert_eq!(
        blocks.blocks[0].block.hash(),
        hrrt_rechain::block::Block {
            payload: expected,
            phash: previous
        }
        .hash()
    );
    let before = chain.stats(0)?.unwrap();
    assert_eq!(
        chain.dispatch::<Business, _>(&action, chat.as_ref(), 12, |_, _| Ok(()))?,
        Err(DispatchError::App(Rejection::Duplicate(1)))
    );
    assert_eq!(chain.stats(0)?.unwrap(), before);
    Ok(())
}
#[test]
fn delivery_route_rejects_forged_source_and_normalizes_known_duplicates() -> Result<()> {
    let (app, owner, canister) = setup()?;
    let source = cdk_rsx_dcid::decode(&201u64.into()).unwrap();
    let caller = Principal::self_authenticating(b"sender");
    let sender = id(source, 2);
    let recipient = id(canister, 4);
    apply(&app, owner, 0, Operation::Users(vec![(recipient, caller)]))?.unwrap();
    let make = || wire::DeliverInput {
        sender: sender.into(),
        target: recipient.into(),
        nonce: 19u64.into(),
        body: b"route".to_vec(),
        timestamp: 5u64.into(),
    };
    let context = |peer| Context {
        peer,
        origin: hrrt_reactor::Origin {
            caller,
            issuer: source,
            operation: vec![9],
        },
        priority: hrrt_reactor::Priority::Interactive,
        request: None,
    };
    let bytes = hrrt_takt::encode_message(&make()).unwrap();
    let Decision::Reply(rejected) = route_at(&app, context(canister), "chat.deliver", &bytes, 10)?
    else {
        panic!("rejection reply")
    };
    assert!(matches!(
        hrrt_takt::decode_message::<wire::DeliverOutput>(&rejected).unwrap(),
        wire::DeliverOutput::Err(_)
    ));
    for now in [10, 20] {
        let Decision::Reply(accepted) =
            route_at(&app, context(source), "chat.deliver", &bytes, now)?
        else {
            panic!("delivery reply")
        };
        let wire::DeliverOutput::Ok(delivered) = hrrt_takt::decode_message(&accepted).unwrap()
        else {
            panic!("known duplicate must remain success")
        };
        assert_eq!(delivered.sequence, cdk_rsx::wire::Nat::from(1u32));
    }
    assert_eq!(app.select().counts()?.direct_messages, Nat::from(1u8));
    assert_eq!(app.select().latency()?.count, Nat::from(1u8));
    Ok(())
}

#[test]
fn remote_timeout_retains_the_same_address_until_late_success() -> Result<()> {
    let (a, owner, source) = setup()?;
    let destination = cdk_rsx_dcid::decode(&201u64.into()).unwrap();
    let b = make(owner, destination)?;
    let caller = Principal::self_authenticating(b"sender");
    let sender = id(source, 2);
    let recipient = id(destination, 4);
    apply(&a, owner, 0, Operation::Users(vec![(sender, caller)]))?.unwrap();
    apply(&b, owner, 0, Operation::Users(vec![(recipient, caller)]))?.unwrap();
    a.reactor().add_peer(destination, 0)?;
    b.reactor().add_peer(source, 0)?;
    a.send().start_driver(a.reactor().clone())?;
    let api::Outcome::Ok(run) = a.send().submit(
        caller,
        api::SendInput {
            sender: sender.into(),
            target: recipient.into(),
            nonce: 92u64.into(),
            body: b"late reply".to_vec(),
        },
        100,
    )?
    else {
        panic!("admission")
    };
    let run = run.try_to_u64().unwrap();
    a.reactor().runtime_handle().scheduler.run(|| 100, || 0)?;
    let before = a.send().engine().snapshot(run)?.unwrap().nodes.remove(0);
    assert!(before.external.is_some());
    assert!(exchange(&a, &b, 100, false)?);
    assert!(incoming(&b, 100)?);
    let timeout = 60_000_000_100;
    a.reactor()
        .runtime_handle()
        .scheduler
        .run(|| timeout, || 0)?;
    let blocked = a.send().engine().snapshot(run)?.unwrap().nodes.remove(0);
    assert!(matches!(blocked.phase, hrrt_takt::Phase::Blocked(_)));
    assert_eq!(blocked.external, before.external);
    assert_eq!(blocked.request, before.request);
    assert_eq!(a.flow().stats()?.pending, 1);
    assert_eq!(a.flow().stats()?.logical_calls, 0);
    assert_eq!(a.select().counts()?.direct_copies, Nat::from(0u8));
    assert_eq!(b.select().counts()?.direct_messages, Nat::from(1u8));
    assert!(exchange(&b, &a, timeout, false)?);
    assert!(incoming(&a, timeout)?);
    a.reactor()
        .runtime_handle()
        .scheduler
        .run(|| timeout, || 0)?;
    assert!(matches!(
        a.send().status(caller, run, timeout)?,
        api::WorkflowStatus::Done { .. }
    ));
    assert_eq!(a.select().counts()?.direct_copies, Nat::from(1u8));
    assert_eq!(b.select().counts()?.direct_messages, Nat::from(1u8));
    assert_eq!(a.flow().stats()?.pending, 0);
    Ok(())
}
#[test]
fn json_graph_is_byte_identical_to_original_authoring_input() {
    assert_eq!(
        include_bytes!("workflows/send/send.takt.json").as_slice(),
        include_bytes!("../../../../rrt/examples/chat/src/workflows/send/send.takt.json")
            .as_slice()
    );
}
