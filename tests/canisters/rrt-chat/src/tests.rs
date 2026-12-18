use super::*;
use cdk_rsx::{Principal, wire::Nat};
use cdk_rsx_reactor::Result;
use cdk_rsx_rechain::{Chain, ChainConfig, DispatchError, Limits, Runtime};
use chat::{Action, Command, Operation, Rejection};
use std::rc::Rc;

mod workflow_queries {
    use super::*;
    use crate::workflows::send::{Send, memory::v1 as Mem};
    use cdk_rsx_takt::{Context, Definition, NodeKind, Step};
    use std::rc::Rc;

    struct Complete;
    impl Definition for Complete {
        type Data = Mem::Progress;
        type Error = Mem::Error;
        const ID: &'static str = "chat.query-retention";
        const VERSION: u32 = 1;
        const START: u32 = 0;
        fn kind(&self, _: u32) -> NodeKind {
            NodeKind::Control
        }
        fn step(&self, _: u32, data: &Self::Data, _: &Context) -> Step<Self::Data, Self::Error> {
            Step::Succeed(data.clone())
        }
    }

    #[test]
    fn workflow_status_enforces_authority_and_expiry_without_cleanup() -> Result<()> {
        let owner = Principal::anonymous();
        let sender = Principal::self_authenticating(b"sender");
        let other = Principal::self_authenticating(b"other");
        let canister = cdk_rsx_dcid::decode(&Nat::from(200u64)).unwrap();
        let actor = root::Root::new(
            owner,
            64u8.into(),
            1_000_000_000,
            10u8.into(),
            1_900_000u64.into(),
            40u8.into(),
            canister,
        )?;
        let input = Mem::Progress::Request(Mem::Request {
            caller: sender,
            canister,
            destination: canister,
            direct: false,
            sender: 2,
            target: 1,
            nonce: 1,
            body: cdk_rsx_collections::nyxus::SharedSlice::copy_from_slice(b"hello"),
            timestamp: 100,
            sequence: 7,
            failure: "".into(),
        });
        let id = actor.with(|app| {
            let send = app.send();
            Ok(send.engine().send(&Complete, input, 100, 32)?.unwrap())
        })?;
        let expires_at = actor.read(|app| {
            let send = app.send();
            let snapshot = send.engine().snapshot(id)?.unwrap();
            assert!(matches!(
                snapshot.status,
                cdk_rsx_takt::Status::Succeeded(_)
            ));
            Ok(snapshot.expires_at.unwrap())
        })?;
        // Queries observe expiry even when no update has reclaimed the result.
        actor.read(|app| {
            let send = app.send();
            assert!(matches!(
                send.status(sender, id, expires_at - 1)?,
                api::WorkflowStatus::Done { .. }
            ));
            assert!(matches!(
                send.status(owner, id, expires_at - 1)?,
                api::WorkflowStatus::Done { .. }
            ));
            assert!(matches!(
                send.status(other, id, expires_at - 1)?,
                api::WorkflowStatus::Missing
            ));
            assert!(matches!(
                send.status(sender, id, expires_at)?,
                api::WorkflowStatus::Missing
            ));
            assert!(send.engine().snapshot(id)?.is_some());
            Ok(())
        })
    }
}

