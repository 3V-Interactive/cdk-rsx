use super::*;
use crate::flow::Progress;
use cdk_rsx_reactor::Result;
use cdk_rsx_takt::{Definition, DefinitionFactory, Run, Status, Step};
use std::rc::Rc;
fn app() -> Result<Rc<runtime::App>> {
    let app = root::install(cdk_rsx_store::Store::default())?;
    app.bind_driver()?;
    Ok(app)
}
fn factory(app: &runtime::App) -> flow::Factory {
    flow::Factory {
        probe: app.probe.clone(),
    }
}
fn drain<F: Definition<Data = Progress, Error = u32>>(a: &runtime::App, f: &F, now: u64) -> Result<()> {
    a.with(|s| {
        for _ in 0..20 {
            match a.engine.view(s).run_one(f, now)? {
                Run::Idle => return Ok(()),
                Run::Progress => {}
                _ => panic!("unexpected physical launch"),
            }
        }
        panic!("local interpreter did not settle")
    })
}
#[test]
fn local_wait_rebind_preserves_identity_and_absolute_deadline_but_default_requires_drain()
-> Result<()> {
    let a = app()?;
    let id = a.with(|s| {
        Ok(a.engine
            .view(s)
            .send(&factory(&a).view(s), Progress::Value(1_000), 10, 32)?
            .unwrap())
    })?;
    let before = a.read(|s| Ok(project(a.engine.view(s).snapshot(id)?.unwrap())))?;
    assert_eq!(before.phase, "Waiting");
    assert_eq!(before.wake, Some(1_000));
    a.check_local()?;
    assert!(a.with(|s| a.takt_runtime.view(s).shutdown()).is_err());
    a.detach()?;
    let store = a.store.clone();
    drop(a);
    let a = root::restore(store)?;
    a.bind_driver()?;
    let after = a.read(|s| Ok(project(a.engine.view(s).snapshot(id)?.unwrap())))?;
    assert_eq!(before, after);
    assert!(!a.with(|s| a.engine.view(s).run_due(999))?);
    assert!(a.with(|s| a.engine.view(s).run_due(1_000))?);
    a.with(|s| {
        let f = factory(&a);
        let f = f.view(s);
        while !matches!(a.engine.view(s).run_one(&f, 1_000)?, Run::Idle) {}
        assert!(matches!(
            a.engine.view(s).snapshot(id)?.unwrap().status,
            Status::Succeeded(Progress::Value(1_000))
        ));
        Ok(())
    })?;
    a.detach()
}
#[test]
fn unknown_reply_is_rejected_even_after_both_call_counts_return_to_zero() -> Result<()> {
    let a = app()?;
    let id = a.with(|s| {
        Ok(a.engine
            .view(s)
            .send(&factory(&a).view(s), Progress::Value(u64::MAX), 10, 32)?
            .unwrap())
    })?;
    let ticket = a.with(|s| {
        let f = factory(&a);
        let f = f.view(s);
        for _ in 0..20 {
            if let Run::Call(ticket) = a.engine.view(s).run_one(&f, 10)? {
                return Ok(ticket);
            }
        }
        panic!("remote launch absent")
    })?;
    assert!(a.check_local().is_err());
    a.with(|s| {
        assert!(
            a.engine
                .view(s)
                .reply(&ticket, cdk_rsx_takt::Reply::Unknown, 11)?
        );
        assert!(a.engine.view(s).physical_exit(&ticket)?);
        let f = factory(&a);
        let f = f.view(s);
        for _ in 0..10 {
            if matches!(a.engine.view(s).run_one(&f, 11)?, Run::Idle) {
                break;
            }
        }
        let counts = a.takt_runtime.view(s).stats()?;
        assert_eq!((counts.logical_calls, counts.physical_calls), (0, 0));
        let n = a.engine.view(s).snapshot(id)?.unwrap().nodes.remove(0);
        assert!(n.uncertain);
        assert!(format!("{:?}", n.phase).starts_with("Blocked"));
        Ok(())
    })?;
    let error = a.check_local().unwrap_err();
    assert!(format!("{error:?}").contains("nonlocal or uncertain"));
    a.with(|s| {
        a.engine
            .view(s)
            .resolve(ticket.context.key, cdk_rsx_takt::Known::Ok(Progress::Value(700)), 12)?
            .unwrap();
        let f = factory(&a);
        let f = f.view(s);
        for _ in 0..10 {
            if matches!(a.engine.view(s).run_one(&f, 12)?, Run::Idle) {
                break;
            }
        }
        Ok(())
    })?;
    a.check_local()?;
    a.detach()
}
struct WrongDefinition;
impl Definition for WrongDefinition {
    type Data = Progress;
    type Error = u32;
    const ID: &'static str = "probe.pending-local";
    const VERSION: u32 = 1;
    // Same graph, changed source contract must still fail.
    const SIGNATURE: Option<[u8; 32]> = flow::GRAPH;
    const LOCAL_UPGRADE_SOURCE: Option<[u8; 32]> = Some([17; 32]);
    const START: u32 = 0;
    fn step(&self, node: u32, input: &Progress, _: &cdk_rsx_takt::Context) -> Step<Progress, u32> {
        if node == 0 {
            Step::Wait {
                until: input.value(),
                next: Some(1),
                data: input.clone(),
            }
        } else {
            Step::Succeed(input.clone())
        }
    }
}
#[test]
fn changed_definition_rejected_before_restored_driver_can_run() -> Result<()> {
    let a = root::install(cdk_rsx_store::Store::default())?;
    a.with(|s| {
        a.engine
            .view(s)
            .send(&WrongDefinition, Progress::Value(1_000), 10, 32)?
            .unwrap();
        Ok(())
    })?;
    cdk_rsx_takt::driver::attach(
        a.store.clone(),
        a.engine.clone(),
        WrongDefinition,
        a.reactor.clone(),
        |_| 99,
    )?;
    a.check_local()?;
    a.detach()?;
    let store = a.store.clone();
    drop(a);
    let a = root::restore(store)?;
    assert!(format!("{:?}", a.bind_driver().unwrap_err()).contains("definition differs"));
    a.reactor_runtime.scheduler.shutdown()
}
#[test]
fn changed_namespace_rejected_with_identical_definition_and_source_contract() -> Result<()> {
    let a = app()?;
    a.with(|s| {
        a.engine
            .view(s)
            .send(&factory(&a).view(s), Progress::Value(1_000), 10, 32)?
            .unwrap();
        Ok(())
    })?;
    a.detach()?;
    let store = a.store.clone();
    drop(a);
    let a = root::restore_at_namespace(store, 2)?;
    assert!(format!("{:?}", a.bind_driver().unwrap_err()).contains("definition differs"));
    a.reactor_runtime.scheduler.shutdown()
}
struct ExternalWait;
impl Definition for ExternalWait {
    type Data = Progress;
    type Error = u32;
    const ID: &'static str = "probe.pending-local";
    const VERSION: u32 = 1;
    const SIGNATURE: Option<[u8; 32]> = flow::GRAPH;
    const LOCAL_UPGRADE_SOURCE: Option<[u8; 32]> = Some(flow::CONTRACT);
    const START: u32 = 0;
    fn kind(&self, _: u32) -> cdk_rsx_takt::NodeKind {
        cdk_rsx_takt::NodeKind::Await
    }
    fn step(&self, _: u32, _: &Progress, _: &cdk_rsx_takt::Context) -> Step<Progress, u32> {
        Step::Await {
            producer: self_id(),
            next: None,
        }
    }
    fn event(&self, _: u32, input: &Progress, _: Principal, _: &[u8]) -> Option<Progress> {
        Some(input.clone())
    }
    fn event_source(&self, _: u32, _: &Progress) -> Option<Principal> {
        Some(self_id())
    }
}
#[test]
fn external_wait_rejected_despite_zero_physical_counts() -> Result<()> {
    let a = app()?;
    let id = a.with(|s| Ok(a.engine.view(s).send(&ExternalWait, Progress::Value(7), 10, 32)?.unwrap()))?;
    assert!(format!("{:?}", a.check_local().unwrap_err()).contains("nonlocal or uncertain"));
    a.with(|s| {
        let key = a.engine.view(s).snapshot(id)?.unwrap().nodes[0].key;
        a.engine
            .view(s)
            .signal(&ExternalWait, key, self_id(), &[], 11)?
            .unwrap();
        Ok(())
    })?;
    drain(&a, &ExternalWait, 11)?;
    a.detach()
}
#[test]
fn pending_count_requires_registered_complete_driver_inventory() -> Result<()> {
    let a = root::install(cdk_rsx_store::Store::default())?;
    a.with(|s| {
        a.engine
            .view(s)
            .send(&factory(&a).view(s), Progress::Value(1_000), 10, 32)?
            .unwrap();
        Ok(())
    })?;
    assert!(format!("{:?}", a.check_local().unwrap_err()).contains("unbound pending"));
    a.bind_driver()?;
    a.check_local()?;
    a.detach()
}
#[test]
fn active_scheduler_permit_blocks_even_with_no_workflow_calls() -> Result<()> {
    let a = app()?;
    let permit = a
        .reactor_runtime
        .scheduler
        .acquire(cdk_rsx_reactor::Priority::Interactive, 1)
        .unwrap();
    assert!(format!("{:?}", a.check_local().unwrap_err()).contains("physical and call drain"));
    drop(permit);
    a.check_local()?;
    a.detach()
}
