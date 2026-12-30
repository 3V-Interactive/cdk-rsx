//! Cold projections use retained facts and current nodes, with no new tracing.
mod support;
use cdk_rsx_reactor::Result;
use cdk_rsx_takt::{
    inspector::{self, Profile},
    *,
};

struct Flow;
impl Definition for Flow {
    type Data = u64;
    type Error = u32;
    const ID: &'static str = "inspection/fixture";
    const VERSION: u32 = 1;
    const SIGNATURE: Option<[u8; 32]> = Some([5; 32]);
    const START: u32 = 0;
    fn step(&self, node: u32, value: &u64, _: &Context) -> Step<u64, u32> {
        match node {
            0 => Step::Next {
                node: 1,
                data: *value + 1,
            },
            1 => Step::Wait {
                until: 100,
                next: Some(2),
                data: *value,
            },
            _ => Step::Succeed(*value),
        }
    }
}
struct ViewProfile<const MATCH: bool>;
impl<const MATCH: bool> Profile<u64, u32> for ViewProfile<MATCH> {
    const ID: &'static str = Flow::ID;
    const VERSION: u32 = 1;
    const SIGNATURE: Option<[u8; 32]> = if MATCH {
        Flow::SIGNATURE
    } else {
        Some([9; 32])
    };
    type Status = u64;
    fn authorize(&self, _: Principal, _: &Snapshot<u64, u32>) -> bool {
        true
    }
    fn details(&self, value: &u64) -> Vec<inspector::Field> {
        vec![inspector::Field {
            name: "value".into(),
            text: value.to_string(),
        }]
    }
    fn error(&self, value: &u32) -> String {
        value.to_string()
    }
    fn status(&self, saved: &Snapshot<u64, u32>) -> u64 {
        saved.input
    }
    fn graph(&self) -> Option<inspector::GraphView> {
        Some(inspector::GraphView {
            workflowId: Flow::ID.into(),
            version: 1u32.into(),
            start: 0u32.into(),
            states: vec![],
            edges: vec![],
        })
    }
}
fn snapshot_request(id: u64) -> inspector::Request {
    inspector::Request::Snapshot(inspector::SnapshotQuery {
        id: id.into(),
        version: None,
        history: None,
    })
}

#[test]
fn graph_signature_matches_only_its_own_namespace_bound_executions() -> Result<()> {
    struct Local;
    impl Definition for Local {
        type Data = u64;
        type Error = u32;
        const ID: &'static str = Flow::ID;
        const VERSION: u32 = Flow::VERSION;
        const SIGNATURE: Option<[u8; 32]> = Flow::SIGNATURE;
        const LOCAL_UPGRADE_SOURCE: Option<[u8; 32]> = Some([6; 32]);
        const START: u32 = Flow::START;
        fn step(&self, node: u32, value: &u64, ctx: &Context) -> Step<u64, u32> {
            Flow.step(node, value, ctx)
        }
    }

    let app = support::Engines::new(Settings::default(), RuntimeSettings::default())?;
    app.with(|scope| {
        let engine = app.first.view(scope);
        let old = engine.send(&Flow, 5, 0, 3)?.unwrap();
        engine.run_due(100)?;
        engine.run_one(&Flow, 100)?;
        engine.run_one(&Flow, 100)?;
        let current = engine.send(&Local, 6, 101, 0)?.unwrap();
        assert_ne!(
            engine.snapshot(current)?.unwrap().signature,
            Flow::SIGNATURE
        );
        for id in [old, current] {
            let inspector::Response::Snapshot(Some(bundle)) = inspector::route(
                &engine,
                &ViewProfile::<true>,
                Principal::anonymous(),
                snapshot_request(id),
                102,
            )?
            else {
                panic!("missing snapshot")
            };
            assert!(bundle.snapshot.graph.is_some());
            assert!(!matches!(
                bundle.snapshot.execution.status,
                inspector::Status::DefinitionChanged
            ));
        }
        Ok(())
    })
}