struct Business;
impl Chain for Business {
    const ID: u8 = 0;
    type Action = Action;
}
fn setup() -> Result<(Rc<root::Root>, Principal, Principal)> {
    let owner = Principal::anonymous();
    let canister = cdk_rsx_dcid::decode(&Nat::from(200u64)).unwrap();
    let root = root::Root::new(
        owner,
        64u8.into(),
        1_000_000_000,
        10u8.into(),
        1_900_000u64.into(),
        40u8.into(),
        canister,
    )?;
    Ok((root, owner, canister))
}
fn id(canister: Principal, object: u64) -> u128 {
    chat::identity(&cdk_rsx_dcid::encode_with_id(&canister, &Nat::from(object)).unwrap()).unwrap()
}
fn apply(
    actor: &Rc<root::Root>,
    caller: Principal,
    now: u64,
    operation: Operation,
) -> Result<cdk_rsx_rechain::DispatchResult<Rejection>> {
    actor.with(|a| {
        a.rechain().dispatch::<Business, _>(
            &Action {
                caller,
                now,
                operation,
            },
            &a.chat(),
            now,
            |_, _| Ok(()),
        )
    })
}
#[test]
fn source_authorization_duplicate_and_conflicting_nonce() -> Result<()> {
    let (actor, owner, canister) = setup()?;
    let user = Principal::self_authenticating(b"user");
    let u = id(canister, 2);
    let c = id(canister, 1);
    assert!(apply(&actor, owner, 1, Operation::Users(vec![(u, user)]))?.is_ok());
    assert!(apply(&actor, owner, 1, Operation::Channels(vec![c]))?.is_ok());
    assert!(apply(&actor, owner, 1, Operation::Members(vec![(u, c, user)]))?.is_ok());
    let command = Command {
        sender: u,
        target: c,
        nonce: 1,
        body: b"hello".to_vec(),
        timestamp: 1,
    };
    assert!(matches!(
        apply(
            &actor,
            Principal::anonymous(),
            2,
            Operation::Deliver(command.clone())
        )?,
        Err(DispatchError::App(Rejection::NotMember))
    ));
    assert!(apply(&actor, user, 2, Operation::Deliver(command.clone()))?.is_ok());
    assert!(matches!(
        apply(&actor, user, 3, Operation::Deliver(command.clone()))?,
        Err(DispatchError::App(Rejection::Duplicate(1)))
    ));
    let mut changed = command;
    changed.body = b"different".to_vec();
    assert!(matches!(
        apply(&actor, user, 4, Operation::Deliver(changed))?,
        Err(DispatchError::App(Rejection::NonceConflict))
    ));
    actor.read(|a| {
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
    let (actor, owner, canister) = setup()?;
    let user = Principal::self_authenticating(b"user");
    let sender = id(canister, 2);
    let recipient = id(canister, 4);
    let channel = id(canister, 1);
    apply(
        &actor,
        owner,
        1,
        Operation::Users(vec![(sender, user), (recipient, user)]),
    )?
    .unwrap();
    apply(&actor, owner, 1, Operation::Channels(vec![channel]))?.unwrap();
    apply(
        &actor,
        owner,
        1,
        Operation::Members(vec![(sender, channel, user)]),
    )?
    .unwrap();
    for (target, limit) in [(channel, 3000), (recipient, 300)] {
        for nonce in 0..=limit {
            let timestamp = if nonce == limit { 60_000_000_001 } else { 1 };
            apply(
                &actor,
                user,
                timestamp + nonce as u64 + 100,
                Operation::Deliver(Command {
                    sender,
                    target,
                    nonce,
                    body: vec![9],
                    timestamp,
                }),
            )?
            .unwrap();
        }
        actor.read(|a| {
            let w = a.select().window_info(target)?;
            assert_eq!(w.retained, Nat::from(limit));
            assert_eq!(w.next, Nat::from(limit + 2));
            let page = a.select().history(target, 0, 1)?;
            assert_eq!(page[0].sequence, Nat::from(2u8));
            Ok(())
        })?;
    }
    actor.read(|a| {
        let counts = a.select().counts()?;
        assert_eq!(counts.evicted, Nat::from(2u8));
        assert_eq!(counts.retained_messages, Nat::from(3300u64));
        Ok(())
    })
}
#[test]
fn invalid_population_batch_has_no_partial_writes() -> Result<()> {
    let (actor, owner, canister) = setup()?;
    let other = cdk_rsx_dcid::decode(&Nat::from(201u64)).unwrap();
    let result = apply(
        &actor,
        owner,
        1,
        Operation::Users(vec![(id(canister, 2), owner), (id(other, 4), owner)]),
    )?;
    assert!(matches!(
        result,
        Err(DispatchError::App(Rejection::InvalidId))
    ));
    actor.read(|a| {
        assert_eq!(a.select().counts()?.users, Nat::from(0u8));
        assert_eq!(a.rechain().stats(0)?.unwrap().next_index, 0);
        Ok(())
    })
}

#[test]
fn direct_copy_retention_counts_and_duplicate_preserve_delivery_latency() -> Result<()> {
    let (actor, owner, canister) = setup()?;
    let principal = Principal::self_authenticating(b"sender");
    let sender = id(canister, 2);
    let recipient = id(canister, 4);
    apply(
        &actor,
        owner,
        1,
        Operation::Users(vec![(sender, principal)]),
    )?
    .unwrap();
    let mut command = Command {
        sender,
        target: recipient,
        nonce: 0,
        body: b"sender copy".to_vec(),
        timestamp: 1,
    };
    for nonce in 0..=300 {
        command.nonce = nonce;
        if nonce == 300 {
            command.timestamp = 60_000_000_001;
        }
        apply(
            &actor,
            principal,
            command.timestamp + 10,
            Operation::CopyDirect(command.clone()),
        )?
        .unwrap();
    }
    assert_eq!(
        apply(
            &actor,
            principal,
            command.timestamp + 20,
            Operation::CopyDirect(command),
        )?,
        Err(DispatchError::App(Rejection::Duplicate(301)))
    );
    actor.read(|a| {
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

#[cfg(feature = "expiry-pilot")]
#[test]
fn receiver_protects_live_receipts_then_rejects_expired_input_even_after_eviction() -> Result<()> {
    let (actor, owner, canister) = setup()?;
    let user = Principal::self_authenticating(b"recipient");
    let sender = id(canister, 2);
    let target = id(canister, 4);
    apply(&actor, owner, 1, Operation::Users(vec![(target, user)]))?.unwrap();
    let command = |nonce, timestamp| Command {
        sender,
        target,
        nonce,
        body: vec![9],
        timestamp,
    };
    let deliver = |now, nonce, timestamp| {
        apply(
            &actor,
            user,
            now,
            Operation::Deliver(command(nonce, timestamp)),
        )
    };
    let expired = Err(DispatchError::App(Rejection::TransactionExpired));
    assert_eq!(deliver(1, 0, 2)?, expired);
    let end = chat::expires_at(1).unwrap();
    // Fill the FIFO out of deadline order. Slots 1 and 3 expire before
    // slot 2 and the newest slot. Only the exact head may be replaced.
    for nonce in 1..=300 {
        let start = if matches!(nonce, 1 | 3) { 1 } else { 2 };
        deliver(end - 1, nonce, start)?.unwrap();
    }
    assert_eq!(
        deliver(end - 1, 301, 2)?,
        Err(DispatchError::App(Rejection::ReceiptCapacity))
    );
    let copy = Command {
        sender: target,
        target: sender,
        ..command(301, 2)
    };
    assert_eq!(
        apply(&actor, user, end - 1, Operation::CopyDirect(copy))?,
        Err(DispatchError::App(Rejection::ReceiptCapacity))
    );
    assert_eq!(
        deliver(end - 1, 1, 1)?,
        Err(DispatchError::App(Rejection::Duplicate(1)))
    );
    assert_eq!(
        deliver(end - 1, 1, 2)?,
        Err(DispatchError::App(Rejection::NonceConflict))
    );
    assert_eq!(deliver(end, 1, 1)?, expired);
    deliver(end, 301, 2)?.unwrap();
    assert_eq!(
        deliver(end, 302, 2)?,
        Err(DispatchError::App(Rejection::ReceiptCapacity))
    );
    assert_eq!(deliver(end, 1, 1)?, expired);
    assert_eq!(deliver(end + 1, 1, 1)?, expired);
    assert_eq!(deliver(u64::MAX - 1, 1, u64::MAX - 1)?, expired);
    actor.read(|a| {
        assert_eq!(a.select().receipt(target, sender, 1)?, None);
        assert_eq!(a.select().receipt(target, sender, 301)?, Some(301));
        assert_eq!(a.select().counts()?.direct_messages, Nat::from(301u64));
        Ok(())
    })
}

#[cfg(feature = "expiry-pilot")]
#[test]
fn retry_refusal_is_attempt_local() {
    use crate::workflows::send::{memory::current as Mem, operations::Remote};
    use cdk_rsx_takt::{Context, Key, RemoteOperation, Reply, encode_message};
    let principal = Principal::anonymous();
    let input = Mem::Request {
        caller: principal,
        canister: principal,
        destination: principal,
        direct: true,
        sender: 2,
        target: 4,
        nonce: 1,
        body: cdk_rsx_collections::nyxus::SharedSlice::copy_from_slice(b"message"),
        timestamp: 1,
        sequence: 0,
        failure: "".into(),
    };
    let ctx = Context {
        key: Key {
            namespace: 1,
            execution: 1,
            node: 1,
            visit: 1,
            version: 1,
        },
        attempt: 2,
        now: chat::expires_at(1).unwrap(),
        call_timeout_millis: 60_000,
        next_event: None,
    };
    for reason in ["ReceiptCapacity", "TransactionExpired", "NonceConflict"] {
        let bytes = encode_message(&wire::DeliverOutput::Err(reason.to_owned())).unwrap();
        assert!(
            matches!(Remote.reply(&input, &bytes, &ctx), Reply::Err(e) if e.as_str() == reason)
        );
    }
}
