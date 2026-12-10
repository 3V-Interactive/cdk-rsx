#![feature(arbitrary_self_types_pointers)]
#![allow(dead_code, unused_variables)]
include!("fixtures/domain.rs");
fixture_memory!(u64;);
mod generated {
    include!("fixtures/controls.rs");
}
use cdk_rsx_takt::{Context, Definition, Failure, Key, Known, Principal, Step};
use memory::Progress as P;
mod support;
fn context() -> Context {
    Context {
        key: Key::default(),
        attempt: 0,
        now: 10,
        call_timeout_millis: 10000,
        next_event: None,
    }
}
#[test]
fn checked_fixture_is_reproducible() {
    let bindings = serde_json::from_str(include_str!("fixtures/bindings.json")).unwrap();
    let output =
        cdk_rsx_takt_generator::generate(include_str!("fixtures/controls.takt.json"), &bindings)
            .unwrap();
    assert_eq!(output.code, include_str!("fixtures/controls.rs"));
    assert_eq!(output.source_map.len(), output.code.lines().count());
}
#[test]
fn generated_controls_repack_equal_types_across_all_boundaries() {
    let w = generated::Workflow::new(operations::Operations);
    let c = context();
    assert!(matches!(
        w.step(0, &P::Start(1), &c),
        Step::Next {
            node: 1,
            data: P::Intermediate(2)
        }
    ));
    assert!(matches!(
        w.step(1, &P::Intermediate(2), &c),
        Step::Local {
            next: Some(2),
            reply: Known::Ok(P::Intermediate(3))
        }
    ));
    assert!(matches!(
        w.step(2, &P::Intermediate(3), &c),
        Step::Next {
            node: 3,
            data: P::First(3)
        }
    ));
    assert!(matches!(
        w.step(3, &P::First(3), &c),
        Step::Wait {
            until: 2_000_010,
            next: Some(4),
            data: P::Second(3)
        }
    ));
    let Step::Parallel {
        branches,
        next: Some(9),
    } = w.step(4, &P::Second(3), &c)
    else {
        panic!("parallel")
    };
    assert_eq!(branches, vec![(5, P::First(3)), (7, P::Second(3))]);
    assert!(matches!(
        w.step(5, &P::First(3), &c),
        Step::Next {
            node: 6,
            data: P::Second(13)
        }
    ));
    assert!(matches!(
        w.step(6, &P::Second(13), &c),
        Step::Succeed(P::First(13))
    ));
    assert!(matches!(
        w.step(7, &P::Second(3), &c),
        Step::Next {
            node: 8,
            data: P::First(23)
        }
    ));
    assert!(matches!(
        w.step(8, &P::First(23), &c),
        Step::Succeed(P::Second(23))
    ));
    assert_eq!(
        w.join(4, &P::Second(3), &[P::First(13), P::Second(23)]),
        P::Result(39)
    );
    assert!(
        matches!(w.step(9,&P::Result(39),&c),Step::Await{producer,next:Some(10)} if producer==Principal::anonymous())
    );
    assert_eq!(
        w.event(9, &P::Result(39), Principal::anonymous(), &[1]),
        Some(P::Result(40))
    );
    assert_eq!(
        w.event(9, &P::Result(39), Principal::management_canister(), &[1]),
        None
    );
    assert!(matches!(
        w.step(10, &P::Result(40), &c),
        Step::Succeed(P::Result(40))
    ));
}
#[test]
fn policies_keep_unknown_outcomes_out_of_catch() {
    let w = generated::Workflow::new(operations::Operations);
    assert_eq!(
        w.retry_rule(1, &Failure::App(memory::Error::Rejected))
            .unwrap()
            .0,
        0
    );
    assert_eq!(w.retry_rule(1, &Failure::Unknown).unwrap().0, 0);
    assert_eq!(w.retry_rule(1, &Failure::Timeout).unwrap().0, 0);
    assert!(w.retry_rule(1, &Failure::Capacity).is_none());
    assert_eq!(
        w.catch(
            1,
            &P::Intermediate(3),
            &Failure::App(memory::Error::Rejected)
        ),
        Some((11, P::Failure(3)))
    );
    assert!(w.catch(1, &P::Intermediate(3), &Failure::Unknown).is_none());
    assert_eq!(w.safe_until(1, &P::Intermediate(3)), Some(1_000_000_000));
    assert_eq!(w.policy(1).safety, cdk_rsx_takt::Safety::Idempotent);
}