#[test]
fn tracing_off_exports_authoritative_current_nodes_without_synthetic_history() -> Result<()> {
    let app = support::Engines::new(Settings::default(), RuntimeSettings::default())?;
    app.with(|scope| {
        let engine = app.first.view(scope);
        let id = engine.send(&Flow, 10, 0, 0)?.unwrap();
        engine.run_one(&Flow, 1)?;
        engine.run_one(&Flow, 2)?;
        let inspector::Response::Snapshot(Some(bundle)) = inspector::route(
            &engine,
            &ViewProfile::<true>,
            Principal::anonymous(),
            snapshot_request(id),
            3,
        )?
        else {
            panic!("missing snapshot")
        };
        let current = &bundle.snapshot.execution.current;
        assert_eq!(current.len(), 1);
        assert!(matches!(current[0].status, inspector::VisitStatus::Waiting));
        assert_eq!(current[0].wakeAt.as_ref().unwrap().try_to_u64(), Some(100));
        assert_eq!(current[0].details[0].text, "11");
        assert!(bundle.snapshot.graph.is_some());
        assert!(matches!(
            bundle.snapshot.execution.tracing,
            inspector::Tracing::Off
        ));
        assert!(bundle.snapshot.execution.visits.is_empty());
        assert!(bundle.snapshot.execution.activeVisitIds.is_empty());
        assert!(bundle.snapshot.execution.progress.is_empty());
        assert_eq!(engine.history_metadata(id)?.retained, 0);
        Ok(())
    })
}

#[test]
fn same_numeric_version_with_a_different_signature_has_no_graph_projection() -> Result<()> {
    let app = support::Engines::new(Settings::default(), RuntimeSettings::default())?;
    app.with(|scope| {
        let engine = app.first.view(scope);
        let id = engine.send(&Flow, 10, 0, 0)?.unwrap();
        let inspector::Response::Snapshot(Some(bundle)) = inspector::route(
            &engine,
            &ViewProfile::<false>,
            Principal::anonymous(),
            snapshot_request(id),
            1,
        )?
        else {
            panic!("missing snapshot")
        };
        assert!(bundle.snapshot.graph.is_none());
        assert!(matches!(
            bundle.snapshot.execution.status,
            inspector::Status::DefinitionChanged
        ));
        assert_eq!(engine.snapshot(id)?.unwrap().signature, Flow::SIGNATURE);
        Ok(())
    })
}

#[test]
fn retained_entered_events_associate_real_visits_and_truncated_entries_remain_unavailable()
-> Result<()> {
    for capacity in [8, 1] {
        let app = support::Engines::new(
            Settings {
                trace_events: capacity,
                ..Settings::default()
            },
            RuntimeSettings::default(),
        )?;
        app.with(|scope| {
            let engine = app.first.view(scope);
            let id = engine.send(&Flow, 10, 0, 0)?.unwrap();
            engine.run_one(&Flow, 1)?;
            engine.run_one(&Flow, 2)?;
            let history = engine.history(id, 0, 128)?;
            let inspector::Response::Snapshot(Some(bundle)) = inspector::route(
                &engine,
                &ViewProfile::<true>,
                Principal::anonymous(),
                snapshot_request(id),
                3,
            )?
            else {
                panic!("missing snapshot")
            };
            let execution = bundle.snapshot.execution;
            assert!(matches!(execution.tracing, inspector::Tracing::On(_)));
            for visit in &execution.visits {
                let sequence = visit.id.try_to_u64().unwrap();
                let entered = history
                    .iter()
                    .find(|event| event.sequence == sequence)
                    .expect("visit ID comes from a retained record");
                assert_eq!(entered.kind, EventKind::Entered);
                assert_eq!(
                    entered.key.node as u64,
                    visit.key.node.try_to_u64().unwrap()
                );
                assert_eq!(entered.key.visit, visit.key.visit.try_to_u64().unwrap());
                assert!(visit.instructions.is_none());
            }
            if capacity == 8 {
                assert_eq!(execution.visits.len(), 2);
                assert_eq!(execution.activeVisitIds.len(), 1);
                let active = execution
                    .visits
                    .iter()
                    .find(|visit| visit.id == execution.activeVisitIds[0])
                    .unwrap();
                assert_eq!(active.nodeId.as_ref().unwrap().try_to_u64(), Some(1));
                assert!(matches!(active.status, inspector::VisitStatus::Waiting));
                let completed = execution
                    .visits
                    .iter()
                    .find(|visit| matches!(visit.status, inspector::VisitStatus::Completed))
                    .unwrap();
                assert!(
                    completed.nodeId.is_none(),
                    "historical step was never recorded"
                );
            } else {
                assert!(execution.visits.is_empty());
                assert!(execution.activeVisitIds.is_empty());
                assert!(execution.visitsTruncated);
                assert_eq!(execution.current.len(), 1);
            }
            assert!(
                execution.progress.is_empty(),
                "compact traces do not record historical steps"
            );
            Ok(())
        })?;
    }
    Ok(())
}
