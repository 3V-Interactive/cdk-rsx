//! Whole-application native rebind regression. Actual IC KEEP is a separate gate.
use crate::root::Root;
use cdk_rsx::Principal;
use std::rc::Rc;

fn build() -> Rc<Root> {
    Root::new(
        Principal::anonymous(),
        1024u32.into(),
        500_000_000,
        4096u32.into(),
        1_900_000u32.into(),
        40u32.into(),
        Principal::from_slice(&[1, 1]),
    )
    .unwrap()
}
#[test]
fn static_service_projection_keeps_the_real_generic_engine_and_shared_frame() {
    let app = build();
    let flow_count = Rc::strong_count(app.flows());
    let engine_count = Rc::strong_count(app.flows().local());
    let reactor_count = Rc::strong_count(app.reactor());
    app.read(|view| {
        let flows = view.flows();
        assert!(std::ptr::eq(&*flows, app.flows().as_ref()));
        let local = flows.local();
        assert!(std::ptr::eq(&*local, app.flows().local().as_ref()));
        assert_eq!(local.namespace()?, 1);
        assert_eq!(local.pending()?, 0);
        assert_eq!(flows.runtime().stats()?.pending, 0);
        assert_eq!(Rc::strong_count(app.flows()), flow_count);
        assert_eq!(Rc::strong_count(app.flows().local()), engine_count);
        Ok(())
    })
    .unwrap();
    let peer = Principal::from_slice(&[2, 1]);
    app.with(|view| {
        view.reactor().add_peer(peer, 0)?;
        assert!(view.flows().reactor().authorized(peer)?);
        assert_eq!(Rc::strong_count(app.reactor()), reactor_count);
        Ok(())
    })
    .unwrap();
    assert_eq!(Rc::strong_count(app.flows()), flow_count);
    assert_eq!(Rc::strong_count(app.flows().local()), engine_count);
    assert_eq!(Rc::strong_count(app.reactor()), reactor_count);
}
#[test]
fn composed_root_rebind_preserves_history_replay_reducer_and_peer_state() {
    let app = build();
    let store = app.store().clone();
    let peer = Principal::from_slice(&[2, 1]);
    app.with(|view| view.reactor().add_peer(peer, 0)).unwrap();
    let command = || crate::wire::Command {
        kind: crate::wire::Kind::Open,
        run: 1u32.into(),
        job: 2u32.into(),
        units: 5u32.into(),
        topic: Vec::new(),
        metadata: crate::wire::Metadata {
            memo: Some(vec![1]),
            created_at_time: Some(100),
            expire_at: Some(1000),
        },
    };
    app.with(|view| {
        assert_eq!(
            view.commands()
                .dispatch(Principal::anonymous(), 100, command().as_ref())
                .unwrap(),
            Ok(0u32.into())
        );
        Ok(())
    })
    .unwrap();
    let saved = app
        .read(|view| {
            let blocks = view
                .rechain()
                .get_blocks(
                    0,
                    &[cdk_rsx_rechain::TransactionRange {
                        start: 0,
                        length: 1,
                    }],
                    &cdk_rsx_rechain::ReadContext {
                        caller: Principal::anonymous(),
                        now_ns: 0,
                    },
                )
                .unwrap()
                .unwrap();
            Ok(blocks.blocks[0]
                .block
                .clone()
                .into_original()
                .unwrap()
                .payload)
        })
        .unwrap();
    drop(app);
    let app = Root::reopen(&store).unwrap();
    app.with(|view| {
        assert!(view.reactor().authorized(peer).unwrap());
        assert_eq!(view.select().total().unwrap(), 5u32.into());
        assert_eq!(view.commands().retained().unwrap(), 1u32.into());
        assert_eq!(
            view.commands()
                .dispatch(Principal::anonymous(), 101, command().as_ref())
                .unwrap(),
            Ok(0u32.into())
        );
        assert_eq!(view.rechain().stats(0).unwrap().unwrap().next_index, 1);
        assert_eq!(
            view.rechain()
                .get_blocks(
                    0,
                    &[cdk_rsx_rechain::TransactionRange {
                        start: 0,
                        length: 1
                    }],
                    &cdk_rsx_rechain::ReadContext {
                        caller: Principal::anonymous(),
                        now_ns: 0
                    },
                )
                .unwrap()
                .unwrap()
                .blocks[0]
                .block
                .clone()
                .into_original()
                .unwrap()
                .payload,
            saved
        );
        assert_eq!(view.select().total().unwrap(), 5u32.into());
        Ok(())
    })
    .unwrap();
}