struct RejectingLocal(std::cell::Cell<u32>);
impl generated::Bindings for RejectingLocal {
    fn apply(&self, _: &Context, _: &u64) -> Known<u64, memory::Error> {
        self.0.set(self.0.get() + 1);
        Known::Err(memory::Error::Rejected)
    }
}
#[test]
fn generated_local_checks_deadline_before_first_handler_and_retry() -> cdk_rsx_reactor::Result<()> {
    use cdk_rsx_takt::{BlockReason, Phase, Problem};
    const DEADLINE: u64 = 1_000_000_000;
    for first_at in [DEADLINE, DEADLINE - 100_000_000] {
        let host = support::Harness::new()?;
        let workflow = generated::Workflow::new(RejectingLocal(std::cell::Cell::new(0)));
        host.with(|engine| {
            let id = engine.send(&workflow, P::Start(1), 0, 0)?.unwrap();
            support::pump(&engine, &workflow, first_at)?;
            let first = engine.snapshot(id)?.unwrap();
            if first_at < DEADLINE {
                assert_eq!(workflow.operations.0.get(), 1);
                assert_eq!(first.nodes[0].phase, Phase::RetryWait);
                let retry_at = first.nodes[0].wake_at.unwrap();
                assert_eq!(retry_at, first_at + 2_000_000);
                assert!(
                    retry_at < DEADLINE,
                    "retry is admitted within the saved horizon"
                );
                // The scheduler turn arrives late; admission before expiry is
                // not permission to run the same effect after its deadline.
                support::pump(&engine, &workflow, DEADLINE)?;
            }
            assert_eq!(workflow.operations.0.get(), u32::from(first_at < DEADLINE));
            let blocked = engine.snapshot(id)?.unwrap();
            assert_eq!(
                blocked.nodes[0].phase,
                Phase::Blocked(BlockReason::RetryExhausted)
            );
            assert_eq!(
                engine.resume(blocked.nodes[0].key, DEADLINE + 2_000_000)?,
                Err(Problem::UnsafeRetry)
            );
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn typed_node_references_preserve_compiled_stages_and_parallel_scopes() {
    use cdk_rsx_takt::migration::{Node, Shape};
    type Workflow = generated::Workflow<operations::Operations>;
    let start: Node<Workflow, memory::Start> = generated::nodes::Prepare();
    assert_eq!(start.id(), 0);
    assert_eq!(start.shape(), Shape::Plain);
    assert_eq!(
        generated::nodes::Apply::<operations::Operations>().shape(),
        Shape::Local
    );
    assert_eq!(
        generated::nodes::Delay::<operations::Operations>().shape(),
        Shape::Wait { next: Some(4) }
    );
    assert_eq!(
        generated::nodes::Fork::<operations::Operations>().shape(),
        Shape::Parallel {
            branches: &[5, 7],
            scopes: &[&[5, 6], &[7, 8]],
            next: Some(9),
        }
    );
    assert_eq!(
        generated::nodes::Event::<operations::Operations>().shape(),
        Shape::Await
    );
}

#[test]
fn generated_branch_scopes_include_nested_parallel_work() {
    use serde_json::json;
    let mut document: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/controls.takt.json")).unwrap();
    document["States"]["BranchOne"] = json!({"Type":"Parallel","Input":"First","Branches":[{"StartAt":"NestedStart","Result":"Second","Merge":"R.merge"}],"Next":"ReturnOne"});
    document["States"]["NestedStart"] = json!({"Type":"Transform","Input":"First","Output":"Second","Handler":"R.branch_one","Next":"NestedDone"});
    document["States"]["NestedDone"] = json!({"Type":"Succeed","Input":"Second"});
    let bindings = serde_json::from_str(include_str!("fixtures/bindings.json")).unwrap();
    let output = cdk_rsx_takt_generator::generate(&document.to_string(), &bindings).unwrap();
    assert!(
        output.code.contains(
            "Shape::Parallel{branches:&[5,7],scopes:&[&[5,6,12,13],&[7,8]],next:Some(9)}"
        )
    );
    assert!(
        output
            .code
            .contains("Shape::Parallel{branches:&[12],scopes:&[&[12,13]],next:Some(6)}")
    );
    assert!(output.code.contains("with_parallel_results(&[|value|(ports::first().get)(value).is_some(),|value|(ports::second().get)(value).is_some()])"));
    assert!(
        output
            .code
            .contains("with_parallel_results(&[|value|(ports::second().get)(value).is_some()])")
    );
}

#[test]
fn settings_preserves_caller_trace_events_when_tracing_is_omitted() {
    use cdk_rsx_takt::Settings;
    let defaults = generated::settings(Settings::default());
    assert_eq!(defaults.trace_events, 0);
    let custom = generated::settings(Settings {
        trace_events: 64,
        ..Settings::default()
    });
    assert_eq!(custom.trace_events, 64);

    let bindings = serde_json::from_str(include_str!("fixtures/bindings.json")).unwrap();
    let mut enabled: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/controls.takt.json")).unwrap();
    enabled["Tracing"] = serde_json::json!(true);
    let enabled_code = cdk_rsx_takt_generator::generate(&enabled.to_string(), &bindings)
        .unwrap()
        .code;
    assert!(enabled_code.contains("settings.trace_events = settings.trace_events.max(128);"));

    enabled["Tracing"] = serde_json::json!(false);
    let disabled_code = cdk_rsx_takt_generator::generate(&enabled.to_string(), &bindings)
        .unwrap()
        .code;
    assert!(disabled_code.contains("settings.trace_events = 0;"));
}
