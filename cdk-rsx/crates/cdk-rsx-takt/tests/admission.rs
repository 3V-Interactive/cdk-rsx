//! Exact source-framing boundaries; sizing never serializes an admission value.
use cdk_rsx_reactor::Result;
use cdk_rsx_takt::PayloadSize;
use cdk_rsx_takt::*;
mod support;
fn request() -> Request {
    Request {
        canister: Principal::anonymous(),
        caller: Principal::anonymous(),
        route: "effect".into(),
        reader_version: 1,
        args: vec![1, 2, 3, 4].into(),
        expires_at: Some(9_000_000),
        transport: Transport::Reactor,
        priority: Priority::Interactive,
    }
}
struct Remote(Request);
impl Definition for Remote {
    type Data = u64;
    type Error = u32;
    const ID: &'static str = "test.framed-request";
    const VERSION: u32 = 1;
    const START: u32 = 0;
    fn kind(&self, _: u32) -> NodeKind {
        NodeKind::Remote
    }
    fn step(&self, _: u32, _: &u64, context: &Context) -> Step<u64, u32> {
        assert_eq!(context.attempt, 0);
        Step::Remote {
            request: self.0.clone(),
            next: None,
        }
    }
}
#[test]
fn full_request_envelope_counts_all_source_enum_schema_prefixes() -> Result<()> {
    // Record12+8*8; padded Principal2*30; route6; reader4; args4;
    // Some expiry1+8; Transport16; Priority16.
    assert_eq!(request().payload_bytes(), 191);
    let mut absent = request();
    absent.expires_at = None;
    assert_eq!(absent.payload_bytes(), 183);
    let remote = Remote(request());
    let harness = support::Engines::new(
        Settings {
            max_data_bytes: 199,
            ..Default::default()
        },
        Default::default(),
    )?;
    harness.with(|scope| {
        let engine = harness.first.view(scope);
        assert_eq!(engine.send(&remote, 7, 0, 1)?, Ok(0));
        let saved = engine.snapshot(0)?.unwrap();
        assert_eq!(saved.nodes[0].phase, Phase::QueuedCall);
        assert!(matches!(engine.run_one(&remote, 0)?, Run::Call(_)));
        Ok(())
    })
}

#[test]
fn unsavable_request_fails_before_launch_and_releases_both_admission_slots() -> Result<()> {
    let mut long_route = request();
    long_route.route = "x".repeat(129);
    let mut long_args = request();
    long_args.transport = Transport::NativeUpdate;
    long_args.args = vec![0; 65537].into();
    let valid = Remote(Request {
        expires_at: None,
        transport: Transport::NativeUpdate,
        ..request()
    });
    for (oversized, limit) in [(request(), 198), (long_route, 1024), (long_args, 70000)] {
        let remote = Remote(oversized);
        let harness = support::Engines::new(
            Settings {
                max_data_bytes: limit,
                max_pending: 1,
                ..Default::default()
            },
            RuntimeSettings {
                max_pending: 1,
                ..Default::default()
            },
        )?;
        harness.with(|scope| {
            let engine = harness.first.view(scope);
            assert_eq!(engine.send(&remote, 7, 0, 1)?, Ok(0));
            let saved = engine.snapshot(0)?.unwrap();
            assert_eq!(saved.status, Status::Failed(Failure::Capacity));
            assert!(saved.nodes.is_empty());
            assert!(matches!(engine.run_one(&remote, 0)?, Run::Idle));
            assert_eq!(engine.pending()?, 0);
            let runtime = harness.runtime.view(scope);
            assert_eq!(runtime.stats()?, Default::default());
            let metrics = runtime.workflow_metrics()?;
            assert_eq!((metrics.attempts, metrics.failed_executions), (0, 1));
            Ok(())
        })?;
        harness.with(|scope| {
            // Both the original namespace and an unrelated one can finish work.
            for (engine, id) in [
                (harness.first.view(scope), 1),
                (harness.second.view(scope), 0),
            ] {
                assert_eq!(engine.send(&valid, 8, 1, 1)?, Ok(id));
                let Run::Call(ticket) = engine.run_one(&valid, 1)? else {
                    panic!("expected a fitting request to launch");
                };
                assert!(engine.reply(&ticket, Reply::Ok(42), 1)?);
                assert!(engine.physical_exit(&ticket)?);
                assert!(matches!(engine.run_one(&valid, 1)?, Run::Progress));
                assert_eq!(engine.snapshot(id)?.unwrap().status, Status::Succeeded(42));
            }
            assert_eq!(harness.runtime.view(scope).stats()?, Default::default());
            Ok(())
        })?;
    }
    Ok(())
}
