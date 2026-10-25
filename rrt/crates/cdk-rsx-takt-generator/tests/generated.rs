#![feature(arbitrary_self_types_pointers)]
#![allow(dead_code, unused_variables)]
include!("fixtures/domain.rs");
fixture_memory!(u64;);
mod generated {
    include!("fixtures/controls.rs");
}
use cdk_rsx_takt::{Context, Definition, Failure, Key, Known, Principal, Step};
use memory::Progress as P;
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
}
